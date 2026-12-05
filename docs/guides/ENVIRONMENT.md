# Environment Configuration

`TornClient::from_env()` / `TornSdk::from_env()` read process env vars and a `./.env` file in the working directory (parsed with `dotenvy`, without modifying the process environment) and use the capabilities embedded in the crate. The process environment wins; blank values count as unset (a blank process variable falls back to `.env`); an invalid value fails with `EnvConfigError::InvalidEnvValue` naming the variable. `from_env_with_capabilities_file(path)` loads capabilities from a file instead.

## Required

- `TORN_API_KEYS` (comma-separated; takes precedence), or
- `TORN_API_KEY` (single key fallback)

## Optional Runtime Settings

- `TORN_API_BASE_URL_V2` (default: `https://api.torn.com/v2`)
- `TORN_API_BASE_URL_V1` (default: `https://api.torn.com`)
- `TORN_HTTP_TIMEOUT_SECS` (default: `30`)
- `TORN_USER_AGENT` (default: `torn-sdk-rust/{crate version}`)
- `TORN_MAX_ATTEMPTS` (default: `4`, from `spec/shared/error-codes.json`; sends on the same key)
- `TORN_NETWORK_RETRY_BACKOFF_MS` (default: `500`; base of the exponential backoff)
- `TORN_RATE_LIMIT_PER_KEY_PER_MIN` (default: `100`, per rolling 60 s window)
- `TORN_RATE_LIMIT_PER_IP_PER_MIN` (default: `5000`, per rolling 60 s window, shared by every key)
- `TORN_MAX_IN_FLIGHT` (default: `8`)
- `TORN_CACHE_TTL_SECS` (enables the in-memory response cache; fallback TTL in seconds for operations without a documented upstream cache duration)
- `TORN_VALIDATION` (`tolerant` default, or `strict`: client-wide decode mode)

## Optional Live Test Settings

Ignored live tests are in `tests/live_torn_smoke.rs` and `tests/live_sweep.rs` (the sweep decodes every operation reachable with the key owner's ids).

- `TORN_API_KEY`, else the first key in `TORN_API_KEYS`.
- `TORN_LIVE_TEST_USER_ID` (default: `3637232`)
- `TORN_LIVE_TEST_ITEM_ID` (default: `1`)
- `TORN_LIVE_TEST_REQUIRE_RUNTIME_FALLBACK`
  - set to `true`/`1`/`yes` to hard-fail if runtime v2->v1 fallback is not observed in the fallback smoke test.

## Live Test Command

```bash
cargo test --test live_torn_smoke -- --ignored
cargo test --test live_sweep -- --ignored --nocapture
```

## Notes

- Keep `.env` local and never commit real keys.
- Keep live calls bounded (`limit`, narrow ranges) when validating endpoint behavior.
