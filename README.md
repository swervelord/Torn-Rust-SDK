# Torn Rust SDK

Typed, async Rust client for the [Torn](https://www.torn.com) API: every v2 endpoint as a typed
method, with key pooling, rate limiting, retries, batching and pagination handled for you.

Supports Torn API v2 **6.24.1** (v1 is used only for the few selections v2 does not serve).
Requires Rust 1.85 or newer.

## Install

```sh
cargo add torn-sdk --git https://github.com/swervelord/Torn-Rust-SDK --tag v1.1.0
cargo add tokio --features macros,rt-multi-thread
```

Or in `Cargo.toml`:

```toml
[dependencies]
torn-sdk = { git = "https://github.com/swervelord/Torn-Rust-SDK", tag = "v1.1.0" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The library is imported as `torn_sdk`. A crates.io release is planned.

## Quickstart

Create an API key at <https://www.torn.com/preferences.php#tab=api>, then:

```sh
export TORN_API_KEY=your_key   # or put TORN_API_KEY=... in a .env file
```

```rust,no_run
use torn_sdk::{TornSdk, UserOptions, UserTarget};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sdk = TornSdk::from_env()?;

    let me = sdk.user().profile(UserTarget::me()).await?;
    println!("{} [{}], level {}", me.profile.name, me.profile.id, me.profile.level);

    let bars = sdk.user().bars(UserOptions::default()).await?;
    println!("energy {}/{}", bars.bars.energy.current, bars.bars.energy.maximum);
    Ok(())
}
```

## Authentication & keys

- `TornSdk::from_env()` reads `TORN_API_KEY`, or `TORN_API_KEYS` (comma-separated, takes
  precedence), from the environment or a `./.env` file. `TornSdk::with_key(key)` and
  `TornSdk::with_keys(keys, config)` take keys directly. See [`.env.example`](.env.example) and
  the [environment guide](docs/guides/ENVIRONMENT.md) for every setting.
- Keys are sent in the `Authorization: ApiKey <key>` header, never in a URL, and are redacted
  (`***abcd`) in every `Debug`/`Display` output, error, hook payload and report.
- With several keys, requests round-robin over the healthy ones. A key Torn rejects is taken out
  of rotation automatically (see [Errors](#errors)).

```rust,no_run
use torn_sdk::{ExecutorConfig, TornSdk};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let keys: Vec<String> = std::env::var("TORN_API_KEYS")?
        .split(',')
        .map(|key| key.trim().to_string())
        .collect();
    // Look up which keys belong to the same player (they share one rate limit).
    let config = ExecutorConfig { detect_key_owners: true, ..ExecutorConfig::default() };
    let sdk = TornSdk::with_keys(keys, config)?;

    for key in sdk.client().key_states() {
        println!("{} {:?}, {} requests left", key.key_hint, key.state, key.remaining);
    }
    Ok(())
}
```

## Typed calls

There are two typed layers; both return the models generated from the Torn OpenAPI spec.

- Resource helpers: `sdk.user()`, `faction()`, `market()`, `torn()`, `company()`, `forum()`,
  `key()`, `property()`, `racing()`, with one method per selection and an options builder.
- `sdk.openapi()`: every v2 operation (250 of them), named after the spec's operation id
  (`getFactionMembers` becomes `get_faction_members`), with a generated parameter struct.

```rust,no_run
use torn_sdk::models::generated::openapi::ItemMarketListingsItem;
use torn_sdk::{FactionOptions, MarketOptions, TornSdk};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sdk = TornSdk::from_env()?;

    // Faction roster: who is online, who is in hospital.
    let faction = sdk.faction().members(FactionOptions::default().with_id("8076")).await?;
    for member in &faction.members {
        println!(
            "{:<20} lvl {:>3}  {:?}  {}",
            member.name, member.level, member.last_action.status, member.status.description
        );
    }

    // Cheapest Xanax (item 206) listings on the item market.
    let market = sdk.market().itemmarket(MarketOptions::default().with_id("206")).await?;
    for listing in market.itemmarket.listings.iter().take(5) {
        // Stackable items and items with unique stats have different listing shapes.
        let (price, amount) = match listing {
            ItemMarketListingsItem::Variant1(unique) => (unique.price, unique.amount),
            ItemMarketListingsItem::Variant2(stack) => (stack.price, stack.amount),
            ItemMarketListingsItem::Unknown(_) => continue,
        };
        println!("{}: ${price} x{amount}", market.itemmarket.item.name);
    }
    Ok(())
}
```

Every method and model is listed in the API docs: run `cargo doc --open`, or see
<https://docs.rs/torn-sdk> once the crate is published.

## Batching

Ask for several selections of one resource and the SDK sends as few requests as possible:
combinable selections go into one v2 request, selections that need their own endpoint are sent
separately, and the results are merged. `report.calls` shows what was sent.

```rust,no_run
use torn_sdk::models::generated::openapi::{UserBars, UserMoneyResponseMoney};
use torn_sdk::{DataRequestOptions, TornSdk};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sdk = TornSdk::from_env()?;
    let report = sdk
        .client()
        .get_user_data(vec!["profile", "bars", "money"], DataRequestOptions::default())
        .await?;
    println!("{} request(s) sent", report.calls.len());

    let bars: UserBars = report.decode_field("bars")?;
    let money: UserMoneyResponseMoney = report.decode_field("money")?;
    println!("nerve {}/{}, wallet ${}", bars.nerve.current, bars.nerve.maximum, money.wallet);
    Ok(())
}
```

If Torn rejects a combination, the batch is split once into single requests; selections that
still fail are listed in `report.failures` and the rest are kept.

## Pagination

Every endpoint that returns `_metadata.links` has a `*_pages` pager, and list endpoints also have
an `*_items` stream that yields typed items across pages. `PageOptions` caps pages or items.

```rust,no_run
use futures_util::StreamExt;
use torn_sdk::TornSdk;
use torn_sdk::models::generated::openapi::FactionNewsCategory;
use torn_sdk::pagination::PageOptions;
use torn_sdk::wrapper::generated::{GetMyAttacksParams, GetMyFactionNewsParams, GetMyLogsParams};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sdk = TornSdk::from_env()?;
    let api = sdk.openapi();

    // Your last 200 attacks; pages are fetched as the stream is consumed.
    let attacks =
        api.get_my_attacks_items(GetMyAttacksParams::default(), PageOptions::default().with_limit(200))?;
    let mut attacks = Box::pin(attacks);
    while let Some(attack) = attacks.next().await {
        let attack = attack?;
        println!("vs {}: {:?}", attack.defender.name, attack.result);
    }

    // Up to 3 pages of your logs (needs a full access key).
    let mut pages =
        api.get_my_logs_pages(GetMyLogsParams::default(), PageOptions::default().with_max_pages(3))?;
    while let Some(page) = pages.next_page().await {
        for entry in page?.log {
            println!("{} {}", entry.timestamp, entry.details.title);
        }
    }

    // Faction attack news, collected into a Vec.
    let news: Vec<_> = api
        .get_my_faction_news_items(
            GetMyFactionNewsParams::new(FactionNewsCategory::Attack),
            PageOptions::default().with_limit(50),
        )?
        .collect()
        .await;
    println!("{} news entries", news.len());
    Ok(())
}
```

Pagers use the same key pool and rate limits as single calls, and refuse links that point to any
host other than the Torn API.

## Errors

Every fallible call returns `SdkError` (or `ClientError` for the lower-level client). Import the
`ErrorClass` trait to read the Torn error code and classify the failure:

```rust,no_run
use torn_sdk::errors::ErrorClass;
use torn_sdk::{TornErrorCode, TornSdk, UserTarget};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sdk = TornSdk::from_env()?;
    match sdk.user().profile(UserTarget::me()).await {
        Ok(me) => println!("hello {}", me.profile.name),
        Err(error) => match error.error_code() {
            Some(TornErrorCode::IncorrectKey) => eprintln!("that API key is wrong"),
            Some(TornErrorCode::ApiKeyPaused | TornErrorCode::KeyTemporaryDisabled) => {
                eprintln!("key paused, or its owner has been inactive")
            }
            Some(TornErrorCode::AccessLevelTooLow) => eprintln!("this call needs a higher access level"),
            Some(TornErrorCode::TooManyRequests) => eprintln!("rate limited, try again shortly"),
            _ => eprintln!("request failed: {error}"),
        },
    }
    Ok(())
}
```

What the SDK does with the Torn errors you are most likely to see:

| Code | Meaning | SDK behavior |
| --- | --- | --- |
| 2 | Incorrect key | Key removed from rotation; the next key is tried |
| 5 | Too many requests | Key marked rate-limited; another key is used, or the call waits |
| 8 | IP blocked | Fails immediately, no retry |
| 10, 13, 18 | Owner in federal jail, owner inactive, key paused | Key removed from rotation; the next key is tried |
| 14 | Daily read limit reached | Key skipped until the next UTC midnight |
| 16 | Access level too low | The next key is tried (the key stays usable for other calls) |
| 12, 17, 24, 31 | Temporary Torn-side errors | Retried with backoff |
| 22, 23 | Only available in API v1 / v2 | Sent once more on the other API version |

When no usable key is left, the call fails with `ExecutorError::NoUsableKeys` and `error.code()`
still reports the last Torn code. `is_key_error()`, `is_rate_limit()`, `is_access_error()` and
`is_retryable()` cover the common checks. Decode failures (`SdkError::Decode`) carry the JSON
path and the raw response. Details: [error guide](docs/guides/ERRORS.md).

## Rate limits & retries

- Torn allows **100 requests per user per rolling 60 seconds**, shared by all keys of that player,
  and **5,000 per IP per rolling 60 seconds**. Each request ages out on its own; there is no
  fixed-minute reset. The SDK tracks a rolling 60-second window per key, so normal use never hits code 5: when every
  key is out of budget, the call waits for the window instead of failing.
- Group keys of the same player with `ExecutorConfig::key_groups`, or let the SDK find them with
  `detect_key_owners: true`.
- All keys also share a rolling 5000-request per-IP budget. Budgets are local to the process:
  other processes or services using the same player's keys or IP are invisible to it, and a key
  whose owner is unknown is budgeted on its own.
- Torn logs requests it answers from its own cache (`is_cached` in `key/log`), but those use no
  key quota; responses from the SDK's optional cache make no request at all.
- Torn currently sends errors with HTTP 200. `ExecutorConfig { http_status_codes: true, .. }` (or
  `TORN_HTTP_STATUS_CODES=true`) sends `X-Http-Status-Codes: true` on v2 requests so errors carry
  their real status; Torn plans this as the v2 default on June 1, 2027. Either way the JSON error
  body is decoded into `ExecutorError::Api` with `code` and `status`.
- HTTP 429/5xx, network errors and temporary Torn errors are retried with exponential backoff
  (500 ms base, full jitter, 30 s cap), honoring `Retry-After`. `max_attempts` defaults to 4.
- `ExecutionOptions::with_deadline` bounds a call including waits and retries;
  `with_cancel(CancellationToken)` aborts it from another task.
- Torn does not allow API traffic through proxies, so the HTTP client ignores proxy settings.

Tune limits and retries through `ExecutorConfig` or the `TORN_*` environment variables.

## Access levels

Each Torn key has an access level: public, minimal, limited, full (or custom). Every method's
docs state the level it needs, and the table is available at runtime:

| Example call | Needs |
| --- | --- |
| `user().profile`, `faction().members`, `market().itemmarket`, `torn().items` | Public |
| `user().bars`, faction news | Minimal |
| `user().attacks`, `user().money`, `user().events` | Limited |
| `user().log` | Full |

```rust
use torn_sdk::access;

