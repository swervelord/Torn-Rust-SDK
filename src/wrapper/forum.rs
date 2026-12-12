//! Forum resource wrapper APIs.

use crate::client::{DataRequestOptions, TornClient};
use crate::models::generated::RawSelectionBundle;
use crate::models::generated::openapi::{
    ForumCategoriesResponse, ForumLookupResponse, ForumPostsResponse, ForumSearchResponse,
    ForumThreadResponse, ForumThreadsResponse, TimestampResponse,
};
use crate::transport::HttpTransport;
use crate::wrapper::error::SdkError;
use crate::wrapper::internal::{
    execute_raw, execute_typed, validate_range, validate_required_path_arg, validate_selection,
    validate_selections,
};
use crate::wrapper::options::BaseOptions;

macro_rules! raw_selection_methods {
    ($options:ty; $($method:ident => $selection:literal),* $(,)?) => {
        $(
            #[doc = concat!("Convenience helper for raw `forum.", $selection, "`.")]
            pub async fn $method(&self, options: $options) -> Result<RawSelectionBundle, SdkError> {
                self.raw_selection($selection, options).await
            }
        )*
    };
}

#[derive(Debug, Clone, Default)]
/// Options for `forum` wrapper requests.
pub struct ForumOptions {
    /// Shared base options.
    pub base: BaseOptions,
    /// Optional category id list for category-scoped `threads`.
    pub category_ids: Option<String>,
    /// Optional thread id for `thread`/`posts`.
    pub thread_id: Option<String>,
}

impl ForumOptions {
    /// Replaces the shared base options.
    pub fn with_base(mut self, base: BaseOptions) -> Self {
        self.base = base;
        self
    }

    /// Sets the generic/direct `id` value.
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.base = self.base.with_id(id);
        self
    }

    /// Sets `categoryIds`.
    pub fn with_category_ids(mut self, value: impl Into<String>) -> Self {
        self.category_ids = Some(value.into());
        self
    }

    /// Sets `threadId`.
    pub fn with_thread_id(mut self, value: impl Into<String>) -> Self {
        self.thread_id = Some(value.into());
        self
    }

    pub(crate) fn into_data_request_options(self) -> DataRequestOptions {
        let mut options = self.base.into_data_request_options();
        if let Some(value) = self.category_ids {
            if options.id.is_none() {
                options = options.with_id(value.clone());
            }
            options = options.with_path_arg("categoryIds", value);
        }
        if let Some(value) = self.thread_id {
            if options.id.is_none() {
                options = options.with_id(value.clone());
            }
            options = options.with_path_arg("threadId", value);
        }
        options
    }
}

#[derive(Debug, Clone, Copy)]
/// Forum resource API entrypoint.
pub struct ForumApi<'a, T: HttpTransport> {
    pub(crate) client: &'a TornClient<T>,
}

impl<T: HttpTransport> ForumApi<'_, T> {
    /// Supported `forum` selections validated by wrapper helpers.
    pub const SUPPORTED_SELECTIONS: &'static [&'static str] = &[
        "thread",
        "threads",
        "timestamp",
        "categories",
        "lookup",
        "posts",
        "search",
    ];

    /// Returns the underlying low-level client.
    pub fn raw_client(&self) -> &TornClient<T> {
        self.client
    }

    /// Typed helper for `forum.thread`.
    pub async fn thread(&self, options: ForumOptions) -> Result<ForumThreadResponse, SdkError> {
        validate_options_for_selection("thread", &options)?;
        execute_typed(
            self.client,
            "forum",
            vec!["thread".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `forum.categories`.
    pub async fn categories(
        &self,
        options: ForumOptions,
    ) -> Result<ForumCategoriesResponse, SdkError> {
        validate_options_for_selection("categories", &options)?;
        execute_typed(
            self.client,
            "forum",
            vec!["categories".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `forum.lookup`.
    pub async fn lookup(&self, options: ForumOptions) -> Result<ForumLookupResponse, SdkError> {
        validate_options_for_selection("lookup", &options)?;
        execute_typed(
            self.client,
            "forum",
            vec!["lookup".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `forum.threads`.
    pub async fn threads(&self, options: ForumOptions) -> Result<ForumThreadsResponse, SdkError> {
        validate_options_for_selection("threads", &options)?;
        execute_typed(
            self.client,
            "forum",
            vec!["threads".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `forum.posts`.
    pub async fn posts(&self, options: ForumOptions) -> Result<ForumPostsResponse, SdkError> {
        validate_options_for_selection("posts", &options)?;
        execute_typed(
            self.client,
            "forum",
            vec!["posts".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `forum.search` (`GET /v2/forum/search`, Public key, standalone).
    ///
    /// Set the query with `base.name` (`+word`, `-word`, `"phrase"`), `base.target`, `base.cat`,
    /// `base.filters` (`all`, `titles`, `original_posts`, `replies`, `polls`), `base.striptags`
    /// and [`BaseOptions::with_cursor`]. Torn returns up to 20 posts per page and allows 20
    /// searches per player per minute (code 5).
    pub async fn search(&self, options: ForumOptions) -> Result<ForumSearchResponse, SdkError> {
        validate_options_for_selection("search", &options)?;
        execute_typed(
            self.client,
            "forum",
            vec!["search".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `forum.timestamp`.
    pub async fn timestamp(&self, options: ForumOptions) -> Result<TimestampResponse, SdkError> {
        validate_options_for_selection("timestamp", &options)?;
        execute_typed(
            self.client,
            "forum",
            vec!["timestamp".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes a single validated selection and returns a raw JSON bundle.
    pub async fn raw_selection(
        &self,
        selection: &str,
        options: ForumOptions,
    ) -> Result<RawSelectionBundle, SdkError> {
        validate_selection("forum", selection)?;
        validate_options_for_selection(selection, &options)?;
        execute_raw(
            self.client,
            "forum",
            vec![selection.to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes multiple validated selections and returns a raw JSON bundle.
    pub async fn raw_selections<S, I>(
        &self,
        selections: I,
        options: ForumOptions,
    ) -> Result<RawSelectionBundle, SdkError>
    where
        S: Into<String>,
        I: IntoIterator<Item = S>,
    {
        let selection_values = selections.into_iter().map(Into::into).collect::<Vec<_>>();
        validate_selections("forum", &selection_values)?;
        for selection in &selection_values {
            validate_options_for_selection(selection, &options)?;
        }
        execute_raw(
            self.client,
            "forum",
            selection_values,
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes one validated selection and deserializes into a caller type.
    pub async fn typed_selection<R>(
        &self,
        selection: &str,
        options: ForumOptions,
    ) -> Result<R, SdkError>
    where
        R: serde::de::DeserializeOwned,
    {
        validate_selection("forum", selection)?;
        validate_options_for_selection(selection, &options)?;
        execute_typed(
            self.client,
            "forum",
            vec![selection.to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    raw_selection_methods!(ForumOptions;
        thread_raw => "thread",
        threads_raw => "threads",
        timestamp_raw => "timestamp",
        categories_raw => "categories",
        lookup_raw => "lookup",
        posts_raw => "posts",
        search_raw => "search",
    );
}

fn validate_options_for_selection(selection: &str, options: &ForumOptions) -> Result<(), SdkError> {
    validate_range("forum", options.base.from, options.base.to)?;

    if matches!(selection, "thread" | "posts") {
        validate_required_path_arg(
            "forum",
            selection,
            "threadId",
            options.thread_id.is_some() || options.base.id.is_some(),
        )?;
    }

    Ok(())
}
