//! User resource wrapper APIs.

use crate::client::{DataRequestOptions, TornClient};
use crate::models::generated::RawSelectionBundle;
use crate::models::generated::openapi::UserBloodTypeResponse;
use crate::models::generated::openapi::UserPlayerListsResponse;
use crate::models::generated::openapi::UserReferralsResponse;
use crate::models::generated::openapi::{
    AttacksFullResponse, AttacksResponse, ReportsResponse, RevivesFullResponse, RevivesResponse,
    TimestampResponse, UserAmmoResponse, UserBarsResponse, UserBasicResponse,
    UserBattleStatsResponse, UserBountiesResponse, UserCalendarResponse, UserCasinoResponse,
    UserCompetitionResponse, UserCooldownsResponse, UserCrimesResponse, UserDiscordResponse,
    UserEducationResponse, UserEnlistedCarsResponse, UserEquipmentResponse, UserEventsResponse,
    UserFactionResponse, UserForumFeedResponse, UserForumFriendsResponse, UserForumPostsResponse,
    UserForumSubscribedThreadsResponse, UserForumThreadsResponse, UserHofResponse,
    UserHonorsResponse, UserIconsResponse, UserInventoryResponse, UserItemMarketResponse,
    UserItemModsResponse, UserJobPointsResponse, UserJobRanksResponse, UserJobResponse,
    UserListResponse, UserLogsResponse, UserLookupResponse, UserMedalsResponse, UserMeritsResponse,
    UserMessagesResponse, UserMissionsResponse, UserMoneyResponse, UserNewEventsResponse,
    UserNewMessagesResponse, UserNotificationsResponse, UserOrganizedCrimeResponse,
    UserPersonalStatsResponse, UserProfileResponse, UserPropertiesResponse, UserPropertyResponse,
    UserRacesResponse, UserRacingRecordsResponse, UserRefillsResponse, UserSkillsResponse,
    UserStocksResponse, UserTradeResponse, UserTradesResponse, UserTravelResponse,
    UserWeaponExpResponse, UserWorkStatsResponse,
};
use crate::models::generated::openapi::{
    UserAuctionHouseResponse, UserBazaarResponse, UserCriminalRecordResponse, UserDisplayResponse,
};
use crate::models::generated::openapi::{UserGymResponse, UserNetworthResponse, UserPerksResponse};
use crate::models::generated::openapi::{UserHalloweenResponse, UserTravelInventoryResponse};
use crate::models::generated::openapi::{
    UserHonorsCategory, UserHonorsDetailedResponse, UserMedalsCategory, UserMedalsDetailedResponse,
};
use crate::models::generated::openapi::{
    UserOrganizedCrimesResponse, UserSearchResponse, UserVirusResponse,
};
use crate::models::support::OpenEnum;
use crate::transport::HttpTransport;
use crate::wrapper::error::SdkError;
use crate::wrapper::internal::{
    execute_raw, execute_text, execute_typed, validate_range, validate_required_path_arg,
    validate_required_query_arg, validate_selection, validate_selections,
};
use crate::wrapper::options::BaseOptions;

macro_rules! raw_selection_methods {
    ($options:ty; $($method:ident => $selection:literal),* $(,)?) => {
        $(
            #[doc = concat!("Convenience helper for raw `user.", $selection, "`.")]
            pub async fn $method(&self, options: $options) -> Result<RawSelectionBundle, SdkError> {
                self.raw_selection($selection, options).await
            }
        )*
    };
}

/// Whose data a self-scopable `user` helper fetches: a user id, or the key owner.
///
/// Converts from ids (`"3637232"`, `3637232`) and from `Option`s of them; `None` (or
/// [`UserTarget::me`]) targets the key owner.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserTarget(Option<String>);

impl UserTarget {
    /// The key owner (self-scoped call without an id).
    pub fn me() -> Self {
        Self(None)
    }

    /// A specific user id.
    pub fn id(id: impl Into<String>) -> Self {
        let id = id.into();
        Self((!id.trim().is_empty()).then_some(id))
    }

    /// The targeted id (`None` = key owner).
    pub fn as_id(&self) -> Option<&str> {
        self.0.as_deref()
    }

    fn options(self) -> UserOptions {
        match self.0 {
            Some(id) => UserOptions::default().with_id(id),
            None => UserOptions::default(),
        }
    }
}

