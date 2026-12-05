# SDK Examples

Short recipes for the typed resource helpers. Each function takes an SDK created with
`TornSdk::from_env()?` (or `with_key` / `with_keys`) and is compiled as part of the test suite.

## User: casino, inventory, trades

```rust,no_run
use torn_sdk::{BaseOptions, ReqwestTransport, SdkError, SortOrder, TornSdk, UserOptions};

async fn user_items(sdk: &TornSdk<ReqwestTransport>) -> Result<(), SdkError> {
    let casino = sdk.user().casino().await?;

    // user.inventory needs a category.
    let inventory = sdk
        .user()
        .inventory(UserOptions::default().with_base(
            BaseOptions::default().with_cat("Other").with_limit(25),
        ))
        .await?;

    let trades = sdk
        .user()
        .trades(UserOptions::default().with_base(
            BaseOptions::default()
                .with_cat("completed")
                .with_sort(SortOrder::Desc)
                .with_limit(10),
        ))
        .await?;

    println!(
        "tokens={} inventory_items={} trades={}",
        casino.casino.tokens,
        inventory.inventory.items.len(),
        trades.trades.len()
    );

    // One trade in detail.
    let trade = sdk.user().trade(UserOptions::default().with_trade_id("12036957")).await?;
    println!("trade {} has {} item(s)", trade.trade.id, trade.trade.items.len());
    Ok(())
}
```

## Forum: threads and posts

```rust,no_run
use torn_sdk::{BaseOptions, ForumOptions, ReqwestTransport, SdkError, TornSdk};

async fn forum(sdk: &TornSdk<ReqwestTransport>) -> Result<(), SdkError> {
    let threads = sdk
        .forum()
        .threads(ForumOptions::default().with_base(BaseOptions::default().with_limit(25)))
        .await?;
    let posts = sdk.forum().posts(ForumOptions::default().with_thread_id("16559714")).await?;
    println!("threads={} posts={}", threads.threads.len(), posts.posts.len());
    Ok(())
}
```

## Key: access log

```rust,no_run
use torn_sdk::{BaseOptions, KeyOptions, ReqwestTransport, SdkError, TornSdk};

async fn key_log(sdk: &TornSdk<ReqwestTransport>) -> Result<(), SdkError> {
    let log = sdk
        .key()
        .log(KeyOptions::default().with_base(BaseOptions::default().with_limit(25)))
        .await?;
    for entry in &log.log {
        println!("{} {}", entry.timestamp, entry.selections);
    }
    Ok(())
}
```

## Market and property

```rust,no_run
use torn_sdk::{
    BaseOptions, MarketOptions, PropertyOptions, ReqwestTransport, SdkError, TornSdk,
};

async fn markets(sdk: &TornSdk<ReqwestTransport>) -> Result<(), SdkError> {
    let points = sdk.market().pointsmarket(MarketOptions::default()).await?;
    let auctions = sdk
        .market()
        .auctionhouse(MarketOptions::default().with_base(BaseOptions::default().with_limit(10)))
        .await?;
    let lookup = sdk.property().lookup(PropertyOptions::default()).await?;
    println!(
        "points listings={} auctions={} property selections={}",
        points.pointsmarket.len(),
        auctions.auctionhouse.len(),
        lookup.selections.len()
    );
    Ok(())
}
```

## Racing

```rust,no_run
use torn_sdk::{BaseOptions, RacingOptions, ReqwestTransport, SdkError, TornSdk};

async fn racing(sdk: &TornSdk<ReqwestTransport>) -> Result<(), SdkError> {
    let tracks = sdk.racing().tracks(RacingOptions::default()).await?;
    let records = sdk
        .racing()
        .records(
            RacingOptions::default()
                .with_track_id("6")
                .with_base(BaseOptions::default().with_cat("D")),
        )
        .await?;
    println!("tracks={} records={}", tracks.tracks.len(), records.records.len());
    Ok(())
}
```

## Torn reference data

```rust,no_run
use torn_sdk::{ReqwestTransport, SdkError, TornOptions, TornSdk};

async fn reference_data(sdk: &TornSdk<ReqwestTransport>) -> Result<(), SdkError> {
    let logtypes = sdk.torn().logtypes(TornOptions::default()).await?;
    let stocks = sdk.torn().stocks(TornOptions::default()).await?;
    println!("logtypes={} stocks={}", logtypes.logtypes.len(), stocks.stocks.len());
    Ok(())
}
```

## Raw JSON

```rust,no_run
use torn_sdk::{BaseOptions, DataRequestOptions, ReqwestTransport, TornSdk, UserOptions};

async fn raw(sdk: &TornSdk<ReqwestTransport>) -> Result<(), Box<dyn std::error::Error>> {
    let events = sdk
        .user()
        .events_raw(UserOptions::default().with_base(
            BaseOptions::default()
                .with_from(1_700_000_000)
                .with_to(1_700_000_300)
                .with_limit(10),
        ))
        .await?;
    println!("{}", events.get("events").is_some());

    let report = sdk
        .client()
        .get_user_data(vec!["networth"], DataRequestOptions::default().with_id("3637232"))
        .await?;
    println!("{}", report.merged_json["networth"]["total"]);
    Ok(())
}
```
