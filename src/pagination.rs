//! Pagination over `_metadata.links`.
//!
//! Design choice for Rust: a [`Paginator`](crate::pagination::Paginator) with an explicit async
//! [`Paginator::next_page`](crate::pagination::Paginator::next_page) (works everywhere, no extra
//! traits) plus [`Paginator::into_stream`](crate::pagination::Paginator::into_stream) /
//! [`Paginator::items`](crate::pagination::Paginator::items) adapters returning a
//! [`futures_core::Stream`] for `StreamExt` users. `futures-core`/`futures-util` were already in
//! the dependency graph through `reqwest`, so the stream adapters add no new crates.
//!
//! Every page goes through the executor (key pool, rate limits, retries). `links` URLs are parsed
//! and validated against the configured v2 host and path prefix; a `key` parameter in a link is
//! dropped and the key is re-attached via the `Authorization` header.
//!
//! Item streams use the operation's spec-known list field (generated
//! [`crate::access::OperationInfo::list_field`], for example `attacks` or `bazaar.items`); for a
//! generic `/{resource}?selections=x` pager the list is the field named after the selection. A
//! page whose list cannot be determined that way is an error, never "the first array".

use std::collections::BTreeMap;
use std::marker::PhantomData;

use futures_core::Stream;
use reqwest::Url;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::client::{ClientError, TornClient};
use crate::executor::{ExecutionOptions, ExecutorError};
use crate::planner::{ApiVersion, HttpMethod, PlannedRequest, RequestPlan, RequestStrategy};
use crate::transport::HttpTransport;

/// Which link to follow.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PageDirection {
    /// Follow `_metadata.links.next` (default).
    #[default]
    Next,
    /// Follow `_metadata.links.prev`.
    Prev,
}

/// Pagination controls.
#[derive(Debug, Clone, Default)]
pub struct PageOptions {
    /// Stop after this many pages (`None` = until the link is null).
    pub max_pages: Option<usize>,
    /// Stop after this many list items in total (`None` = no limit). Item streams yield
    /// at most this many items; pagers stop fetching once it is reached.
    pub limit: Option<usize>,
    /// Link to follow.
    pub direction: PageDirection,
    /// Execution options applied to every page request.
    pub execution: ExecutionOptions,
}

impl PageOptions {
    /// Limits the number of pages.
    pub fn with_max_pages(mut self, max_pages: usize) -> Self {
        self.max_pages = Some(max_pages);
        self
    }

    /// Limits the total number of items.
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Follows `prev` links instead of `next`.
    pub fn backwards(mut self) -> Self {
        self.direction = PageDirection::Prev;
        self
    }
}

/// Raw JSON pager over a v2 path.
pub struct Paginator<'a, T: HttpTransport> {
    client: &'a TornClient<T>,
    next: Option<PlannedRequest>,
    options: PageOptions,
    pages: usize,
    items: usize,
    operation: String,
    list_field: Option<String>,
}

impl<'a, T: HttpTransport> Paginator<'a, T> {
    pub(crate) fn new(
        client: &'a TornClient<T>,
        first: PlannedRequest,
        options: PageOptions,
    ) -> Self {
        let op = crate::access::operation_for_path(&first.path);
        let list_field = op
            .and_then(|op| op.list_field)
            .map(str::to_string)
            .or_else(|| {
                // Generic `/{resource}?selections=x` pager: the list is named after the selection.
                match first.selections.as_slice() {
                    [selection] => Some(selection.clone()),
                    _ => None,
                }
            });
        Self {
            client,
            operation: op.map_or_else(|| first.path.clone(), |op| op.operation_id.to_string()),
            next: Some(first),
            options,
            pages: 0,
            items: 0,
            list_field,
        }
    }

    /// Number of pages fetched so far.
    pub fn pages_fetched(&self) -> usize {
        self.pages
    }

    /// Number of list items in the pages fetched so far.
    pub fn items_fetched(&self) -> usize {
        self.items
    }

    /// Operation id of the paged operation (or its path when unknown).
    pub fn operation(&self) -> &str {
        &self.operation
    }

    /// The spec-known list field item streams use (for example `attacks`, `bazaar.items`).
    pub fn list_field(&self) -> Option<&str> {
        self.list_field.as_deref()
    }

    fn limit_reached(&self) -> bool {
        self.options.limit.is_some_and(|limit| self.items >= limit)
    }

    /// Fetches the next page, or `None` when the link is null, `max_pages` was reached or
    /// `limit` items were fetched.
    pub async fn next_page(&mut self) -> Option<Result<Value, ClientError>> {
        if self
            .options
            .max_pages
            .is_some_and(|max_pages| self.pages >= max_pages)
            || self.limit_reached()
        {
            return None;
        }
        let request = self.next.take()?;
        let plan = RequestPlan {
            resource: request.resource.clone(),
            requests: vec![request],
        };
        let report = match self
            .client
            .executor()
            .execute_plan_with_options(&plan, self.options.execution.clone())
            .await
        {
            Ok(report) => report,
            Err(error) => return Some(Err(ClientError::Executor(error))),
        };
        self.pages += 1;
        if let Ok(items) = list_items(&report.merged_json, self.list_field.as_deref()) {
            self.items += items.len();
        }
        let link_name = match self.options.direction {
            PageDirection::Next => "next",
            PageDirection::Prev => "prev",
        };
        let link = report.merged_json["_metadata"]["links"][link_name]
            .as_str()
            .filter(|link| !link.is_empty());
        if let Some(link) = link {
            match request_from_link(&self.client.executor().config().base_url_v2, link) {
                Ok(next) => self.next = Some(next),
                Err(error) => return Some(Err(ClientError::Executor(error))),
            }
        }
        Some(Ok(report.merged_json))
    }