impl From<&str> for UserTarget {
    fn from(id: &str) -> Self {
        Self::id(id)
    }
}

impl From<String> for UserTarget {
    fn from(id: String) -> Self {
        Self::id(id)
    }
}

impl From<&String> for UserTarget {
    fn from(id: &String) -> Self {
        Self::id(id.as_str())
    }
}

macro_rules! user_target_from_int {
    ($($ty:ty),*) => {$(
        impl From<$ty> for UserTarget {
            fn from(id: $ty) -> Self {
                Self::id(id.to_string())
            }
        }
    )*};
}
user_target_from_int!(i32, i64, u32, u64);

impl<T: Into<UserTarget>> From<Option<T>> for UserTarget {
    fn from(id: Option<T>) -> Self {
        id.map_or_else(Self::me, Into::into)
    }
}

#[derive(Debug, Clone, Default)]
/// Options for `user` wrapper requests.
pub struct UserOptions {
    /// Shared base options.
    pub base: BaseOptions,
    /// Optional crime identifier for `crimes` endpoint variants.
    pub crime_id: Option<String>,
    /// Optional trade identifier for `trade` endpoint variants.
    pub trade_id: Option<String>,
}

impl UserOptions {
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

    /// Sets `crimeId` for selections that require it.
    pub fn with_crime_id(mut self, value: impl Into<String>) -> Self {
        self.crime_id = Some(value.into());
        self
    }

    /// Sets `tradeId` for selections that require it.
    pub fn with_trade_id(mut self, value: impl Into<String>) -> Self {
        self.trade_id = Some(value.into());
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
        if let Some(value) = self.trade_id {
            if options.id.is_none() {
                options = options.with_id(value.clone());
            }
            options = options.with_path_arg("tradeId", value);
        }
        options
    }
}

#[derive(Debug, Clone, Copy)]
/// User resource API entrypoint.
pub struct UserApi<'a, T: HttpTransport> {
    pub(crate) client: &'a TornClient<T>,
}

