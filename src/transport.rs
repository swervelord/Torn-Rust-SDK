//! Transport abstraction used by the request executor.

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use reqwest::Client;
use reqwest::Url;
use reqwest::header::AUTHORIZATION;
use thiserror::Error;

use crate::planner::ApiVersion;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
/// Supported HTTP methods for transport requests.
pub enum TransportMethod {
    /// HTTP GET.
    Get,
}

#[derive(Clone)]
/// Transport-layer request produced by the executor.
pub struct TransportRequest {
    /// Base URL (for example `https://api.torn.com/v2`).
    pub base_url: String,
    /// Request path without base URL.
    pub path: String,
    /// HTTP method.
    pub method: TransportMethod,
    /// Query parameters to encode into the URL.
    pub query: BTreeMap<String, String>,
    /// Torn API version the request targets (selects the base URL).
    pub api_version: ApiVersion,
    /// API key used for this request (redacted in `Debug` output).
    ///
    /// Sent as `Authorization: ApiKey <key>` for both v1 and v2; never in the URL.
    pub api_key: String,
    /// Optional per-request timeout override.
    pub timeout: Option<Duration>,
    /// Extra request headers set by the SDK (for example `X-Http-Status-Codes` on v2). Custom
    /// transports should send them. Never holds the API key.
    pub headers: BTreeMap<String, String>,
}

impl fmt::Debug for TransportRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TransportRequest")
            .field("base_url", &self.base_url)
            .field("path", &self.path)
            .field("method", &self.method)
            .field("query", &crate::redact::redacted_query(&self.query))
            .field("api_version", &self.api_version)
            .field("api_key", &redacted_secret(&self.api_key))
            .field("timeout", &self.timeout)
            .field("headers", &self.headers)
            .finish()
    }
}

#[derive(Debug, Clone, Default)]
/// Transport-layer response used by the executor.
pub struct TransportResponse {
    /// HTTP status code.
    pub status: u16,
    /// Response body as UTF-8 text.
    pub body: String,
    /// Response headers with lowercase names (used for `Retry-After`).
    pub headers: BTreeMap<String, String>,
}

impl TransportResponse {
    /// Creates a response without headers.
    pub fn new(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            body: body.into(),
            headers: BTreeMap::new(),
        }
    }

    /// Adds a header (name is lowercased).
    pub fn with_header(mut self, name: impl AsRef<str>, value: impl Into<String>) -> Self {
        self.headers
            .insert(name.as_ref().to_ascii_lowercase(), value.into());
        self
    }

    /// Returns a header value by case-insensitive name.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }
}

#[derive(Debug, Error)]
/// Errors emitted by transport implementations.
pub enum TransportError {
    /// URL construction from base URL, path, and query failed.
    #[error("invalid URL built from base '{base_url}' and path '{path}': {message}")]
    InvalidUrl {
        /// Request base URL provided by executor configuration.
        base_url: String,
        /// Relative request path provided by planner/executor.
        path: String,
        /// Underlying URL parser message.
        message: String,
    },
    /// HTTP client request/response execution failed.
    #[error("HTTP transport error: {message}")]
    Http {
        /// Sanitized transport error message.
        message: String,
    },
    /// The HTTP client failed to send or read the request (the `reqwest` cause stays in
    /// the [`std::error::Error::source`] chain; `message` is redacted).
    #[error("HTTP transport error: {message}")]
    Network {
        /// Sanitized transport error message.
        message: String,
        /// Underlying client error.
        #[source]
        source: reqwest::Error,
    },
}

impl TransportError {
    /// Whether retrying the same request can succeed: network failures yes, configuration
    /// errors (invalid URL) no.
    pub fn is_retryable(&self) -> bool {
        matches!(self, Self::Http { .. } | Self::Network { .. })
    }
}

fn network_error(error: reqwest::Error) -> TransportError {
    TransportError::Network {
        message: sanitize_error_message(&error.to_string()),
        source: error,
    }
}

/// Async HTTP transport abstraction for executor calls.
pub trait HttpTransport: Send + Sync {
    /// Executes a single transport request.
    fn execute(
        &self,
        request: &TransportRequest,
    ) -> impl std::future::Future<Output = Result<TransportResponse, TransportError>> + Send;
}

/// Default transport implementation backed by `reqwest`.
///
/// Requests always go straight to Torn: the SDK has no proxy support and ignores the
/// `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` environment variables, because Torn does not allow API
/// traffic to be routed through proxies.
pub struct ReqwestTransport {
    client: Client,
}

impl fmt::Debug for ReqwestTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReqwestTransport").finish_non_exhaustive()
    }
}

impl ReqwestTransport {
    /// Creates a reqwest-backed transport with timeout and user agent.
    pub fn new(timeout: Duration, user_agent: impl Into<String>) -> Result<Self, TransportError> {
        let client = Client::builder()
            .timeout(timeout)
            .user_agent(user_agent.into())
            .no_proxy()
            .build()
            .map_err(|error| TransportError::Http {
                message: sanitize_error_message(&error.to_string()),
            })?;
        Ok(Self { client })
    }
}

impl HttpTransport for ReqwestTransport {
    async fn execute(
        &self,
        request: &TransportRequest,
    ) -> Result<TransportResponse, TransportError> {
        let response = build_request(&self.client, request)?
            .send()
            .await
            .map_err(network_error)?;
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .filter_map(|(name, value)| {
                value
                    .to_str()
                    .ok()
                    .map(|value| (name.as_str().to_ascii_lowercase(), value.to_string()))
            })
            .collect();
        let body = response.text().await.map_err(network_error)?;
        Ok(TransportResponse {
            status,
            body,
            headers,
        })
    }
}

