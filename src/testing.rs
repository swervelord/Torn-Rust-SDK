//! Consumer test kit: a scripted mock transport with request assertions,
//! fixture loading and a virtual clock, so applications can test their Torn integration
//! without network access.
//!
//! ```
//! use std::sync::Arc;
//! use torn_sdk::testing::{MockTransport, mock_sdk};
//! use torn_sdk::TransportResponse;
//!
//! # tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
//! let mock = MockTransport::new()
//!     .respond_json(serde_json::json!({"timestamp": 1}));
//! let sdk = mock_sdk(mock.clone(), "TESTKEY000000001");
//! let json = sdk
//!     .client()
//!     .raw_get("/user/timestamp", Default::default(), Default::default())
//!     .await
//!     .unwrap();
//! assert_eq!(json["timestamp"], 1);
//! mock.assert_request(0, "/user/timestamp");
//! # });
//! ```

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::Value;

use crate::clock::VirtualClock;
use crate::executor::{ExecutorConfig, JitterMode, RequestExecutor};
use crate::planner::RequestPlanner;
use crate::transport::{HttpTransport, TransportError, TransportRequest, TransportResponse};
use crate::{TornClient, TornSdk};

#[derive(Debug, Default)]
struct MockState {
    responses: Mutex<VecDeque<Result<TransportResponse, TransportError>>>,
    requests: Mutex<Vec<TransportRequest>>,
}

/// Scripted transport: returns queued responses in order and records every request.
///
/// Cloning shares the same script and request log.
#[derive(Debug, Clone, Default)]
pub struct MockTransport {
    state: Arc<MockState>,
}

impl MockTransport {
    /// Creates an empty mock.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a mock with queued responses.
    pub fn with_responses(responses: Vec<Result<TransportResponse, TransportError>>) -> Self {
        let mock = Self::new();
        mock.state
            .responses
            .lock()
            .expect("mock lock")
            .extend(responses);
        mock
    }

    /// Queues a response.
    pub fn respond(self, response: TransportResponse) -> Self {
        self.push(Ok(response));
        self
    }

    /// Queues a `200` JSON response.
    pub fn respond_json(self, body: Value) -> Self {
        self.respond(TransportResponse::new(200, body.to_string()))
    }

    /// Queues a JSON response with a status and custom response headers (for example
    /// `Retry-After`).
    pub fn respond_with_headers<'h>(
        self,
        status: u16,
        body: Value,
        headers: impl IntoIterator<Item = (&'h str, &'h str)>,
    ) -> Self {
        let mut response = TransportResponse::new(status, body.to_string());
        for (name, value) in headers {
            response = response.with_header(name, value);
        }
        self.respond(response)
    }

    /// Queues a Torn error envelope (`{"error":{"code":..,"error":..}}`, HTTP 200).
    pub fn respond_torn_error(self, code: i64, message: &str) -> Self {
        self.respond_json(serde_json::json!({"error": {"code": code, "error": message}}))
    }

    /// Queues a network failure.
    pub fn fail_network(self) -> Self {
        self.push(Err(TransportError::Http {
            message: "mock network error".into(),
        }));
        self
    }

    /// Queues a response whose body is read from a fixture file.
    pub fn respond_fixture(self, path: impl AsRef<Path>) -> std::io::Result<Self> {
        let body = load_fixture(path)?;
        Ok(self.respond(TransportResponse::new(200, body)))
    }

    /// Appends any result to the script.
    pub fn push(&self, result: Result<TransportResponse, TransportError>) {
        self.state
            .responses
            .lock()
            .expect("mock lock")
            .push_back(result);
    }

    /// Requests sent so far.
    pub fn requests(&self) -> Vec<TransportRequest> {
        self.state.requests.lock().expect("mock lock").clone()
    }

    /// Number of scripted responses not consumed yet.
    pub fn remaining(&self) -> usize {
        self.state.responses.lock().expect("mock lock").len()
    }

    /// Panics unless request `index` targeted `path`.
    pub fn assert_request(&self, index: usize, path: &str) -> TransportRequest {
        let requests = self.requests();
        let request = requests
            .get(index)
            .unwrap_or_else(|| panic!("no request #{index}; {} sent", requests.len()))
            .clone();
        assert_eq!(request.path, path, "request #{index} path");
        request
    }

    /// Panics unless request `index` carried every `name=value` pair of `subset`.
    pub fn assert_query_subset<'q>(
        &self,
        index: usize,
        subset: impl IntoIterator<Item = (&'q str, &'q str)>,
    ) {
        for (name, value) in subset {
            self.assert_query(index, name, value);
        }
    }

    /// Panics unless request `index` carried query `name=value`.
    pub fn assert_query(&self, index: usize, name: &str, value: &str) {
        let requests = self.requests();
        let request = requests
            .get(index)
            .unwrap_or_else(|| panic!("no request #{index}"));
        assert_eq!(
            request.query.get(name).map(String::as_str),
            Some(value),
            "request #{index} query {name}"
        );
    }
}

impl HttpTransport for MockTransport {
    async fn execute(
        &self,
        request: &TransportRequest,
    ) -> Result<TransportResponse, TransportError> {
        self.state
            .requests
            .lock()
            .expect("mock lock")
            .push(request.clone());
        self.state
            .responses
            .lock()
            .expect("mock lock")
            .pop_front()
            .unwrap_or_else(|| {
                Err(TransportError::Http {
                    message: format!("MockTransport has no response for {}", request.path),
                })
            })
    }
}

/// Reads a fixture file (for example a recorded Torn response) as text.
pub fn load_fixture(path: impl AsRef<Path>) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}

/// Reads and parses a JSON fixture file.
pub fn load_json_fixture(path: impl AsRef<Path>) -> std::io::Result<Value> {
    let text = load_fixture(path)?;
    serde_json::from_str(&text).map_err(std::io::Error::other)
}

/// Builds an SDK over `transport` with one key, embedded capabilities, no jitter and a
/// [`VirtualClock`] so retries and rate-limit waits complete instantly.
pub fn mock_sdk(transport: MockTransport, api_key: &str) -> TornSdk<MockTransport> {
    let executor = RequestExecutor::new(
        transport,
        vec![api_key.to_string()],
        ExecutorConfig {
            jitter: JitterMode::None,
            ..ExecutorConfig::default()
        },
    )
    .expect("one key and default config are valid")
    .with_clock(Arc::new(VirtualClock::new(0)));
    TornSdk::new(TornClient::new(RequestPlanner::embedded(), executor))
}
