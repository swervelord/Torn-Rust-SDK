//! Market resource wrapper APIs.

use crate::client::{DataRequestOptions, TornClient};
use crate::models::generated::RawSelectionBundle;
use crate::models::generated::openapi::{
    AuctionHouseListingResponse, AuctionHouseResponse, MarketItemMarketResponse,
    MarketLookupResponse, MarketPropertiesResponse, MarketRentalsResponse, TimestampResponse,
};
use crate::models::generated::openapi::{
    MarketItemHistoryResponse, MarketPointsHistoryResponse, PointsMarketResponse,
};
use crate::models::manual::market::MarketBazaarBundle;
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
            #[doc = concat!("Convenience helper for raw `market.", $selection, "`.")]
            pub async fn $method(&self, options: $options) -> Result<RawSelectionBundle, SdkError> {
                self.raw_selection($selection, options).await
            }
        )*
    };
}

#[derive(Debug, Clone, Default)]
/// Options for `market` wrapper requests.
pub struct MarketOptions {
    /// Shared base options.
    pub base: BaseOptions,
    /// Optional `propertyTypeId` for property/rental market endpoints.
    pub property_type_id: Option<String>,
}

impl MarketOptions {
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

    /// Sets `propertyTypeId`.
    pub fn with_property_type_id(mut self, value: impl Into<String>) -> Self {
        self.property_type_id = Some(value.into());
        self
    }

    pub(crate) fn into_data_request_options(self) -> DataRequestOptions {
        let mut options = self.base.into_data_request_options();
        if let Some(value) = self.property_type_id {
            if options.id.is_none() {
                options = options.with_id(value.clone());
            }
            options = options.with_path_arg("propertyTypeId", value);
        }
        options
    }
}

#[derive(Debug, Clone, Copy)]
/// Market resource API entrypoint.
pub struct MarketApi<'a, T: HttpTransport> {
    pub(crate) client: &'a TornClient<T>,
}