let logs = access::operation("getMyLogs").unwrap();
println!("{} needs {:?} access", logs.path, logs.access);
println!("user.bars needs {:?}", access::selection_access("user", "bars"));
```

Set `check_access: true` in `ExecutorConfig` (with `key_access` or `detect_key_owners`) to get
`ExecutorError::InsufficientAccess` before a request the key cannot make is sent.

## Forward compatibility

- Enums are open: a value Torn adds later decodes as `Unknown("...")` instead of failing, and
  serializes back unchanged.
- Unknown response fields are ignored by default. Set `ExecutorConfig::decode_mode` to
  `DecodeMode::Strict` (or `TORN_VALIDATION=strict`) to turn them into errors, which is useful in
  tests.
- Selection names and query parameters the SDK does not know yet are passed to Torn as-is
  (`raw_selection`, `with_extra_filter`).
- Spec errors confirmed against live responses are corrected in
  `spec/shared/spec-overrides.json`.

## Caching

Off by default. Turn it on with
`ExecutorConfig { cache: Some(CacheConfig::in_memory(1024)), .. }` or `TORN_CACHE_TTL_SECS=29`.
Successful responses are cached for the duration Torn documents (29 s), errors never are, and a
cached response is only served to keys of the same player. Implement `ResponseCache` to plug in
another store.

## Hooks

Observe every request, response, retry and error, for logging or metrics:

```rust,no_run
use torn_sdk::{
    ExecutorConfig, Hooks, ReqwestTransport, RequestExecutor, RequestPlanner, TornClient, TornSdk,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let hooks = Hooks::default()
        .on_request(|event| println!("-> {} (attempt {})", event.url, event.attempt))
        .on_retry(|event| println!("retrying in {:?}: {:?}", event.retry_delay, event.error))
        .on_error(|event| eprintln!("failed: {:?}", event.error));

    let config = ExecutorConfig::default();
    let transport = ReqwestTransport::new(config.timeout, config.user_agent.clone())?;
    let key = std::env::var("TORN_API_KEY")?;
    let executor = RequestExecutor::new(transport, vec![key], config)?.with_hooks(hooks);
    let sdk = TornSdk::new(TornClient::new(RequestPlanner::embedded(), executor));
    let _ = sdk;
    Ok(())
}
```

Event URLs never contain the key; events carry the redacted key hint, status, duration and Torn
error code.

## Testing

`torn_sdk::testing` lets you test your bot or app without network access: a scripted
`MockTransport`, fixture loaders, and `mock_sdk()`, which uses a virtual clock so retries and
rate-limit waits finish instantly.

```rust
use torn_sdk::UserTarget;
use torn_sdk::testing::{MockTransport, mock_sdk};

