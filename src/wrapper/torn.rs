//! Torn resource wrapper APIs.

use crate::client::{DataRequestOptions, TornClient};
use crate::models::generated::RawSelectionBundle;
use crate::models::generated::openapi::TornHalloweenResponse;
use crate::models::generated::openapi::TornHeadlinesResponse;
use crate::models::generated::openapi::TornItemBonusesResponse;
use crate::models::generated::openapi::TornMuseumResponse;
use crate::models::generated::openapi::TornRankedWarTemplatesResponse;
use crate::models::generated::openapi::{
    AttackLogResponse, TimestampResponse, TornBountiesResponse, TornCalendarResponse,
    TornCrimesResponse, TornEducationResponse, TornEliminationTeamPlayersResponse,
    TornEliminationTeamsResponse, TornFactionHofResponse, TornFactionTreeResponse, TornHofResponse,
    TornHonorsResponse, TornItemAmmoResponse, TornItemModsResponse, TornItemsResponse,
    TornLogCategoriesResponse, TornLogTypesResponse, TornLookupResponse, TornMedalsResponse,
    TornMeritsResponse, TornOrganizedCrimeResponse, TornProperties, TornSubcrimesResponse,
    TornTerritoriesResponse,
};
use crate::models::generated::openapi::{
    TornBankResponse, TornCardsResponse, TornCityShopsResponse, TornCityStatsResponse,
    TornCompaniesResponse, TornGymsResponse, TornItemDetailsResponse, TornItemStatsResponse,
    TornPokerTablesResponse, TornRockPaperScissorsResponse, TornSearchForCashResponse,
    TornShopliftingResponse,
};
use crate::models::manual::torn::{
    TornCompetitionBundle, TornOrganisedCrimesBundle, TornPawnshopBundle, TornStockBundle,
    TornStocksBundle,
};
use crate::transport::HttpTransport;
use crate::wrapper::error::SdkError;
use crate::wrapper::internal::{
    execute_raw, execute_typed, validate_range, validate_required_path_arg,
    validate_required_query_arg, validate_selection, validate_selections,
};
use crate::wrapper::options::BaseOptions;

macro_rules! raw_selection_methods {
    ($options:ty; $($method:ident => $selection:literal),* $(,)?) => {
        $(
            #[doc = concat!("Convenience helper for raw `torn.", $selection, "`.")]
            pub async fn $method(&self, options: $options) -> Result<RawSelectionBundle, SdkError> {
                self.raw_selection($selection, options).await
            }
        )*
    };
}

#[derive(Debug, Clone, Default)]
/// Options for `torn` wrapper requests.
pub struct TornOptions {
    /// Shared base options.
    pub base: BaseOptions,
    /// Optional `crimeId`.
    pub crime_id: Option<String>,
    /// Optional ids list for specific typed selections.
    pub ids: Option<String>,
    /// Optional `logCategoryId`.
    pub log_category_id: Option<String>,
    /// Optional `stockId`.
    pub stock_id: Option<String>,
}

impl TornOptions {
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

    /// Selects a specific city shop.
    pub fn with_shop_id(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.base = self
            .base
            .with_id(value.clone())
            .with_extra_path_arg("shopId", value);
        self
    }

    /// Selects a specific company type.
    pub fn with_type_id(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.base = self
            .base
            .with_id(value.clone())
            .with_extra_path_arg("typeId", value);
        self
    }

    /// Sets `crimeId`.
    pub fn with_crime_id(mut self, value: impl Into<String>) -> Self {
        self.crime_id = Some(value.into());
        self
    }

    /// Sets the `ids` path argument used by some typed selections.
    pub fn with_ids(mut self, value: impl Into<String>) -> Self {
        self.ids = Some(value.into());
        self
    }

    /// Sets `logCategoryId`.
    pub fn with_log_category_id(mut self, value: impl Into<String>) -> Self {
        self.log_category_id = Some(value.into());
        self
    }

    /// Sets `stockId`.
    pub fn with_stock_id(mut self, value: impl Into<String>) -> Self {
        self.stock_id = Some(value.into());
        self
    }

