# Errors

## Error types

- `SdkError` (returned by `TornSdk` helpers and `sdk.openapi()`):
  - `Client(ClientError)`: anything that went wrong while executing the request;
  - `Decode(DecodeError)`: the response did not match the model (operation, JSON path, expected
    type, a redacted excerpt and the raw JSON);
  - `Validation(String)`: options rejected before any request was sent.
- `ClientError` (returned by `TornClient`): wraps `ExecutorError`, `PlannerError`, decode errors
  and `EnvConfigError`.
- `ExecutorError`:
  - `Api`: Torn answered with an error code (path, operation, status, code, message; the key is
    redacted);
  - `Http { status }`: an HTTP error without a Torn error body;
  - `Transport`: a network failure after retries (the `reqwest` cause is in `source()`);
  - `InvalidJson`: the body was not JSON (the raw body is available via `raw_body()`);
  - `NoUsableKeys { last }`: every key is disabled; `last` is the last API error;
  - `InsufficientAccess { required }`: `check_access` knows the key level is too low;
  - `Timeout` / `Cancelled`: the deadline passed or the `CancellationToken` was cancelled;
  - `Validation`, `NoApiKeys`, `InvalidConfig`: configuration and input errors.
- `PlannerError`: unknown resource or selection, or a missing path parameter.

## Classifying errors

`TornErrorCode` names every documented Torn error code and maps unknown ones to `Other(code)`.
The `ErrorClass` trait is implemented for `ExecutorError`, `ClientError` and `SdkError`:
`code()`, `error_code()`, `http_status()`, `is_retryable()`, `is_key_error()`,
`is_rate_limit()`, `is_access_error()` and `is_transient()`. `kind()` returns a stable kind name
(`api`, `http`, `transport`, `decode`, `validation`, `no_usable_keys`, `timeout`, `cancelled`)
that is convenient for logs and metrics.

## What is retried for you

The executor applies the policy in `spec/shared/error-codes.json`: it rotates keys on key
errors, waits for the rate window on code 5, retries temporary failures with backoff, splits
rejected batches (code 4) and reroutes v1/v2-only selections (codes 22/23). Classification uses
error codes and HTTP status only, never message text. Once the executor gives up,
`error.is_retryable()` tells you whether trying again later may succeed.

Retrying is usually pointless for planner and validation errors, decode errors, and API errors
such as an incorrect ID (code 6) or private data (code 7).

## Secret safety

- Keys are sent in an `Authorization: ApiKey <key>` header, never in a URL.
- Keys are redacted (`***` plus the last four characters) in every `Debug`/`Display` path.
- Transport error messages are sanitized to remove `key=` query values.
- Never log the contents of your `.env` file.
