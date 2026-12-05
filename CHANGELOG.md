# Changelog

All notable changes to this project are documented here. The project follows
[Semantic Versioning](https://semver.org).

## 1.0.0 — 2026-12-05

First public release of `torn-sdk`, a typed async Rust client for the Torn API.

- Supports Torn API v2 6.22.0: all 249 v2 operations as typed methods (`sdk.openapi()`), with
  models and parameter structs generated from the official OpenAPI spec.
- Resource helpers for every selection (`sdk.user()`, `faction()`, `market()`, `torn()`,
  `company()`, `forum()`, `key()`, `property()`, `racing()`), plus raw JSON variants.
- Automatic batching of combinable selections into one v2 request, with a single split on
  rejected batches and v1 fallback for the few selections v2 does not serve.
- Key pool with round-robin over healthy keys, automatic removal of incorrect, paused or
  inactive keys, and optional owner detection so keys of one player share a budget.
- Rolling-window rate limiting (100 requests per minute per key, 5000 per IP), exponential
  backoff with jitter, `Retry-After` support, deadlines and cancellation.
- Pagination over `_metadata.links` with page pagers and typed item streams.
- Typed errors for every documented Torn error code, with classification helpers.
- Key access level of every operation, with an optional pre-flight access check.
- Open enums and unions for forward compatibility, tolerant and strict decoding modes.
- Optional response cache, request lifecycle hooks, Torn URL and TCT helpers, and a mock
  transport test kit.
- API keys are sent in the `Authorization` header and redacted from all output.