impl<T: HttpTransport> UserApi<'_, T> {
    /// Supported `user` selections validated by wrapper helpers.
    pub const SUPPORTED_SELECTIONS: &'static [&'static str] = &[
        "halloween",
        "travelinventory",
        "auctionhouse",
        "revivesFull",
        "search",
        "virus",
        "organizedcrimes",
        "snapshot",
        "ammo",
        "attacks",
        "attacksfull",
        "bars",
        "basic",
        "battlestats",
        "bazaar",
        "bounties",
        "calendar",
        "casino",
        "competition",
        "cooldowns",
        "crimes",
        "criminalrecord",
        "discord",
        "display",
        "education",
        "enlistedcars",
        "equipment",
        "events",
        "faction",
        "forumfeed",
        "forumfriends",
        "forumposts",
        "forumsubscribedthreads",
        "forumthreads",
        "gym",
        "hof",
        "honors",
        "icons",
        "inventory",
        "itemmods",
        "itemmod",
        "itemmarket",
        "job",
        "jobpoints",
        "jobranks",
        "referrals",
        "playerlists",
        "bloodtype",
        "list",
        "log",
        "lookup",
        "medals",
        "merits",
        "messages",
        "missions",
        "money",
        "newevents",
        "networth",
        "newmessages",
        "notifications",
        "organizedcrime",
        "perks",
        "personalstats",
        "profile",
        "properties",
        "property",
        "races",
        "racingrecords",
        "refills",
        "reports",
        "revives",
        "revivesfull",
        "skills",
        "stocks",
        "timestamp",
        "trade",
        "trades",
        "travel",
        "weaponexp",
        "workstats",
    ];

    /// Typed helper for `user.search` using the live OpenAPI schema.
    pub async fn search(&self, options: UserOptions) -> Result<UserSearchResponse, SdkError> {
        validate_options_for_selection("search", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["search".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.virus` using the live OpenAPI schema.
    pub async fn virus(&self, options: UserOptions) -> Result<UserVirusResponse, SdkError> {
        validate_options_for_selection("virus", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["virus".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.organizedcrimes` using the live OpenAPI schema.
    pub async fn organizedcrimes(
        &self,
        options: UserOptions,
    ) -> Result<UserOrganizedCrimesResponse, SdkError> {
        validate_options_for_selection("organizedcrimes", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["organizedcrimes".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.snapshot`, returning the public CSV export.
    pub async fn snapshot(&self, options: UserOptions) -> Result<String, SdkError> {
        validate_options_for_selection("snapshot", &options)?;
        execute_text(
            self.client,
            "user",
            vec!["snapshot".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.itemmod`, the old name of `itemmods`: same as
    /// [`itemmods`](Self::itemmods). Torn renamed it in API 6.21.0 and the old name still routes
    /// to `/user/itemmods`.
    pub async fn itemmod(&self, options: UserOptions) -> Result<UserItemModsResponse, SdkError> {
        self.itemmods(options).await
    }

    /// Typed helper for `user.auctionhouse`. Requires a Limited access key.
    ///
    /// Your own auction house listings, paginated (`cat` = `all`/`ongoing`/`complete`, `limit`
    /// 1-100, default 20; `sort`, `from`, `to`).
    pub async fn auctionhouse(
        &self,
        options: UserOptions,
    ) -> Result<UserAuctionHouseResponse, SdkError> {
        validate_options_for_selection("auctionhouse", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["auctionhouse".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.halloween`. Requires a Minimal access key.
    pub async fn halloween(&self, options: UserOptions) -> Result<UserHalloweenResponse, SdkError> {
        validate_options_for_selection("halloween", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["halloween".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.travelinventory`. Requires a Limited access key.
    ///
    /// Returns travel capacity and the items carried abroad, or the items that would be
    /// taken if departing now. Slots without an item decode with `item: None`.
    pub async fn travelinventory(
        &self,
        options: UserOptions,
    ) -> Result<UserTravelInventoryResponse, SdkError> {
        validate_options_for_selection("travelinventory", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["travelinventory".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Returns the underlying low-level client.
    pub fn raw_client(&self) -> &TornClient<T> {
        self.client
    }

    /// Typed helper for `user.profile` for a user id, or the key owner with
    /// [`UserTarget::me()`] / `None::<i64>`.
    pub async fn profile(
        &self,
        user: impl Into<UserTarget>,
    ) -> Result<UserProfileResponse, SdkError> {
        let options = user.into().options();
        execute_typed(
            self.client,
            "user",
            vec!["profile".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.basic` for a user id, or the key owner with
    /// [`UserTarget::me()`] / `None::<i64>`.
    pub async fn basic(&self, user: impl Into<UserTarget>) -> Result<UserBasicResponse, SdkError> {
        let options = user.into().options();
        execute_typed(
            self.client,
            "user",
            vec!["basic".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.discord` for a user id, or the key owner with
    /// [`UserTarget::me()`] / `None::<i64>`.
    pub async fn discord(
        &self,
        user: impl Into<UserTarget>,
    ) -> Result<UserDiscordResponse, SdkError> {
        let options = user.into().options();
        execute_typed(
            self.client,
            "user",
            vec!["discord".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.casino`.
    pub async fn casino(&self) -> Result<UserCasinoResponse, SdkError> {
        execute_typed(
            self.client,
            "user",
            vec!["casino".to_string()],
            UserOptions::default().into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.faction` for a user id, or the key owner with
    /// [`UserTarget::me()`] / `None::<i64>`.
    pub async fn faction(
        &self,
        user: impl Into<UserTarget>,
    ) -> Result<UserFactionResponse, SdkError> {
        let options = user.into().options();
        execute_typed(
            self.client,
            "user",
            vec!["faction".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.money`.
    pub async fn money(&self, options: UserOptions) -> Result<UserMoneyResponse, SdkError> {
        validate_options_for_selection("money", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["money".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.bars`.
    pub async fn bars(&self, options: UserOptions) -> Result<UserBarsResponse, SdkError> {
        validate_options_for_selection("bars", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["bars".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.cooldowns`.
    pub async fn cooldowns(&self, options: UserOptions) -> Result<UserCooldownsResponse, SdkError> {
        validate_options_for_selection("cooldowns", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["cooldowns".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.ammo`.
    pub async fn ammo(&self, options: UserOptions) -> Result<UserAmmoResponse, SdkError> {
        validate_options_for_selection("ammo", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["ammo".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.battlestats`.
    pub async fn battlestats(
        &self,
        options: UserOptions,
    ) -> Result<UserBattleStatsResponse, SdkError> {
        validate_options_for_selection("battlestats", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["battlestats".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.equipment`.
    pub async fn equipment(&self, options: UserOptions) -> Result<UserEquipmentResponse, SdkError> {
        validate_options_for_selection("equipment", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["equipment".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.missions`.
    pub async fn missions(&self, options: UserOptions) -> Result<UserMissionsResponse, SdkError> {
        validate_options_for_selection("missions", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["missions".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.timestamp`.
    pub async fn timestamp(&self, options: UserOptions) -> Result<TimestampResponse, SdkError> {
        validate_options_for_selection("timestamp", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["timestamp".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.notifications`.
    pub async fn notifications(
        &self,
        options: UserOptions,
    ) -> Result<UserNotificationsResponse, SdkError> {
        validate_options_for_selection("notifications", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["notifications".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.icons`.
    pub async fn icons(&self, options: UserOptions) -> Result<UserIconsResponse, SdkError> {
        validate_options_for_selection("icons", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["icons".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.enlistedcars`.
    pub async fn enlistedcars(
        &self,
        options: UserOptions,
    ) -> Result<UserEnlistedCarsResponse, SdkError> {
        validate_options_for_selection("enlistedcars", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["enlistedcars".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.job`.
    pub async fn job(&self, options: UserOptions) -> Result<UserJobResponse, SdkError> {
        validate_options_for_selection("job", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["job".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.jobpoints`.
    pub async fn jobpoints(&self, options: UserOptions) -> Result<UserJobPointsResponse, SdkError> {
        validate_options_for_selection("jobpoints", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["jobpoints".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.jobranks`.
    pub async fn jobranks(&self, options: UserOptions) -> Result<UserJobRanksResponse, SdkError> {
        validate_options_for_selection("jobranks", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["jobranks".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.bloodtype` (Minimal key). `bloodtype` is null until the user has withdrawn blood.
    pub async fn bloodtype(&self, options: UserOptions) -> Result<UserBloodTypeResponse, SdkError> {
        validate_options_for_selection("bloodtype", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["bloodtype".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.playerlists` (Limited key). Set `cat` to `friends`, `enemies`, `targets`, `ignored` or `ignoredby`.
    pub async fn playerlists(
        &self,
        options: UserOptions,
    ) -> Result<UserPlayerListsResponse, SdkError> {
        validate_options_for_selection("playerlists", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["playerlists".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.referrals` (Minimal key), sorted by level, highest first.
    pub async fn referrals(&self, options: UserOptions) -> Result<UserReferralsResponse, SdkError> {
        validate_options_for_selection("referrals", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["referrals".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.refills`.
    pub async fn refills(&self, options: UserOptions) -> Result<UserRefillsResponse, SdkError> {
        validate_options_for_selection("refills", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["refills".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.skills`.
    pub async fn skills(&self, options: UserOptions) -> Result<UserSkillsResponse, SdkError> {
        validate_options_for_selection("skills", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["skills".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.stocks`.
    pub async fn stocks(&self, options: UserOptions) -> Result<UserStocksResponse, SdkError> {
        validate_options_for_selection("stocks", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["stocks".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.calendar`.
    pub async fn calendar(&self, options: UserOptions) -> Result<UserCalendarResponse, SdkError> {
        validate_options_for_selection("calendar", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["calendar".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.lookup`.
    pub async fn lookup(&self, options: UserOptions) -> Result<UserLookupResponse, SdkError> {
        validate_options_for_selection("lookup", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["lookup".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.events`.
    pub async fn events(&self, options: UserOptions) -> Result<UserEventsResponse, SdkError> {
        validate_options_for_selection("events", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["events".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.newevents`.
    pub async fn newevents(&self, options: UserOptions) -> Result<UserNewEventsResponse, SdkError> {
        validate_options_for_selection("newevents", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["newevents".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.messages`.
    pub async fn messages(&self, options: UserOptions) -> Result<UserMessagesResponse, SdkError> {
        validate_options_for_selection("messages", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["messages".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.newmessages`.
    pub async fn newmessages(
        &self,
        options: UserOptions,
    ) -> Result<UserNewMessagesResponse, SdkError> {
        validate_options_for_selection("newmessages", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["newmessages".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.races`.
    pub async fn races(&self, options: UserOptions) -> Result<UserRacesResponse, SdkError> {
        validate_options_for_selection("races", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["races".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.attacks`.
    pub async fn attacks(&self, options: UserOptions) -> Result<AttacksResponse, SdkError> {
        validate_options_for_selection("attacks", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["attacks".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.attacksfull`.
    pub async fn attacksfull(&self, options: UserOptions) -> Result<AttacksFullResponse, SdkError> {
        validate_options_for_selection("attacksfull", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["attacksfull".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.revives`.
    pub async fn revives(&self, options: UserOptions) -> Result<RevivesResponse, SdkError> {
        validate_options_for_selection("revives", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["revives".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.revivesfull`.
    pub async fn revivesfull(&self, options: UserOptions) -> Result<RevivesFullResponse, SdkError> {
        validate_options_for_selection("revivesfull", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["revivesfull".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.hof` for a user id, or the key owner with
    /// [`UserTarget::me()`] / `None::<i64>`.
    pub async fn hof(&self, user: impl Into<UserTarget>) -> Result<UserHofResponse, SdkError> {
        let options = user.into().options();
        execute_typed(
            self.client,
            "user",
            vec!["hof".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.bounties`.
    pub async fn bounties(
        &self,
        user_id: impl Into<String>,
    ) -> Result<UserBountiesResponse, SdkError> {
        let options = UserOptions::default().with_id(user_id.into());
        execute_typed(
            self.client,
            "user",
            vec!["bounties".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.properties`.
    pub async fn properties(
        &self,
        user_id: impl Into<String>,
    ) -> Result<UserPropertiesResponse, SdkError> {
        let options = UserOptions::default().with_id(user_id.into());
        execute_typed(
            self.client,
            "user",
            vec!["properties".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.property`.
    pub async fn property(
        &self,
        user_id: impl Into<String>,
    ) -> Result<UserPropertyResponse, SdkError> {
        let options = UserOptions::default().with_id(user_id.into());
        execute_typed(
            self.client,
            "user",
            vec!["property".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.forumthreads`.
    pub async fn forumthreads(
        &self,
        user_id: impl Into<String>,
    ) -> Result<UserForumThreadsResponse, SdkError> {
        let options = UserOptions::default().with_id(user_id.into());
        execute_typed(
            self.client,
            "user",
            vec!["forumthreads".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.forumposts`.
    pub async fn forumposts(
        &self,
        user_id: impl Into<String>,
    ) -> Result<UserForumPostsResponse, SdkError> {
        let options = UserOptions::default().with_id(user_id.into());
        execute_typed(
            self.client,
            "user",
            vec!["forumposts".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.forumsubscribedthreads`.
    pub async fn forumsubscribedthreads(
        &self,
        options: UserOptions,
    ) -> Result<UserForumSubscribedThreadsResponse, SdkError> {
        validate_options_for_selection("forumsubscribedthreads", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["forumsubscribedthreads".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.forumfriends`.
    pub async fn forumfriends(
        &self,
        options: UserOptions,
    ) -> Result<UserForumFriendsResponse, SdkError> {
        validate_options_for_selection("forumfriends", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["forumfriends".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.forumfeed`.
    pub async fn forumfeed(&self, options: UserOptions) -> Result<UserForumFeedResponse, SdkError> {
        validate_options_for_selection("forumfeed", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["forumfeed".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.workstats`.
    pub async fn workstats(&self, options: UserOptions) -> Result<UserWorkStatsResponse, SdkError> {
        validate_options_for_selection("workstats", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["workstats".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.merits`.
    pub async fn merits(&self, options: UserOptions) -> Result<UserMeritsResponse, SdkError> {
        validate_options_for_selection("merits", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["merits".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.itemmarket`.
    pub async fn itemmarket(
        &self,
        options: UserOptions,
    ) -> Result<UserItemMarketResponse, SdkError> {
        validate_options_for_selection("itemmarket", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["itemmarket".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.itemmods`.
    pub async fn itemmods(&self, options: UserOptions) -> Result<UserItemModsResponse, SdkError> {
        validate_options_for_selection("itemmods", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["itemmods".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.organizedcrime`.
    pub async fn organizedcrime(
        &self,
        options: UserOptions,
    ) -> Result<UserOrganizedCrimeResponse, SdkError> {
        validate_options_for_selection("organizedcrime", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["organizedcrime".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.education`.
    pub async fn education(&self, options: UserOptions) -> Result<UserEducationResponse, SdkError> {
        validate_options_for_selection("education", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["education".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.competition`.
    pub async fn competition(
        &self,
        options: UserOptions,
    ) -> Result<UserCompetitionResponse, SdkError> {
        validate_options_for_selection("competition", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["competition".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.weaponexp`.
    pub async fn weaponexp(&self, options: UserOptions) -> Result<UserWeaponExpResponse, SdkError> {
        validate_options_for_selection("weaponexp", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["weaponexp".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.racingrecords`.
    pub async fn racingrecords(
        &self,
        options: UserOptions,
    ) -> Result<UserRacingRecordsResponse, SdkError> {
        validate_options_for_selection("racingrecords", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["racingrecords".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.honors`.
    pub async fn honors(&self, options: UserOptions) -> Result<UserHonorsResponse, SdkError> {
        validate_options_for_selection("honors", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["honors".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.medals`.
    pub async fn medals(&self, options: UserOptions) -> Result<UserMedalsResponse, SdkError> {
        validate_options_for_selection("medals", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["medals".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Category helper for `user.honors` (`cat`, Torn API 6.21.0). Requires a Minimal access key.
    ///
    /// Returns every honor of `category` (`latest` = the recently achieved ones), achieved or
    /// not, with `name`, `description`, `is_unlocked`, `is_tracked` and `progress`;
    /// `timestamp` is `None` while locked. `UserHonorsCategory::All` is rejected: it returns
    /// the basic shape, use [`UserApi::honors`].
    pub async fn honors_detailed(
        &self,
        category: UserHonorsCategory,
        mut options: UserOptions,
    ) -> Result<UserHonorsDetailedResponse, SdkError> {
        options.base.cat = Some(award_category("honors", &category)?);
        validate_options_for_selection("honors_detailed", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["honors".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Category helper for `user.medals` (`cat`, Torn API 6.21.0). Requires a Minimal access key.
    ///
    /// Returns every medal of `category` (`latest` = the recently awarded ones), awarded or
    /// not, with `name`, `description`, `is_unlocked` and `progress`; `timestamp` is `None`
    /// while locked. `UserMedalsCategory::All` is rejected: it returns the basic shape, use
    /// [`UserApi::medals`].
    pub async fn medals_detailed(
        &self,
        category: UserMedalsCategory,
        mut options: UserOptions,
    ) -> Result<UserMedalsDetailedResponse, SdkError> {
        options.base.cat = Some(award_category("medals", &category)?);
        validate_options_for_selection("medals_detailed", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["medals".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.inventory`.
    pub async fn inventory(&self, options: UserOptions) -> Result<UserInventoryResponse, SdkError> {
        validate_options_for_selection("inventory", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["inventory".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.trades`.
    pub async fn trades(&self, options: UserOptions) -> Result<UserTradesResponse, SdkError> {
        validate_options_for_selection("trades", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["trades".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.trade`.
    pub async fn trade(&self, options: UserOptions) -> Result<UserTradeResponse, SdkError> {
        validate_options_for_selection("trade", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["trade".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.travel`.
    pub async fn travel(&self, options: UserOptions) -> Result<UserTravelResponse, SdkError> {
        validate_options_for_selection("travel", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["travel".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.display`. Requires a Public access key.
    ///
    /// Display case items of the key owner, or of another player with `with_id`. Paginated by
    /// `offset` (`cat` = item category such as `Melee`, `limit` 1-100, default 20; `sort`).
    pub async fn display(&self, options: UserOptions) -> Result<UserDisplayResponse, SdkError> {
        validate_options_for_selection("display", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["display".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.gym` using the live OpenAPI schema.
    pub async fn gym(&self, options: UserOptions) -> Result<UserGymResponse, SdkError> {
        validate_options_for_selection("gym", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["gym".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.perks` using the live OpenAPI schema.
    pub async fn perks(&self, options: UserOptions) -> Result<UserPerksResponse, SdkError> {
        validate_options_for_selection("perks", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["perks".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.criminalrecord`. Requires a Public access key.
    ///
    /// Criminal record of the key owner, or of another player with `with_id`; the record is a
    /// `UserCriminalRecordV2` or a legacy `UserCriminalRecordV1`, told apart by `version`.
    pub async fn criminalrecord(
        &self,
        options: UserOptions,
    ) -> Result<UserCriminalRecordResponse, SdkError> {
        validate_options_for_selection("criminalrecord", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["criminalrecord".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.bazaar`. Requires a Limited access key.
    ///
    /// Your own bazaar, paginated by `offset` (`cat` = item category, `limit` 1-100, default
    /// 20; `sort`). Each item lists its `uids` with their prices; `item_details` is `None` for
    /// items without armoury details.
    pub async fn bazaar(&self, options: UserOptions) -> Result<UserBazaarResponse, SdkError> {
        validate_options_for_selection("bazaar", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["bazaar".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.reports`.
    pub async fn reports(&self, options: UserOptions) -> Result<ReportsResponse, SdkError> {
        validate_options_for_selection("reports", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["reports".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.crimes`.
    pub async fn crimes(&self, options: UserOptions) -> Result<UserCrimesResponse, SdkError> {
        validate_options_for_selection("crimes", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["crimes".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.list`.
    ///
    /// Torn replaced this selection with `user.playerlists` and removes it on June 1, 2027.
    pub async fn list(&self, options: UserOptions) -> Result<UserListResponse, SdkError> {
        validate_options_for_selection("list", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["list".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.log`.
    pub async fn log(&self, options: UserOptions) -> Result<UserLogsResponse, SdkError> {
        validate_options_for_selection("log", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["log".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.networth` using the live OpenAPI schema.
    pub async fn networth(&self, options: UserOptions) -> Result<UserNetworthResponse, SdkError> {
        validate_options_for_selection("networth", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["networth".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Typed helper for `user.personalstats`.
    pub async fn personalstats(
        &self,
        options: UserOptions,
    ) -> Result<UserPersonalStatsResponse, SdkError> {
        validate_options_for_selection("personalstats", &options)?;
        execute_typed(
            self.client,
            "user",
            vec!["personalstats".to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes a single validated selection and returns a raw JSON bundle.
    pub async fn raw_selection(
        &self,
        selection: &str,
        options: UserOptions,
    ) -> Result<RawSelectionBundle, SdkError> {
        validate_selection("user", selection)?;
        validate_json_selection(selection)?;
        validate_options_for_selection(selection, &options)?;
        execute_raw(
            self.client,
            "user",
            vec![selection.to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes multiple validated selections and returns a raw JSON bundle.
    pub async fn raw_selections<S, I>(
        &self,
        selections: I,
        options: UserOptions,
    ) -> Result<RawSelectionBundle, SdkError>
    where
        S: Into<String>,
        I: IntoIterator<Item = S>,
    {
        let selection_values = selections.into_iter().map(Into::into).collect::<Vec<_>>();
        validate_selections("user", &selection_values)?;
        for selection in &selection_values {
            validate_json_selection(selection)?;
            validate_options_for_selection(selection, &options)?;
        }
        execute_raw(
            self.client,
            "user",
            selection_values,
            options.into_data_request_options(),
        )
        .await
    }

    /// Executes one validated selection and deserializes into a caller type.
    pub async fn typed_selection<R>(
        &self,
        selection: &str,
        options: UserOptions,
    ) -> Result<R, SdkError>
    where
        R: serde::de::DeserializeOwned,
    {
        validate_selection("user", selection)?;
        validate_json_selection(selection)?;
        validate_options_for_selection(selection, &options)?;
        execute_typed(
            self.client,
            "user",
            vec![selection.to_string()],
            options.into_data_request_options(),
        )
        .await
    }

    raw_selection_methods!(UserOptions;
        halloween_raw => "halloween",
        travelinventory_raw => "travelinventory",
        auctionhouse_raw => "auctionhouse",
        search_raw => "search",
        virus_raw => "virus",
        organizedcrimes_raw => "organizedcrimes",

        networth_raw => "networth",
        newevents_raw => "newevents",
        missions_raw => "missions",
        money_raw => "money",
        organizedcrime_raw => "organizedcrime",
        perks_raw => "perks",
        newmessages_raw => "newmessages",
        notifications_raw => "notifications",
        list_raw => "list",
        log_raw => "log",
        jobpoints_raw => "jobpoints",
        jobranks_raw => "jobranks",
        referrals_raw => "referrals",
        playerlists_raw => "playerlists",
        bloodtype_raw => "bloodtype",
        merits_raw => "merits",
        messages_raw => "messages",
        lookup_raw => "lookup",
        medals_raw => "medals",
        personalstats_raw => "personalstats",
        stocks_raw => "stocks",
        timestamp_raw => "timestamp",
        trade_raw => "trade",
        trades_raw => "trades",
        revivesfull_raw => "revivesfull",
        skills_raw => "skills",
        workstats_raw => "workstats",
        travel_raw => "travel",
        weaponexp_raw => "weaponexp",
        property_raw => "property",
        races_raw => "races",
        profile_raw => "profile",
        properties_raw => "properties",
        reports_raw => "reports",
        revives_raw => "revives",
        racingrecords_raw => "racingrecords",
        refills_raw => "refills",
        cooldowns_raw => "cooldowns",
        crimes_raw => "crimes",
        calendar_raw => "calendar",
        casino_raw => "casino",
        competition_raw => "competition",
        display_raw => "display",
        education_raw => "education",
        criminalrecord_raw => "criminalrecord",
        discord_raw => "discord",
        attacksfull_raw => "attacksfull",
        bars_raw => "bars",
        ammo_raw => "ammo",
        attacks_raw => "attacks",
        bazaar_raw => "bazaar",
        bounties_raw => "bounties",
        basic_raw => "basic",
        battlestats_raw => "battlestats",
        enlistedcars_raw => "enlistedcars",
        hof_raw => "hof",
        honors_raw => "honors",
        forumthreads_raw => "forumthreads",
        gym_raw => "gym",
        itemmarket_raw => "itemmarket",
        itemmods_raw => "itemmods",
        job_raw => "job",
        icons_raw => "icons",
        inventory_raw => "inventory",
        faction_raw => "faction",
        equipment_raw => "equipment",
        events_raw => "events",
        forumposts_raw => "forumposts",
        forumsubscribedthreads_raw => "forumsubscribedthreads",
        forumfeed_raw => "forumfeed",
        forumfriends_raw => "forumfriends",
    );
}

fn validate_options_for_selection(selection: &str, options: &UserOptions) -> Result<(), SdkError> {
    validate_range("user", options.base.from, options.base.to)?;

    if requires_user_id(selection) {
        validate_required_path_arg("user", selection, "id", options.base.id.is_some())?;
    }

    if selection == "crimes" {
        validate_required_path_arg(
            "user",
            selection,
            "crimeId",
            options.crime_id.is_some() || options.base.id.is_some(),
        )?;
    }

    if selection == "list" {
        validate_required_query_arg("user", selection, "cat", options.base.cat.is_some())?;
    }

    if selection == "inventory" {
        validate_required_query_arg("user", selection, "cat", options.base.cat.is_some())?;
    }

    if matches!(selection, "honors" | "medals")
        && options
            .base
            .cat
            .as_deref()
            .is_some_and(|cat| !cat.eq_ignore_ascii_case("all"))
    {
        return Err(SdkError::Validation(format!(
            "resource 'user' selection '{selection}' with a 'cat' other than 'all' returns the detailed shape; use UserApi::{selection}_detailed"
        )));
    }

    if selection == "personalstats" {
        let has_cat = options.base.cat.is_some();
        let has_stat = options.base.stat.is_some();

        if has_cat == has_stat {
            return Err(SdkError::Validation(
                "resource 'user' selection 'personalstats' requires exactly one of 'cat' or 'stat'"
                    .to_string(),
            ));
        }
    }

    if selection == "trade" {
        validate_required_path_arg(
            "user",
            selection,
            "tradeId",
            options.trade_id.is_some() || options.base.id.is_some(),
        )?;
    }

    Ok(())
}

/// Wire value of an honors/medals category for the `*_detailed` helpers (rejects `all`).
fn award_category<E: OpenEnum>(selection: &str, category: &E) -> Result<String, SdkError> {
    let value = match category.wire_value() {
        serde_json::Value::String(value) => value,
        other => other.to_string(),
    };
    if value.eq_ignore_ascii_case("all") {
        return Err(SdkError::Validation(format!(
            "resource 'user' selection '{selection}' category 'all' returns the basic shape; use UserApi::{selection}"
        )));
    }
    Ok(value)
}

fn requires_user_id(selection: &str) -> bool {
    matches!(
        selection,
        "basic"
            | "bounties"
            | "discord"
            | "faction"
            | "forumposts"
            | "forumthreads"
            | "hof"
            | "profile"
            | "properties"
            | "property"
    )
}

fn validate_json_selection(selection: &str) -> Result<(), SdkError> {
    if selection == "snapshot" {
        return Err(SdkError::Validation(
            "resource 'user' selection 'snapshot' returns CSV; use UserApi::snapshot".to_string(),
        ));
    }
    Ok(())
}