    /// Converts the pager into a stream of pages.
    pub fn into_stream(self) -> impl Stream<Item = Result<Value, ClientError>> + 'a {
        futures_util::stream::unfold(self, |mut pager| async move {
            pager.next_page().await.map(|page| (page, pager))
        })
    }

    /// Stream of raw list items from the spec-known list field of every page, stopping after
    /// `limit` items.
    pub fn items(self) -> impl Stream<Item = Result<Value, ClientError>> + 'a {
        let limit = self.options.limit;
        futures_util::stream::unfold(
            (self, std::collections::VecDeque::new(), 0_usize),
            move |(mut pager, mut buffer, mut yielded)| async move {
                loop {
                    if limit.is_some_and(|limit| yielded >= limit) {
                        return None;
                    }
                    if let Some(item) = buffer.pop_front() {
                        yielded += 1;
                        return Some((Ok(item), (pager, buffer, yielded)));
                    }
                    match pager.next_page().await? {
                        Ok(page) => match list_items(&page, pager.list_field.as_deref()) {
                            Ok(items) => buffer.extend(items),
                            Err(message) => {
                                let error = ClientError::Executor(ExecutorError::Validation(
                                    format!("{}: {message}", pager.operation),
                                ));
                                pager.next = None;
                                return Some((Err(error), (pager, buffer, yielded)));
                            }
                        },
                        Err(error) => return Some((Err(error), (pager, buffer, yielded))),
                    }
                }
            },
        )
    }

    /// Typed item stream: every list item decoded into `I` (the operation's list item model)
    /// with the client's decode mode; decode errors name the operation and item path.
    pub fn typed_items<I: DeserializeOwned + 'a>(
        self,
    ) -> impl Stream<Item = Result<I, ClientError>> + 'a {
        let mode = self.client.executor().config().decode_mode;
        let operation = self.operation.clone();
        let field = self.list_field.clone().unwrap_or_default();
        let mut index = 0_usize;
        futures_util::StreamExt::map(self.items(), move |item| {
            let position = index;
            index += 1;
            item.and_then(|value| {
                crate::decode::decode_with_mode(&value, mode).map_err(|mut error| {
                    error.path = if error.path == "." {
                        format!("{field}[{position}]")
                    } else {
                        format!("{field}[{position}].{}", error.path)
                    };
                    ClientError::Deserialize(error.with_operation(operation.clone()))
                })
            })
        })
    }

    /// Converts the pager into a typed pager decoding each page into `R`.
    pub fn typed<R: DeserializeOwned>(self) -> TypedPaginator<'a, T, R> {
        TypedPaginator {
            inner: self,
            _marker: PhantomData,
        }
    }
}

/// Typed pager: each page decodes into the operation's generated response type.
pub struct TypedPaginator<'a, T: HttpTransport, R> {
    inner: Paginator<'a, T>,
    _marker: PhantomData<fn() -> R>,
}

impl<'a, T: HttpTransport, R: DeserializeOwned + 'a> TypedPaginator<'a, T, R> {
    /// Fetches and decodes the next page.
    pub async fn next_page(&mut self) -> Option<Result<R, ClientError>> {
        let page = self.inner.next_page().await?;
        let operation = self.inner.operation.clone();
        Some(page.and_then(|json| {
            crate::decode::decode_with_mode(
                &json,
                self.inner.client.executor().config().decode_mode,
            )
            .map_err(|error| ClientError::Deserialize(error.with_operation(operation)))
        }))
    }

    /// Number of pages fetched so far.
    pub fn pages_fetched(&self) -> usize {
        self.inner.pages
    }

    /// Converts the pager into a stream of typed pages.
    pub fn into_stream(self) -> impl Stream<Item = Result<R, ClientError>> + 'a {
        futures_util::stream::unfold(self, |mut pager| async move {
            pager.next_page().await.map(|page| (page, pager))
        })
    }

    /// Typed item stream over the pages (see [`Paginator::typed_items`]).
    pub fn typed_items<I: DeserializeOwned + 'a>(
        self,
    ) -> impl Stream<Item = Result<I, ClientError>> + 'a {
        self.inner.typed_items()
    }
}

