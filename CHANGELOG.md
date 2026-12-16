# Changelog

All notable changes to this project are documented here. The project follows
[Semantic Versioning](https://semver.org).

## 1.2.0 — 2026-12-15

- Supports Torn API v2 6.28.0 (256 operations, 806 schemas).
- New selections, with typed and raw helpers (and pagers for the paged ones): `user/playerlists`, `user/referrals`, `user/bloodtype`, `company/incomechart` (director only) and `torn/itembonuses` (all bonuses, or by ID).
- `torn/{stockId}/stocks` takes `cat` (`hour`, `day`, `week`, `month`, `year`, `full`) for the chart period.
- `faction/news` takes the `nanostamp` cursor and returns it in `_metadata`. Set it with `BaseOptions::with_nanostamp`, without `to`, to page past 100 entries in one second.
- Organized crimes: slot users gain `name` and payouts gain `amount` (null when the rewards included items). Both are optional in tolerant decoding so payloads stored earlier still decode; strict mode reports them as missing.
- Fixed: `key/log` failed to decode when Torn sent a numeric parameter value (`limit`, `from`, `id`, `log`), because the spec documents only strings. The value is now a string or an integer, so typed code that reads it must handle both.
- `user/search` accepts the `isOkay` and `notIsOkay` filters.
- Deprecated by Torn: `user/list`, replaced by `user/playerlists` and removed on June 1, 2027. The same date now applies to crime `filters=<field>` and attack/revive `filters=idFilter`.
- Compatibility note: faction news now has its own response type, `FactionNewsResponse` (previously `NewsResponse`). Company news is unchanged.

## 1.1.0 — 2026-12-12

- Supports Torn API v2 6.24.1 (250 operations, 786 schemas).
- `forum().search()` / `search_raw()` and the `search_forum_posts` endpoint for
  `GET /v2/forum/search` (Public key). The selection is standalone, so batches send it as its own
  request. Up to 20 posts per page; Torn allows 20 searches per player per minute (code 5).
- `sortby` on faction crimes (`created_at`, `executed_at`, `ready_at`, `expired_at`) and on user
  and faction `attacks`, `attacksfull`, `revives` and `revivesFull` (`timestamp` or `id`), plus
  `BaseOptions::with_sort_by`. Crime `filters=<field>` and attack/revive `filters=idFilter` still
  work but are deprecated; the current spec removes them on July 1, 2027 (Torn's December 8 post
  said June 1).
- `ExecutorConfig::http_status_codes` and `TORN_HTTP_STATUS_CODES` opt in to
  `X-Http-Status-Codes: true` on v2 (off by default). `TransportRequest` gains `headers`, which
  custom transports should send.
- Key-log rows gain `is_cached` and `parameters`; organized-crime reward items gain `uids`. They
  are optional in tolerant decoding so payloads stored earlier still decode; strict mode reports
  them as missing.
- `torn/stats` communication accepts the January 1, 2027 shape without `mails_friends`,
  `mails_coworkers` and `mails_spouses` in tolerant mode; those fields become `Option`.
- Security: `serde_json` 1.0.157 in `Cargo.lock` fixes RUSTSEC-2026-0649, RUSTSEC-2026-0650 and
  RUSTSEC-2026-0659, which affect parsing untrusted JSON.
- Compatibility notes: code that builds `TransportRequest` with a struct literal must add `headers`, and code
  reading the three `mails_*` fields must handle `Option`.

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