impl<T: HttpTransport> MarketApi<'_, T> {
    /// Supported `market` selections validated by wrapper helpers.
    pub const SUPPORTED_SELECTIONS: &'static [&'static str] = &[
        "properties",
        "pointsmarket",
        "timestamp",
        "rentals",
        "lookup",
        "auctionhouselisting",
        "auctionhouse",
        "itemmarket",
        "bazaar",
        "itemhistory",
        "pointshistory",
    ];

    /// Returns the underlying low-level client.
    pub fn raw_client(&self) -> &TornClient<T> {
        self.client
    }

    /// Typed helper for `market.bazaar`.
    pub async fn bazaar(&self, options: MarketOptions) -> Result<MarketBazaarBundle, SdkError> {
        validate_options_for_selection("bazaar", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["bazaar".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `market.lookup`.
    pub async fn lookup(&self, options: MarketOptions) -> Result<MarketLookupResponse, SdkError> {
        validate_options_for_selection("lookup", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["lookup".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `market.timestamp`.
    pub async fn timestamp(&self, options: MarketOptions) -> Result<TimestampResponse, SdkError> {
        validate_options_for_selection("timestamp", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["timestamp".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `market.pointsmarket`.
    pub async fn pointsmarket(
        &self,
        options: MarketOptions,
    ) -> Result<PointsMarketResponse, SdkError> {
        validate_options_for_selection("pointsmarket", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["pointsmarket".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `market.properties`.
    pub async fn properties(
        &self,
        options: MarketOptions,
    ) -> Result<MarketPropertiesResponse, SdkError> {
        validate_options_for_selection("properties", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["properties".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `market.rentals`.
    pub async fn rentals(&self, options: MarketOptions) -> Result<MarketRentalsResponse, SdkError> {
        validate_options_for_selection("rentals", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["rentals".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `market.itemmarket`.
    pub async fn itemmarket(
        &self,
        options: MarketOptions,
    ) -> Result<MarketItemMarketResponse, SdkError> {
        validate_options_for_selection("itemmarket", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["itemmarket".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `market.auctionhouse`.
    pub async fn auctionhouse(
        &self,
        options: MarketOptions,
    ) -> Result<AuctionHouseResponse, SdkError> {
        validate_options_for_selection("auctionhouse", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["auctionhouse".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `market.itemhistory`. Requires a Public access key.
    ///
    /// Requires the item id (`with_id`). Paginated (`limit` 1-1000, default 100; `sort`,
    /// `from`, `to`); `price` and `circulation` are `None` for points without data.
    pub async fn itemhistory(
        &self,
        options: MarketOptions,
    ) -> Result<MarketItemHistoryResponse, SdkError> {
        validate_options_for_selection("itemhistory", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["itemhistory".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `market.pointshistory`. Requires a Public access key.
    ///
    /// Paginated (`limit` 1-1000, default 100; `sort`, `from`, `to`).
    pub async fn pointshistory(
        &self,
        options: MarketOptions,
    ) -> Result<MarketPointsHistoryResponse, SdkError> {
        validate_options_for_selection("pointshistory", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["pointshistory".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `market.auctionhouselisting`.
    pub async fn auctionhouselisting(
        &self,
        options: MarketOptions,
    ) -> Result<AuctionHouseListingResponse, SdkError> {
        validate_options_for_selection("auctionhouselisting", &options)?;
        execute_typed(
            self.client,
            "market",
            vec!["auctionhouselisting".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes a single validated selection and returns a raw JSON bundle.
    pub async fn raw_selection(
        &self,
        selection: &str,
        options: MarketOptions,
    ) -> Result<RawSelectionBundle, SdkError> {
        validate_selection("market", selection)?;
        validate_options_for_selection(selection, &options)?;
        execute_raw(
            self.client,
            "market",
            vec![selection.to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes multiple validated selections and returns a raw JSON bundle.
    pub async fn raw_selections<S, I>(
        &self,
        selections: I,
        options: MarketOptions,
    ) -> Result<RawSelectionBundle, SdkError>
    where
        S: Into<String>,
        I: IntoIterator<Item = S>,
    {
        let selection_values = selections.into_iter().map(Into::into).collect::<Vec<_>>();
        validate_selections("market", &selection_values)?;
        for selection in &selection_values {
            validate_options_for_selection(selection, &options)?;
        }
        execute_raw(
            self.client,
            "market",
            selection_values,
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes one validated selection and deserializes into a caller type.
    pub async fn typed_selection<R>(
        &self,
        selection: &str,
        options: MarketOptions,
    ) -> Result<R, SdkError>
    where
        R: serde::de::DeserializeOwned,
    {
        validate_selection("market", selection)?;
        validate_options_for_selection(selection, &options)?;
        execute_typed(
            self.client,
            "market",
            vec![selection.to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    raw_selection_methods!(MarketOptions;
        properties_raw => "properties",
        pointsmarket_raw => "pointsmarket",
        timestamp_raw => "timestamp",
        rentals_raw => "rentals",
        lookup_raw => "lookup",
        auctionhouselisting_raw => "auctionhouselisting",
        auctionhouse_raw => "auctionhouse",
        itemmarket_raw => "itemmarket",
        bazaar_raw => "bazaar",
        itemhistory_raw => "itemhistory",
        pointshistory_raw => "pointshistory",
    );
}

fn validate_options_for_selection(
    selection: &str,
    options: &MarketOptions,
) -> Result<(), SdkError> {
    validate_range("market", options.base.from, options.base.to)?;

    if matches!(selection, "properties" | "rentals") {
        validate_required_path_arg(
            "market",
            selection,
            "propertyTypeId",
            options.property_type_id.is_some() || options.base.id.is_some(),
        )?;
    }

    if matches!(
        selection,
        "auctionhouselisting" | "itemmarket" | "itemhistory"
    ) {
        validate_required_path_arg("market", selection, "id", options.base.id.is_some())?;
    }

    Ok(())
}