#[tokio::main] // in your test suite: #[tokio::test]
async fn main() {
    let mock = MockTransport::new().respond_json(serde_json::json!({
        "profile": {"id": 1, "name": "Chedburn", "level": 15, "gender": "Male",
                    "status": {"description": "Okay", "details": null, "state": "Okay",
                               "color": "green", "until": null}}
    }));
    let sdk = mock_sdk(mock.clone(), "TESTKEY000000001");

    let basic = sdk.user().basic(UserTarget::me()).await.unwrap();
    assert_eq!(basic.profile.name, "Chedburn");
    mock.assert_request(0, "/user");
    mock.assert_query_subset(0, [("selections", "basic")]);
}
```

## Raw access

For anything the typed layer does not cover, send a request yourself and get JSON back:

```rust,no_run
use std::collections::BTreeMap;
use torn_sdk::{ExecutionOptions, TornSdk};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sdk = TornSdk::from_env()?;
    let query = BTreeMap::from([("limit".to_string(), "5".to_string())]);
    let json = sdk.client().raw_get("/user/attacks", query, ExecutionOptions::default()).await?;
    println!("{json:#}");
    Ok(())
}
```

`raw_get_typed::<T>()` decodes into any model, and resource helpers have `*_raw`,
`raw_selection(s)` and `typed_selection::<T>()` variants.

## Helpers

`torn_sdk::helpers` builds Torn web links (profile, attack, faction, company, bazaar, item
market, trade, forum thread, property, send message) for bot replies, and converts Torn City
Time (TCT, which is UTC): `format_tct`, `tct_now`, `next_tct_midnight`, `ms_until_tct_midnight`
and more.

```rust
use torn_sdk::helpers;

println!("{}", helpers::profile_url(1));
println!("{}", helpers::format_tct(1_700_000_000));
```

## Versioning

The crate follows semantic versioning. A Torn API update that only adds endpoints, fields or
values ships as a minor release; anything that breaks existing code ships as a major release and
is described in the [changelog](CHANGELOG.md). `torn_sdk::SPEC_VERSION` reports the Torn API
version a build targets.

## Regenerating from a new Torn API spec

Models, endpoint methods and metadata are generated from `spec/torn-openapi-current.json` by the
`tools/codegen` workspace member, which is not part of the published crate:

```sh
cargo run -p torn-sdk-codegen -- refresh            # download the latest spec from torn.com
cargo run -p torn-sdk-codegen -- generate           # regenerate the code from the pinned spec
cargo run -p torn-sdk-codegen -- generate --check   # what CI runs: fail if anything is stale
cargo test --workspace --all-targets
```

`refresh --spec path/to/openapi.json` pins a local file instead of downloading. Generated files
start with a "Do not edit" header; corrections to the spec go in
`spec/shared/spec-overrides.json`.

## License

MIT, see [LICENSE-MIT](LICENSE-MIT).