    pub(crate) fn into_data_request_options(self) -> DataRequestOptions {
        let mut options = self.base.into_data_request_options();
        if let Some(value) = self.crime_id {
            if options.id.is_none() {
                options = options.with_id(value.clone());
            }
            options = options.with_path_arg("crimeId", value);
        }
        if let Some(value) = self.ids {
            if options.id.is_none() {
                options = options.with_id(value.clone());
            }
            options = options.with_path_arg("ids", value);
        }
        if let Some(value) = self.log_category_id {
            if options.id.is_none() {
                options = options.with_id(value.clone());
            }
            options = options.with_path_arg("logCategoryId", value);
        }
        if let Some(value) = self.stock_id {
            if options.id.is_none() {
                options = options.with_id(value.clone());
            }
            options = options.with_path_arg("stockId", value);
        }
        options
    }
}

#[derive(Debug, Clone, Copy)]
/// Torn resource API entrypoint.
pub struct TornApi<'a, T: HttpTransport> {
    pub(crate) client: &'a TornClient<T>,
}

impl<T: HttpTransport> TornApi<'_, T> {
    /// Supported `torn` selections validated by wrapper helpers.
    pub const SUPPORTED_SELECTIONS: &'static [&'static str] = &[
        "halloween",
        "headlines",
        "rankedwartemplates",
        "museum",
        "merits",
        "medals",
        "organisedcrimes",
        "pawnshop",
        "organizedcrimes",
        "itemstats",
        "items",
        "logcategories",
        "lookup",
        "logtypes",
        "stocks",
        "stats",
        "subcrimes",
        "timestamp",
        "territory",
        "properties",
        "pokertables",
        "rockpaperscissors",
        "shoplifting",
        "searchforcash",
        "companies",
        "cityshops",
        "competition",
        "education",
        "crimes",
        "bank",
        "attacklog",
        "bounties",
        "cards",
        "calendar",
        "honors",
        "itembonuses",
        "hof",
        "itemammo",
        "itemmods",
        "itemdetails",
        "eliminationteam",
        "elimination",
        "factionhof",
        "gyms",
        "factiontree",
    ];

    /// Typed helper for `torn.museum` using the live OpenAPI schema.
    pub async fn museum(&self, options: TornOptions) -> Result<TornMuseumResponse, SdkError> {
        validate_options_for_selection("museum", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["museum".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.halloween`. Requires a Minimal access key.
    pub async fn halloween(&self, options: TornOptions) -> Result<TornHalloweenResponse, SdkError> {
        validate_options_for_selection("halloween", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["halloween".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.headlines`. Requires a Public access key.
    ///
    /// Headlines keep their HTML unless `striptags(true)` is set (upstream default `false`).
    /// `id` and `link` are `None` for headlines without a target (for example urgent notices).
    pub async fn headlines(&self, options: TornOptions) -> Result<TornHeadlinesResponse, SdkError> {
        validate_options_for_selection("headlines", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["headlines".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.rankedwartemplates` (spec 6.22.0). Requires a Public access key.
    ///
    /// Every ranked war mode and special rule; the names match the `template.mode` and
    /// `template.rules` values of the faction ranked war selections. `description` is `None`
    /// for entries without one.
    pub async fn rankedwartemplates(
        &self,
        options: TornOptions,
    ) -> Result<TornRankedWarTemplatesResponse, SdkError> {
        validate_options_for_selection("rankedwartemplates", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["rankedwartemplates".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Returns the underlying low-level client.
    pub fn raw_client(&self) -> &TornClient<T> {
        self.client
    }

    /// Typed helper for `torn.calendar`.
    pub async fn calendar(&self, options: TornOptions) -> Result<TornCalendarResponse, SdkError> {
        validate_options_for_selection("calendar", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["calendar".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.items`.
    pub async fn items(&self, options: TornOptions) -> Result<TornItemsResponse, SdkError> {
        validate_options_for_selection("items", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["items".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.itembonuses` (Public key). Without ids it lists every weapon and armor bonus.
    pub async fn itembonuses(
        &self,
        options: TornOptions,
    ) -> Result<TornItemBonusesResponse, SdkError> {
        validate_options_for_selection("itembonuses", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["itembonuses".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.honors`.
    pub async fn honors(&self, options: TornOptions) -> Result<TornHonorsResponse, SdkError> {
        validate_options_for_selection("honors", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["honors".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.medals`.
    pub async fn medals(&self, options: TornOptions) -> Result<TornMedalsResponse, SdkError> {
        validate_options_for_selection("medals", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["medals".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.logcategories`.
    pub async fn logcategories(
        &self,
        options: TornOptions,
    ) -> Result<TornLogCategoriesResponse, SdkError> {
        validate_options_for_selection("logcategories", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["logcategories".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.logtypes`.
    pub async fn logtypes(&self, options: TornOptions) -> Result<TornLogTypesResponse, SdkError> {
        validate_options_for_selection("logtypes", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["logtypes".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.merits`.
    pub async fn merits(&self, options: TornOptions) -> Result<TornMeritsResponse, SdkError> {
        validate_options_for_selection("merits", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["merits".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.itemammo`.
    pub async fn itemammo(&self, options: TornOptions) -> Result<TornItemAmmoResponse, SdkError> {
        validate_options_for_selection("itemammo", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["itemammo".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.itemmods`.
    pub async fn itemmods(&self, options: TornOptions) -> Result<TornItemModsResponse, SdkError> {
        validate_options_for_selection("itemmods", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["itemmods".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.properties`.
    pub async fn properties(&self, options: TornOptions) -> Result<TornProperties, SdkError> {
        validate_options_for_selection("properties", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["properties".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for the `torn.stocks` collection endpoint.
    pub async fn stocks(&self, options: TornOptions) -> Result<TornStocksBundle, SdkError> {
        validate_options_for_selection("stocks", &options)?;
        if options.stock_id.is_some() || options.base.id.is_some() {
            return Err(SdkError::Validation(
                "torn.stocks list helper does not accept stockId; use torn.stock() instead"
                    .to_string(),
            ));
        }
        execute_typed(
            self.client,
            "torn",
            vec!["stocks".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for the single-stock `torn.stocks` detail endpoint.
    pub async fn stock(&self, options: TornOptions) -> Result<TornStockBundle, SdkError> {
        validate_options_for_selection("stocks", &options)?;
        validate_required_path_arg(
            "torn",
            "stocks",
            "stockId",
            options.stock_id.is_some() || options.base.id.is_some(),
        )?;
        execute_typed(
            self.client,
            "torn",
            vec!["stocks".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.bounties`.
    pub async fn bounties(&self, options: TornOptions) -> Result<TornBountiesResponse, SdkError> {
        validate_options_for_selection("bounties", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["bounties".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.bank` using the live OpenAPI schema.
    pub async fn bank(&self, options: TornOptions) -> Result<TornBankResponse, SdkError> {
        validate_options_for_selection("bank", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["bank".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for stable `torn.attacklog`.
    pub async fn attacklog(&self, options: TornOptions) -> Result<AttackLogResponse, SdkError> {
        validate_options_for_selection("attacklog", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["attacklog".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.cards` using the live OpenAPI schema.
    pub async fn cards(&self, options: TornOptions) -> Result<TornCardsResponse, SdkError> {
        validate_options_for_selection("cards", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["cards".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.cityshops` using the live OpenAPI schema.
    pub async fn cityshops(&self, options: TornOptions) -> Result<TornCityShopsResponse, SdkError> {
        validate_options_for_selection("cityshops", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["cityshops".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.companies` using the live OpenAPI schema.
    pub async fn companies(&self, options: TornOptions) -> Result<TornCompaniesResponse, SdkError> {
        validate_options_for_selection("companies", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["companies".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.gyms` using the live OpenAPI schema.
    pub async fn gyms(&self, options: TornOptions) -> Result<TornGymsResponse, SdkError> {
        validate_options_for_selection("gyms", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["gyms".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.itemstats` using the live OpenAPI schema.
    pub async fn itemstats(&self, options: TornOptions) -> Result<TornItemStatsResponse, SdkError> {
        validate_options_for_selection("itemstats", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["itemstats".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for conservative `torn.itemdetails`.
    pub async fn itemdetails(
        &self,
        options: TornOptions,
    ) -> Result<TornItemDetailsResponse, SdkError> {
        validate_options_for_selection("itemdetails", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["itemdetails".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for fallback `torn.pawnshop`.
    pub async fn pawnshop(&self, options: TornOptions) -> Result<TornPawnshopBundle, SdkError> {
        validate_options_for_selection("pawnshop", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["pawnshop".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.pokertables` using the live OpenAPI schema.
    pub async fn pokertables(
        &self,
        options: TornOptions,
    ) -> Result<TornPokerTablesResponse, SdkError> {
        validate_options_for_selection("pokertables", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["pokertables".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.lookup`.
    pub async fn lookup(&self, options: TornOptions) -> Result<TornLookupResponse, SdkError> {
        validate_options_for_selection("lookup", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["lookup".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.timestamp`.
    pub async fn timestamp(&self, options: TornOptions) -> Result<TimestampResponse, SdkError> {
        validate_options_for_selection("timestamp", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["timestamp".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for fallback `torn.competition`.
    pub async fn competition(
        &self,
        options: TornOptions,
    ) -> Result<TornCompetitionBundle, SdkError> {
        validate_options_for_selection("competition", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["competition".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.crimes`.
    pub async fn crimes(&self, options: TornOptions) -> Result<TornCrimesResponse, SdkError> {
        validate_options_for_selection("crimes", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["crimes".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.education`.
    pub async fn education(&self, options: TornOptions) -> Result<TornEducationResponse, SdkError> {
        validate_options_for_selection("education", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["education".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.elimination`.
    pub async fn elimination(
        &self,
        options: TornOptions,
    ) -> Result<TornEliminationTeamsResponse, SdkError> {
        validate_options_for_selection("elimination", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["elimination".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for conservative `torn.eliminationteam`.
    pub async fn eliminationteam(
        &self,
        options: TornOptions,
    ) -> Result<TornEliminationTeamPlayersResponse, SdkError> {
        validate_options_for_selection("eliminationteam", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["eliminationteam".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.factionhof`.
    pub async fn factionhof(
        &self,
        options: TornOptions,
    ) -> Result<TornFactionHofResponse, SdkError> {
        validate_options_for_selection("factionhof", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["factionhof".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.factiontree`.
    pub async fn factiontree(
        &self,
        options: TornOptions,
    ) -> Result<TornFactionTreeResponse, SdkError> {
        validate_options_for_selection("factiontree", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["factiontree".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.hof`.
    pub async fn hof(&self, options: TornOptions) -> Result<TornHofResponse, SdkError> {
        validate_options_for_selection("hof", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["hof".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for fallback `torn.organisedcrimes`.
    pub async fn organisedcrimes(
        &self,
        options: TornOptions,
    ) -> Result<TornOrganisedCrimesBundle, SdkError> {
        validate_options_for_selection("organisedcrimes", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["organisedcrimes".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.organizedcrimes`.
    pub async fn organizedcrimes(
        &self,
        options: TornOptions,
    ) -> Result<TornOrganizedCrimeResponse, SdkError> {
        validate_options_for_selection("organizedcrimes", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["organizedcrimes".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.rockpaperscissors` using the live OpenAPI schema.
    pub async fn rockpaperscissors(
        &self,
        options: TornOptions,
    ) -> Result<TornRockPaperScissorsResponse, SdkError> {
        validate_options_for_selection("rockpaperscissors", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["rockpaperscissors".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.searchforcash` using the live OpenAPI schema.
    pub async fn searchforcash(
        &self,
        options: TornOptions,
    ) -> Result<TornSearchForCashResponse, SdkError> {
        validate_options_for_selection("searchforcash", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["searchforcash".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.shoplifting` using the live OpenAPI schema.
    pub async fn shoplifting(
        &self,
        options: TornOptions,
    ) -> Result<TornShopliftingResponse, SdkError> {
        validate_options_for_selection("shoplifting", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["shoplifting".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.stats` using the live OpenAPI schema.
    pub async fn stats(&self, options: TornOptions) -> Result<TornCityStatsResponse, SdkError> {
        validate_options_for_selection("stats", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["stats".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.subcrimes`.
    pub async fn subcrimes(&self, options: TornOptions) -> Result<TornSubcrimesResponse, SdkError> {
        validate_options_for_selection("subcrimes", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["subcrimes".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `torn.territory`.
    pub async fn territory(
        &self,
        options: TornOptions,
    ) -> Result<TornTerritoriesResponse, SdkError> {
        validate_options_for_selection("territory", &options)?;
        execute_typed(
            self.client,
            "torn",
            vec!["territory".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes a single validated selection and returns a raw JSON bundle.
    pub async fn raw_selection(
        &self,
        selection: &str,
        options: TornOptions,
    ) -> Result<RawSelectionBundle, SdkError> {
        validate_selection("torn", selection)?;
        validate_options_for_selection(selection, &options)?;
        execute_raw(
            self.client,
            "torn",
            vec![selection.to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes multiple validated selections and returns a raw JSON bundle.
    pub async fn raw_selections<S, I>(
        &self,
        selections: I,
        options: TornOptions,
    ) -> Result<RawSelectionBundle, SdkError>
    where
        S: Into<String>,
        I: IntoIterator<Item = S>,
    {
        let selection_values = selections.into_iter().map(Into::into).collect::<Vec<_>>();
        validate_selections("torn", &selection_values)?;
        for selection in &selection_values {
            validate_options_for_selection(selection, &options)?;
        }
        execute_raw(
            self.client,
            "torn",
            selection_values,
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes one validated selection and deserializes into a caller type.
    pub async fn typed_selection<R>(
        &self,
        selection: &str,
        options: TornOptions,
    ) -> Result<R, SdkError>
    where
        R: serde::de::DeserializeOwned,
    {
        validate_selection("torn", selection)?;
        validate_options_for_selection(selection, &options)?;
        execute_typed(
            self.client,
            "torn",
            vec![selection.to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    raw_selection_methods!(TornOptions;
        halloween_raw => "halloween",
        headlines_raw => "headlines",
        museum_raw => "museum",

        merits_raw => "merits",
        medals_raw => "medals",
        organisedcrimes_raw => "organisedcrimes",
        pawnshop_raw => "pawnshop",
        organizedcrimes_raw => "organizedcrimes",
        itemstats_raw => "itemstats",
        items_raw => "items",
        logcategories_raw => "logcategories",
        lookup_raw => "lookup",
        logtypes_raw => "logtypes",
        stocks_raw => "stocks",
        stats_raw => "stats",
        subcrimes_raw => "subcrimes",
        timestamp_raw => "timestamp",
        territory_raw => "territory",
        properties_raw => "properties",
        pokertables_raw => "pokertables",
        rockpaperscissors_raw => "rockpaperscissors",
        shoplifting_raw => "shoplifting",
        searchforcash_raw => "searchforcash",
        companies_raw => "companies",
        cityshops_raw => "cityshops",
        competition_raw => "competition",
        education_raw => "education",
        crimes_raw => "crimes",
        bank_raw => "bank",
        attacklog_raw => "attacklog",
        bounties_raw => "bounties",
        cards_raw => "cards",
        calendar_raw => "calendar",
        honors_raw => "honors",
        itembonuses_raw => "itembonuses",
        hof_raw => "hof",
        itemammo_raw => "itemammo",
        itemmods_raw => "itemmods",
        itemdetails_raw => "itemdetails",
        eliminationteam_raw => "eliminationteam",
        elimination_raw => "elimination",
        factionhof_raw => "factionhof",
        gyms_raw => "gyms",
        factiontree_raw => "factiontree",
    );
}

fn validate_options_for_selection(selection: &str, options: &TornOptions) -> Result<(), SdkError> {
    validate_range("torn", options.base.from, options.base.to)?;

    match selection {
        "attacklog" => {
            validate_required_query_arg("torn", selection, "log", options.base.log.is_some())?;
        }
        "itemstats" | "itemdetails" => {
            validate_required_path_arg(
                "torn",
                selection,
                "ids",
                options.ids.is_some() || options.base.id.is_some(),
            )?;
        }
        "subcrimes" => {
            validate_required_path_arg(
                "torn",
                selection,
                "crimeId",
                options.crime_id.is_some() || options.base.id.is_some(),
            )?;
        }
        "eliminationteam" => {
            validate_required_path_arg("torn", selection, "id", options.base.id.is_some())?;
        }
        _ => {}
    }

    Ok(())
}