/// Items of a page's list: the array at `field` (`attacks`, `bazaar.items`). Without a
/// known field, the page's only non-`_metadata` array (or the only array inside its only
/// object field) is used; anything ambiguous is an error rather than a guess.
pub fn list_items(page: &Value, field: Option<&str>) -> Result<Vec<Value>, String> {
    if let Some(field) = field {
        let mut current = page;
        for part in field.split('.') {
            current = match current.get(part) {
                Some(next) => next,
                None => return Ok(Vec::new()),
            };
        }
        return match current {
            Value::Array(items) => Ok(items.clone()),
            Value::Null => Ok(Vec::new()),
            _ => Err(format!("list field `{field}` is not an array")),
        };
    }
    let fields: Vec<&Value> = page
        .as_object()
        .map(|object| {
            object
                .iter()
                .filter(|(name, _)| name.as_str() != "_metadata")
                .map(|(_, value)| value)
                .collect()
        })
        .unwrap_or_default();
    let arrays: Vec<&Vec<Value>> = fields.iter().filter_map(|value| value.as_array()).collect();
    match (arrays.as_slice(), fields.as_slice()) {
        ([items], _) => Ok((*items).clone()),
        ([], [Value::Object(inner)]) => {
            let nested: Vec<&Vec<Value>> = inner.values().filter_map(Value::as_array).collect();
            match nested.as_slice() {
                [items] => Ok((*items).clone()),
                _ => Err("cannot determine the page's list field".to_string()),
            }
        }
        _ => Err("cannot determine the page's list field".to_string()),
    }
}

/// Converts a `_metadata.links` URL into a planned v2 request after validating its host.
pub fn request_from_link(base_url_v2: &str, link: &str) -> Result<PlannedRequest, ExecutorError> {
    let base = Url::parse(base_url_v2)
        .map_err(|error| ExecutorError::Validation(format!("invalid base URL: {error}")))?;
    let url = Url::parse(link)
        .map_err(|error| ExecutorError::Validation(format!("invalid pagination link: {error}")))?;
    if url.scheme() != base.scheme()
        || url.host_str() != base.host_str()
        || url.port_or_known_default() != base.port_or_known_default()
    {
        return Err(ExecutorError::Validation(format!(
            "pagination link host '{}' does not match the API host '{}'",
            url.host_str().unwrap_or_default(),
            base.host_str().unwrap_or_default()
        )));
    }
    let prefix = base.path().trim_end_matches('/');
    let path = url
        .path()
        .strip_prefix(prefix)
        .filter(|rest| rest.starts_with('/'))
        .ok_or_else(|| {
            ExecutorError::Validation(format!(
                "pagination link path '{}' is outside '{prefix}'",
                url.path()
            ))
        })?
        .to_string();
    let query = url
        .query_pairs()
        .filter(|(name, _)| name != "key")
        .map(|(name, value)| (name.into_owned(), value.into_owned()))
        .collect::<BTreeMap<_, _>>();
    Ok(planned_v2(&path, query))
}

pub(crate) fn planned_v2(path: &str, query: BTreeMap<String, String>) -> PlannedRequest {
    let resource = path
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default()
        .to_string();
    let selections = query
        .get("selections")
        .map(|value| value.split(',').map(str::to_string).collect())
        .unwrap_or_default();
    PlannedRequest {
        resource,
        path: path.to_string(),
        method: HttpMethod::Get,
        query,
        selections,
        strategy: RequestStrategy::DirectEndpoint,
        fallback_split: Vec::new(),
        api_version: ApiVersion::V2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_validated_and_keys_stripped() {
        let request = request_from_link(
            "https://api.torn.com/v2",
            "https://api.torn.com/v2/user/attacks?limit=2&to=200&key=SECRET",
        )
        .expect("valid link");
        assert_eq!(request.path, "/user/attacks");
        assert_eq!(request.query.get("to"), Some(&"200".to_string()));
        assert!(!request.query.contains_key("key"));
        assert!(
            request_from_link("https://api.torn.com/v2", "https://evil.example/v2/user").is_err()
        );
        assert!(
            request_from_link("https://api.torn.com/v2", "https://api.torn.com/user/x").is_err()
        );
    }

    #[test]
    fn list_items_use_the_spec_known_field() {
        let page = serde_json::json!({"_metadata": {"links": {}}, "attacks": [1, 2]});
        assert_eq!(
            list_items(&page, Some("attacks")).unwrap(),
            vec![Value::from(1), Value::from(2)]
        );
        let nested = serde_json::json!({
            "_metadata": {"links": {}},
            "display": {"items": [{"id": 1}]}
        });
        assert_eq!(
            list_items(&nested, Some("display.items")).unwrap(),
            vec![serde_json::json!({"id": 1})]
        );
        // Two arrays and no spec knowledge: an error, never "the first array".
        let ambiguous = serde_json::json!({"a": [1], "b": [2]});
        assert!(list_items(&ambiguous, None).is_err());
        assert_eq!(
            list_items(&ambiguous, Some("b")).unwrap(),
            vec![Value::from(2)]
        );
        assert_eq!(
            crate::access::operation("getMyBazaar").and_then(|op| op.list_field),
            Some("bazaar.items")
        );
        assert_eq!(
            crate::access::operation("getMyAttacks").and_then(|op| op.list_field),
            Some("attacks")
        );
        assert_eq!(
            crate::access::operation("getUserGeneric").and_then(|op| op.list_field),
            None
        );
    }
}
