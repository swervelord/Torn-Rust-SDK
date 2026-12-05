# Client API

`TornClient` is the layer under `TornSdk`. Use it when you want to choose selections at runtime,
inspect what was sent, or work with raw JSON. It combines:

- `RequestPlanner`, which turns a resource and a list of selections into HTTP requests (one
  batched v2 request where possible, dedicated endpoints where needed, v1 only for selections v2
  does not serve);
- `RequestExecutor`, which sends them with the key pool, rate limits, retries and fallbacks.

`sdk.client()` returns the client of a `TornSdk`. The examples below use `TornClient` directly.

## Create a client

```rust,no_run
use torn_sdk::{ExecutorConfig, TornClient};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // From TORN_API_KEY / TORN_API_KEYS and the optional TORN_* settings (and ./.env).
    let _client = TornClient::from_env()?;

    // Or from explicit keys and configuration.
    let key = std::env::var("TORN_API_KEY")?;
    let _client = TornClient::from_keys(vec![key], ExecutorConfig::default())?;
    Ok(())
}
```

The capabilities metadata the planner needs is embedded in the crate; no files are read at
runtime.

## Request selections

```rust,no_run
use std::time::Duration;
use torn_sdk::models::generated::openapi::GetUserGenericResponse;
use torn_sdk::{DataRequestOptions, TornClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = TornClient::from_env()?;

    // Raw JSON plus an execution report.
    let report = client
        .get_resource_data(
            "user",
            vec!["profile", "discord"],
            DataRequestOptions::default()
                .with_id("3637232")
                .with_filter("striptags", "true"),
        )
        .await?;
    println!("{} call(s): {}", report.calls.len(), report.merged_json["profile"]["name"]);

    // The same, decoded into the generated envelope (one optional field per selection).
    let typed: GetUserGenericResponse = client
        .get_resource_data_typed(
            "user",
            vec!["profile", "discord"],
            DataRequestOptions::default().with_id("3637232"),
        )
        .await?;
    println!("{}", typed.profile.is_some());

    // Per-call overrides.
    let _report = client
        .get_user_data(
            vec!["profile"],
            DataRequestOptions::default()
                .with_max_attempts(2)
                .with_request_timeout(Duration::from_secs(10)),
        )
        .await?;
    Ok(())
}
```

## Fallback behavior

- A batch Torn rejects with code 4 is split once into single-selection requests; selections that
  still fail are reported in `ExecutionReport::failures`.
- A request answered with code 22 or 23 is sent once more on the other API version.
- Filters are forwarded unchanged on v1 and v2; a v1 reroute moves `id` into the path.
- `ExecutionReport::calls` records the route, strategy and fallback flags of every HTTP call.

## Tips

- Prefer the typed `TornSdk` helpers for payloads you use often; use raw JSON for niche or
  fast-changing data.
- Bound historical queries (`limit`, `from`, `to`) to keep requests small.