fn build_request(
    client: &Client,
    request: &TransportRequest,
) -> Result<reqwest::RequestBuilder, TransportError> {
    // V1 and v2 both authenticate with `Authorization: ApiKey <key>`; a key never
    // appears in a URL. A stray `key` query entry is dropped.
    let url = build_url(&request.base_url, &request.path, &request.query)?;
    let builder = match request.method {
        TransportMethod::Get => client.get(url),
    };
    let mut builder = builder.header(AUTHORIZATION, format!("ApiKey {}", request.api_key));
    for (name, value) in &request.headers {
        builder = builder.header(name.as_str(), value.as_str());
    }
    if let Some(timeout) = request.timeout {
        builder = builder.timeout(timeout);
    }
    Ok(builder)
}

fn build_url(
    base_url: &str,
    path: &str,
    query: &BTreeMap<String, String>,
) -> Result<Url, TransportError> {
    let normalized_base = base_url.trim_end_matches('/');
    let normalized_path = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };
    let full = format!("{normalized_base}{normalized_path}");
    let mut url = Url::parse(&full).map_err(|source| TransportError::InvalidUrl {
        base_url: base_url.to_string(),
        path: path.to_string(),
        message: source.to_string(),
    })?;

    let mut sent = query
        .iter()
        .filter(|(name, _)| name.as_str() != "key")
        .peekable();
    // An empty query would otherwise leave a dangling `?` on the URL.
    if sent.peek().is_some() {
        let mut pairs = url.query_pairs_mut();
        for (name, value) in sent {
            pairs.append_pair(name, value);
        }
    }

    Ok(url)
}

pub(crate) fn redacted_secret(secret: &str) -> String {
    crate::redact::key_hint(secret)
}

fn sanitize_error_message(message: &str) -> String {
    crate::redact::redact_text(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn request_for(api_version: ApiVersion, base_url: &str) -> TransportRequest {
        let mut query = BTreeMap::new();
        query.insert("selections".to_string(), "profile,discord".to_string());
        query.insert("id".to_string(), "123".to_string());
        TransportRequest {
            base_url: base_url.to_string(),
            path: "/user".to_string(),
            method: TransportMethod::Get,
            query,
            api_version,
            api_key: "abc".to_string(),
            timeout: None,
            headers: BTreeMap::new(),
        }
    }

    #[test]
    fn v2_requests_send_key_in_authorization_header() {
        let request = build_request(
            &Client::new(),
            &request_for(ApiVersion::V2, "https://api.torn.com/v2"),
        )
        .expect("request build should work")
        .build()
        .expect("request should be valid");

        let url = request.url().to_string();
        assert!(url.starts_with("https://api.torn.com/v2/user?"));
        assert!(url.contains("selections=profile%2Cdiscord"));
        assert!(url.contains("id=123"));
        assert!(!url.contains("key="));
        assert_eq!(request.headers()[AUTHORIZATION], "ApiKey abc");
    }

    #[test]
    fn multi_id_path_segments_keep_literal_commas() {
        // Torn's comma-separated id lists must reach the server as `1,2`, never `1%2C2`.
        for path in [
            "/torn/1,2/items",
            "/torn/3,4/medals",
            "/torn/5,6/honors",
            "/torn/7,8/itemdetails",
            "/torn/9,10/itemstats",
            "/forum/11,12/threads",
        ] {
            let url = build_url("https://api.torn.com/v2", path, &BTreeMap::new())
                .expect("url should build");
            assert_eq!(url.as_str(), format!("https://api.torn.com/v2{path}"));
            assert!(!url.as_str().contains("%2C"));
        }
    }

    #[test]
    fn v1_requests_also_send_key_in_authorization_header() {
        let request = build_request(
            &Client::new(),
            &request_for(ApiVersion::V1, "https://api.torn.com"),
        )
        .expect("request build should work")
        .build()
        .expect("request should be valid");

        assert!(!request.url().to_string().contains("key="));
        assert_eq!(request.headers()[AUTHORIZATION], "ApiKey abc");
    }

    #[test]
    fn transport_request_debug_redacts_api_key() {
        let mut query = BTreeMap::new();
        query.insert("selections".to_string(), "profile".to_string());

        let request = TransportRequest {
            base_url: "https://api.torn.com/v2".to_string(),
            path: "/user".to_string(),
            method: TransportMethod::Get,
            query,
            api_version: ApiVersion::V2,
            api_key: "super-secret-key-12345".to_string(),
            timeout: Some(Duration::from_secs(5)),
            headers: BTreeMap::new(),
        };

        let debug = format!("{request:?}");
        assert!(!debug.contains("super-secret-key-12345"));
        assert!(debug.contains("***2345"));
    }

    #[test]
    fn sanitize_error_message_redacts_key_query_values() {
        let raw = "request failed for https://api.torn.com/v2/user?selections=profile&key=secret123&foo=bar";
        let sanitized = sanitize_error_message(raw);
        assert!(!sanitized.contains("secret123"));
        assert!(sanitized.contains("key=***"));
        assert!(sanitized.contains("foo=bar"));
    }

    #[test]
    fn sanitize_error_message_redacts_proxy_userinfo() {
        let raw = "proxy connect failed for http://user1:secretpw@206.232.1.58:5432/foo";
        let sanitized = sanitize_error_message(raw);
        assert!(!sanitized.contains("secretpw"));
        assert!(!sanitized.contains("user1"));
        assert!(sanitized.contains("http://***@206.232.1.58:5432"));
    }

    #[test]
    fn sanitize_error_message_leaves_urls_without_userinfo_alone() {
        let raw = "GET https://api.torn.com/v2/market/1/itemmarket failed";
        let sanitized = sanitize_error_message(raw);
        assert_eq!(sanitized, raw);
    }
}
