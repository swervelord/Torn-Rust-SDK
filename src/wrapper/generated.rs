//! Generated exact-path Torn API operations. Regenerate with cargo run --manifest-path tools/codegen/Cargo.toml -- generate.
#![allow(missing_docs)]
use super::openapi_runtime::{decode_as, execute_json, execute_text, first_request, request_plan};
use crate::ClientError;
use crate::models::generated::openapi::*;
use crate::pagination::{PageOptions, TypedPaginator};
use crate::wrapper::SdkError;
use crate::{ExecutionOptions, HttpTransport, TornClient};
use futures_core::Stream;
use serde::{Deserialize, Serialize};
pub struct OpenApi<'a, T: HttpTransport> {
    pub(crate) client: &'a TornClient<T>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetCompanyGenericParams {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "selections"
    )]
    pub selections: Option<Vec<CompanySelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "id")]
    pub id: Option<GetCompanyGenericIdParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "legacy")]
    pub legacy: Option<Vec<CompanySelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<GetCompanyGenericCatParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetCompanyGenericStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetCompanyGenericTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyCompanyApplicationsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCompanyApplicationsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyCompanyEmployeesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyCompanyEmployeesStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCompanyEmployeesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyCompanyIncomeChartParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<CompanyIncomeChartCategoryEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyCompanyIncomeChartSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCompanyIncomeChartTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetCompanyLookupParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetCompanyLookupTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyCompanyNewsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyCompanyNewsStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyCompanyNewsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(rename = "cat")]
    pub cat: CompanyNewsCategory,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCompanyNewsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyCompanyNewsParams {
    pub fn new(cat: CompanyNewsCategory) -> Self {
        Self {
            striptags: None,
            limit: None,
            sort: None,
            to: None,
            r#from: None,
            cat,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyCompanyProfileParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyCompanyProfileStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCompanyProfileTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetCompaniesSearchParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "name")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<GetCompaniesSearchFiltersParameterItem>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetCompaniesSearchTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetCompaniesSnapshotParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetCompaniesSnapshotTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyCompanyStockParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCompanyStockTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetCompanyTimestampParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetCompanyTimestampTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetCompanyEmployeesParams {
    #[serde(rename = "id")]
    pub id: CompanyId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetCompanyEmployeesStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetCompanyEmployeesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetCompanyEmployeesParams {
    pub fn new(id: CompanyId) -> Self {
        Self {
            id,
            striptags: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetCompanyProfileParams {
    #[serde(rename = "id")]
    pub id: CompanyId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetCompanyProfileStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetCompanyProfileTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetCompanyProfileParams {
    pub fn new(id: CompanyId) -> Self {
        Self {
            id,
            striptags: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetCompaniesListParams {
    #[serde(rename = "typeId")]
    pub type_id: CompanyTypeId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetCompaniesListStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetCompaniesListTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetCompaniesListParams {
    pub fn new(type_id: CompanyTypeId) -> Self {
        Self {
            type_id,
            limit: None,
            offset: None,
            striptags: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetFactionGenericParams {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "selections"
    )]
    pub selections: Option<Vec<FactionSelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "id")]
    pub id: Option<GetFactionGenericIdParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "legacy")]
    pub legacy: Option<Vec<FactionSelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<GetFactionGenericCatParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "stat")]
    pub stat: Option<FactionStatEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sortby")]
    pub sortby: Option<GetFactionGenericSortbyParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<GetFactionGenericFiltersParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetFactionGenericStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetFactionGenericSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionGenericTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionApplicationsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionApplicationsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionAttacksParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<ApiFiltersAttacksRevivesEnum>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sortby")]
    pub sortby: Option<GetMyFactionAttacksSortbyParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionAttacksSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionAttacksTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionAttacksSimplifiedParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<ApiFiltersAttacksRevivesEnum>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sortby")]
    pub sortby: Option<GetMyFactionAttacksSimplifiedSortbyParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionAttacksSimplifiedSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionAttacksSimplifiedTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionBalanceParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<GetMyFactionBalanceCatParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionBalanceTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionBasicInformationParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionBasicInformationTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionChainParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionChainTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionLatestChainReportParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionLatestChainReportTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionCompletedChainsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionCompletedChainsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionCompletedChainsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyFactionContributorsParams {
    #[serde(rename = "stat")]
    pub stat: FactionStatEnum,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<GetMyFactionContributorsCatParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionContributorsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyFactionContributorsParams {
    pub fn new(stat: FactionStatEnum) -> Self {
        Self {
            stat,
            cat: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionCrimeExpParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionCrimeExpTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionOrganizedCrimesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<GetMyFactionOrganizedCrimesCatParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sortby")]
    pub sortby: Option<GetMyFactionOrganizedCrimesSortbyParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<GetMyFactionOrganizedCrimesFiltersParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionOrganizedCrimesSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionOrganizedCrimesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetWarfareDirtyBombsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetWarfareDirtyBombsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionHeadlinesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyFactionHeadlinesStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionHeadlinesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionHoFParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionHoFTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyFactionInventoryParams {
    #[serde(rename = "cat")]
    pub cat: FactionArmoryCategoryEnum,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionInventoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyFactionInventoryParams {
    pub fn new(cat: FactionArmoryCategoryEnum) -> Self {
        Self {
            cat,
            limit: None,
            offset: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetFactionLookupParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionLookupTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionMembersParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyFactionMembersStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionMembersTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyFactionNewsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyFactionNewsStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionNewsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(rename = "cat")]
    pub cat: FactionNewsCategory,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionNewsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "nanostamp")]
    pub nanostamp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyFactionNewsParams {
    pub fn new(cat: FactionNewsCategory) -> Self {
        Self {
            striptags: None,
            limit: None,
            sort: None,
            to: None,
            r#from: None,
            cat,
            timestamp: None,
            nanostamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionPositionsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionPositionsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetFactionRacketsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionRacketsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionRaidsHistoryParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionRaidsHistorySortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionRaidsHistoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionRankedWarsHistoryParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionRankedWarsHistorySortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionRankedWarsHistoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionReportsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<ReportTypeEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "target")]
    pub target: Option<UserId>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionReportsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionReportsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionRevivesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<ApiFiltersAttacksRevivesEnum>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sortby")]
    pub sortby: Option<GetMyFactionRevivesSortbyParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionRevivesSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyFactionRevivesStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionRevivesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionRevivesSimplifiedParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<ApiFiltersAttacksRevivesEnum>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sortby")]
    pub sortby: Option<GetMyFactionRevivesSimplifiedSortbyParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionRevivesSimplifiedSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyFactionRevivesSimplifiedStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionRevivesSimplifiedTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetFactionSearchParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "name")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<GetFactionSearchFiltersParameterItem>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionSearchTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetFactionsSnapshotParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionsSnapshotTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionStatsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionStatsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionTerritoryParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionTerritoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTerritoryOwnershipParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTerritoryOwnershipTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionTerritoryWarsHistoryParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyFactionTerritoryWarsHistorySortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionTerritoryWarsHistoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetFactionTimestampParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionTimestampTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionUpgradesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionUpgradesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetWarfareParams {
    #[serde(rename = "cat")]
    pub cat: FactionWarfareTypeEnum,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetWarfareSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetWarfareTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetWarfareParams {
    pub fn new(cat: FactionWarfareTypeEnum) -> Self {
        Self {
            cat,
            limit: None,
            sort: None,
            r#from: None,
            to: None,
            timestamp: None,
            comment: None,
        }
    }
}
crate::open_untagged_union! { GetWarfareItem {
Variant1(FactionRankedWarDetails),
Variant2(FactionTerritoryWarfare),
Variant3(FactionChainWarfare),
Variant4(FactionRaidWarfare),
Variant5(FactionWarfareDirtyBomb),
} }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetWarfareChainsParams {
    #[serde(rename = "cat")]
    pub cat: GetWarfareChainsCatParameter,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetWarfareChainsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetWarfareChainsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetWarfareChainsParams {
    pub fn new(cat: GetWarfareChainsCatParameter) -> Self {
        Self {
            cat,
            limit: None,
            sort: None,
            r#from: None,
            to: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetWarfareRaidsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetWarfareRaidsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetWarfareRaidsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetWarfareRankedWarsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetWarfareRankedWarsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetWarfareRankedWarsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetWarfareTerritoryWarsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetWarfareTerritoryWarsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetWarfareTerritoryWarsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionWarsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionWarsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetChainReportParams {
    #[serde(rename = "chainId")]
    pub chain_id: ChainId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetChainReportTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetChainReportParams {
    pub fn new(chain_id: ChainId) -> Self {
        Self {
            chain_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyFactionOrganizedCrimeParams {
    #[serde(rename = "crimeId")]
    pub crime_id: FactionCrimeId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionOrganizedCrimeTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyFactionOrganizedCrimeParams {
    pub fn new(crime_id: FactionCrimeId) -> Self {
        Self {
            crime_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyFactionOrganizedCrimeHistoryParams {
    #[serde(rename = "crimeId")]
    pub crime_id: FactionCrimeId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyFactionOrganizedCrimeHistoryStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionOrganizedCrimeHistoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyFactionOrganizedCrimeHistoryParams {
    pub fn new(crime_id: FactionCrimeId) -> Self {
        Self {
            crime_id,
            striptags: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFactionBasicInformationParams {
    #[serde(rename = "id")]
    pub id: FactionId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionBasicInformationTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetFactionBasicInformationParams {
    pub fn new(id: FactionId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFactionChainParams {
    #[serde(rename = "id")]
    pub id: FactionId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionChainTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetFactionChainParams {
    pub fn new(id: FactionId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFactionCompletedChainsParams {
    #[serde(rename = "id")]
    pub id: FactionId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetFactionCompletedChainsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionCompletedChainsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetFactionCompletedChainsParams {
    pub fn new(id: FactionId) -> Self {
        Self {
            id,
            limit: None,
            sort: None,
            to: None,
            r#from: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFactionHoFParams {
    #[serde(rename = "id")]
    pub id: FactionId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionHoFTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetFactionHoFParams {
    pub fn new(id: FactionId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFactionMembersParams {
    #[serde(rename = "id")]
    pub id: FactionId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetFactionMembersStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionMembersTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetFactionMembersParams {
    pub fn new(id: FactionId) -> Self {
        Self {
            id,
            striptags: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFactionRaidsHistoryParams {
    #[serde(rename = "id")]
    pub id: FactionId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetFactionRaidsHistorySortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionRaidsHistoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetFactionRaidsHistoryParams {
    pub fn new(id: FactionId) -> Self {
        Self {
            id,
            r#from: None,
            to: None,
            sort: None,
            limit: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFactionRankedWarsHistoryParams {
    #[serde(rename = "id")]
    pub id: FactionId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionRankedWarsHistoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetFactionRankedWarsHistoryParams {
    pub fn new(id: FactionId) -> Self {
        Self {
            id,
            offset: None,
            limit: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFactionTerritoryParams {
    #[serde(rename = "id")]
    pub id: FactionId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionTerritoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetFactionTerritoryParams {
    pub fn new(id: FactionId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFactionTerritoryWarsHistoryParams {
    #[serde(rename = "id")]
    pub id: FactionId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetFactionTerritoryWarsHistorySortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionTerritoryWarsHistoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetFactionTerritoryWarsHistoryParams {
    pub fn new(id: FactionId) -> Self {
        Self {
            id,
            r#from: None,
            to: None,
            sort: None,
            limit: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFactionWarsParams {
    #[serde(rename = "id")]
    pub id: FactionId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetFactionWarsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetFactionWarsParams {
    pub fn new(id: FactionId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRaidReportParams {
    #[serde(rename = "raidWarId")]
    pub raid_war_id: RaidWarId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRaidReportTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetRaidReportParams {
    pub fn new(raid_war_id: RaidWarId) -> Self {
        Self {
            raid_war_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRankedWarReportParams {
    #[serde(rename = "rankedWarId")]
    pub ranked_war_id: RankedWarId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRankedWarReportTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetRankedWarReportParams {
    pub fn new(ranked_war_id: RankedWarId) -> Self {
        Self {
            ranked_war_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTerritoryWarReportParams {
    #[serde(rename = "territoryWarId")]
    pub territory_war_id: TerritoryWarId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTerritoryWarReportTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTerritoryWarReportParams {
    pub fn new(territory_war_id: TerritoryWarId) -> Self {
        Self {
            territory_war_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetForumGenericParams {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "selections"
    )]
    pub selections: Option<Vec<ForumSelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "id")]
    pub id: Option<GetForumGenericIdParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetForumGenericStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetForumGenericSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetForumGenericTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetForumCategoriesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetForumCategoriesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetForumLookupParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetForumLookupTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchForumPostsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "name")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "target")]
    pub target: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<SearchForumPostsFiltersParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<ForumId>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<SearchForumPostsStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cursor")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<SearchForumPostsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetForumAllThreadsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetForumAllThreadsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetForumAllThreadsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetForumTimestampParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetForumTimestampTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetForumThreadsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetForumThreadsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(rename = "categoryIds")]
    pub category_ids: Vec<ForumId>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetForumThreadsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetForumThreadsParams {
    pub fn new(category_ids: Vec<ForumId>) -> Self {
        Self {
            limit: None,
            sort: None,
            r#from: None,
            to: None,
            category_ids,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetForumThreadPostsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetForumThreadPostsStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetForumThreadPostsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(rename = "threadId")]
    pub thread_id: ForumThreadId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetForumThreadPostsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetForumThreadPostsParams {
    pub fn new(thread_id: ForumThreadId) -> Self {
        Self {
            striptags: None,
            offset: None,
            sort: None,
            r#from: None,
            to: None,
            thread_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetForumThreadParams {
    #[serde(rename = "threadId")]
    pub thread_id: ForumThreadId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetForumThreadTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetForumThreadParams {
    pub fn new(thread_id: ForumThreadId) -> Self {
        Self {
            thread_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetKeyGenericParams {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "selections"
    )]
    pub selections: Option<Vec<KeySelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetKeyGenericTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetKeyInfoParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetKeyInfoTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetKeyLogParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetKeyLogTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMarketGenericParams {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "selections"
    )]
    pub selections: Option<Vec<MarketSelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "id")]
    pub id: Option<GetMarketGenericIdParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "legacy")]
    pub legacy: Option<Vec<MarketSelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<MarketSpecializedBazaarCategoryEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "bonus")]
    pub bonus: Option<WeaponBonusEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMarketGenericSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketGenericTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMarketAuctionHouseParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<MarketAuctionHouseCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMarketAuctionHouseSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketAuctionHouseTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMarketBazaarParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<MarketSpecializedBazaarCategoryEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketBazaarTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMarketLookupParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketLookupTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMarketPointsHistoryParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMarketPointsHistorySortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketPointsHistoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMarketPointsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketPointsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMarketTimestampParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketTimestampTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarketAuctionHouseItemParams {
    #[serde(rename = "id")]
    pub id: ItemId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<MarketAuctionHouseCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMarketAuctionHouseItemSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketAuctionHouseItemTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMarketAuctionHouseItemParams {
    pub fn new(id: ItemId) -> Self {
        Self {
            id,
            cat: None,
            limit: None,
            sort: None,
            r#from: None,
            to: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarketAuctionHouseListingParams {
    #[serde(rename = "id")]
    pub id: AuctionListingId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketAuctionHouseListingTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMarketAuctionHouseListingParams {
    pub fn new(id: AuctionListingId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarketBazaarItemParams {
    #[serde(rename = "id")]
    pub id: ItemId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketBazaarItemTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMarketBazaarItemParams {
    pub fn new(id: ItemId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarketItemHistoryParams {
    #[serde(rename = "id")]
    pub id: ItemId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMarketItemHistorySortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketItemHistoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMarketItemHistoryParams {
    pub fn new(id: ItemId) -> Self {
        Self {
            id,
            limit: None,
            sort: None,
            r#from: None,
            to: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarketItemMarketItemParams {
    #[serde(rename = "id")]
    pub id: ItemId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "bonus")]
    pub bonus: Option<WeaponBonusEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketItemMarketItemTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMarketItemMarketItemParams {
    pub fn new(id: ItemId) -> Self {
        Self {
            id,
            bonus: None,
            limit: None,
            offset: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarketPropertiesParams {
    #[serde(rename = "propertyTypeId")]
    pub property_type_id: PropertyTypeId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMarketPropertiesSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketPropertiesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMarketPropertiesParams {
    pub fn new(property_type_id: PropertyTypeId) -> Self {
        Self {
            property_type_id,
            offset: None,
            limit: None,
            sort: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMarketPropertiesRentalParams {
    #[serde(rename = "propertyTypeId")]
    pub property_type_id: PropertyTypeId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMarketPropertiesRentalSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMarketPropertiesRentalTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMarketPropertiesRentalParams {
    pub fn new(property_type_id: PropertyTypeId) -> Self {
        Self {
            property_type_id,
            offset: None,
            limit: None,
            sort: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPropertyGenericParams {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "selections"
    )]
    pub selections: Option<Vec<PropertySelectionName>>,
    #[serde(rename = "id")]
    pub id: PropertyId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetPropertyGenericTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetPropertyGenericParams {
    pub fn new(id: PropertyId) -> Self {
        Self {
            selections: None,
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetPropertyLookupParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetPropertyLookupTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetPropertyTimestampParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetPropertyTimestampTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPropertyParams {
    #[serde(rename = "id")]
    pub id: PropertyId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetPropertyTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetPropertyParams {
    pub fn new(id: PropertyId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetRacingGenericParams {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "selections"
    )]
    pub selections: Option<Vec<RacingSelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "id")]
    pub id: Option<GetRacingGenericIdParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetRacingGenericSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<GetRacingGenericCatParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRacingGenericTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetRacingCarsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRacingCarsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetRacingCarUpgradesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRacingCarUpgradesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetRacingLookupParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRacingLookupTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetRacingRacesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetRacingRacesSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<RacingRacesCategoryEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRacingRacesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetRacingTimestampParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRacingTimestampTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetRacingTracksParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRacingTracksTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRacingRaceDetailsParams {
    #[serde(rename = "raceId")]
    pub race_id: RaceId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRacingRaceDetailsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetRacingRaceDetailsParams {
    pub fn new(race_id: RaceId) -> Self {
        Self {
            race_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRacingTrackRecordsParams {
    #[serde(rename = "trackId")]
    pub track_id: RaceTrackId,
    #[serde(rename = "cat")]
    pub cat: RaceClassEnum,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetRacingTrackRecordsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetRacingTrackRecordsParams {
    pub fn new(track_id: RaceTrackId, cat: RaceClassEnum) -> Self {
        Self {
            track_id,
            cat,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornGenericParams {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "selections"
    )]
    pub selections: Option<Vec<TornSelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "id")]
    pub id: Option<GetTornGenericIdParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "legacy")]
    pub legacy: Option<Vec<TornSelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetTornGenericStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetTornGenericSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<GetTornGenericCatParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornGenericTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornAttackLogParams {
    #[serde(rename = "log")]
    pub log: AttackCode,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetTornAttackLogSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetTornAttackLogStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornAttackLogTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornAttackLogParams {
    pub fn new(log: AttackCode) -> Self {
        Self {
            log,
            offset: None,
            sort: None,
            striptags: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornBankParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornBankTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornBountiesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornBountiesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornCalendarParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornCalendarTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornCardsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornCardsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornCityShopsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornCityShopsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornCompaniesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornCompaniesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornCrimesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornCrimesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornEducationParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornEducationTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornEliminationParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornEliminationTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornFactionHoFParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(rename = "cat")]
    pub cat: TornFactionHofCategory,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornFactionHoFTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornFactionHoFParams {
    pub fn new(cat: TornFactionHofCategory) -> Self {
        Self {
            limit: None,
            offset: None,
            cat,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornFactionTreeParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornFactionTreeTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornGymsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornGymsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornHalloweenParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornHalloweenTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornHeadlinesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetTornHeadlinesStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornHeadlinesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornHoFParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(rename = "cat")]
    pub cat: TornHofCategory,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornHoFTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornHoFParams {
    pub fn new(cat: TornHofCategory) -> Self {
        Self {
            limit: None,
            offset: None,
            cat,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornHonorsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetTornHonorsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornHonorsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornItemAmmoParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornItemAmmoTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornItemBonusesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornItemBonusesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornItemModsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornItemModsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornItemsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<TornItemCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetTornItemsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornItemsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornLogCategoriesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornLogCategoriesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornLogTypesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornLogTypesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornLookupParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornLookupTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornMedalsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornMedalsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornMeritsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornMeritsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornMuseumParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornMuseumTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornOrganizedCrimesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornOrganizedCrimesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornPokerTablesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornPokerTablesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornPropertiesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornPropertiesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornRankedWarTemplatesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornRankedWarTemplatesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornRpsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornRpsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornSearchForCashParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornSearchForCashTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornShopliftingParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornShopliftingTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornCityStatsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornCityStatsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornStocksParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornStocksTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornTerritoryParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "ids")]
    pub ids: Option<Vec<FactionTerritoryEnum>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornTerritoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetTornTimestampParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornTimestampTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornSubcrimesParams {
    #[serde(rename = "crimeId")]
    pub crime_id: TornCrimeId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornSubcrimesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornSubcrimesParams {
    pub fn new(crime_id: TornCrimeId) -> Self {
        Self {
            crime_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornHonorsSpecificParams {
    #[serde(rename = "ids")]
    pub ids: Vec<HonorId>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornHonorsSpecificTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornHonorsSpecificParams {
    pub fn new(ids: Vec<HonorId>) -> Self {
        Self {
            ids,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornItemBonusesSpecificParams {
    #[serde(rename = "ids")]
    pub ids: Vec<ItemBonusId>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornItemBonusesSpecificTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornItemBonusesSpecificParams {
    pub fn new(ids: Vec<ItemBonusId>) -> Self {
        Self {
            ids,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornItemDetailsParams {
    #[serde(rename = "ids")]
    pub ids: Vec<ItemUid>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornItemDetailsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornItemDetailsParams {
    pub fn new(ids: Vec<ItemUid>) -> Self {
        Self {
            ids,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornItemsSpecificParams {
    #[serde(rename = "ids")]
    pub ids: Vec<ItemId>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetTornItemsSpecificSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornItemsSpecificTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornItemsSpecificParams {
    pub fn new(ids: Vec<ItemId>) -> Self {
        Self {
            ids,
            sort: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornItemStatsParams {
    #[serde(rename = "ids")]
    pub ids: Vec<ItemUid>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornItemStatsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornItemStatsParams {
    pub fn new(ids: Vec<ItemUid>) -> Self {
        Self {
            ids,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornMedalsSpecificParams {
    #[serde(rename = "ids")]
    pub ids: Vec<MedalId>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornMedalsSpecificTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornMedalsSpecificParams {
    pub fn new(ids: Vec<MedalId>) -> Self {
        Self {
            ids,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornEliminationTeamParams {
    #[serde(rename = "id")]
    pub id: EliminationTeamId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornEliminationTeamTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornEliminationTeamParams {
    pub fn new(id: EliminationTeamId) -> Self {
        Self {
            id,
            limit: None,
            offset: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornLogTypesSpecificParams {
    #[serde(rename = "logCategoryId")]
    pub log_category_id: LogCategoryId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornLogTypesSpecificTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornLogTypesSpecificParams {
    pub fn new(log_category_id: LogCategoryId) -> Self {
        Self {
            log_category_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornCityShopSpecificParams {
    #[serde(rename = "shopId")]
    pub shop_id: CityShopId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornCityShopSpecificTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornCityShopSpecificParams {
    pub fn new(shop_id: CityShopId) -> Self {
        Self {
            shop_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetSpecificTornStockParams {
    #[serde(rename = "stockId")]
    pub stock_id: StockId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<TornStockChartCategoryEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetSpecificTornStockTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetSpecificTornStockParams {
    pub fn new(stock_id: StockId) -> Self {
        Self {
            stock_id,
            cat: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTornCompaniesSpecificParams {
    #[serde(rename = "typeId")]
    pub type_id: CompanyTypeId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetTornCompaniesSpecificTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetTornCompaniesSpecificParams {
    pub fn new(type_id: CompanyTypeId) -> Self {
        Self {
            type_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetUserGenericParams {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "selections"
    )]
    pub selections: Option<Vec<UserSelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "id")]
    pub id: Option<GetUserGenericIdParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "legacy")]
    pub legacy: Option<Vec<UserSelectionName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetUserGenericSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<GetUserGenericCatParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "stat")]
    pub stat: Option<Vec<PersonalStatsStatName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<GetUserGenericFiltersParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetUserGenericStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserGenericTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyAmmoParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyAmmoTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyAttacksParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<ApiFiltersAttacksRevivesEnum>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sortby")]
    pub sortby: Option<GetMyAttacksSortbyParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyAttacksSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyAttacksTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyAttacksSimplifiedParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<ApiFiltersAttacksRevivesEnum>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sortby")]
    pub sortby: Option<GetMyAttacksSimplifiedSortbyParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyAttacksSimplifiedSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyAttacksSimplifiedTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyAuctionHouseListingsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<UserAuctionHouseCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyAuctionHouseListingsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyAuctionHouseListingsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyBarsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyBarsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyBasicInformationParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyBasicInformationStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyBasicInformationTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyBattlestatsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyBattlestatsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyBazaarParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<UserItemsCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyBazaarSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyBazaarTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyBloodTypeParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyBloodTypeTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyBountiesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyBountiesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyCalendarTimeParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCalendarTimeTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyCasinoStreakParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCasinoStreakTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyCompetitionInfoParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCompetitionInfoTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyCooldownsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCooldownsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyCriminalRecordParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCriminalRecordTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyDiscordParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyDiscordTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyDisplayCaseParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<UserItemsCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyDisplayCaseSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyDisplayCaseTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyEducationParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyEducationTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyEnlistedCarsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyEnlistedCarsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyEquipmentParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyEquipmentTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyEventsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyEventsStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyEventsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyFactionParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyFactionTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyForumFeedParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyForumFeedTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyForumFriendsUpdatesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyForumFriendsUpdatesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyForumPostsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyForumPostsStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyForumPostsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyForumPostsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyForumSubscribedThreadsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyForumSubscribedThreadsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyForumThreadsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyForumThreadsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyForumThreadsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyGymParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyGymTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyHalloweenParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyHalloweenTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyHoFParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyHoFTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyHonorsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<UserHonorsCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyHonorsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyIconsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyIconsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyInventoryParams {
    #[serde(rename = "cat")]
    pub cat: TornInventoryItemType,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyInventoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyInventoryParams {
    pub fn new(cat: TornInventoryItemType) -> Self {
        Self {
            cat,
            offset: None,
            limit: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyItemMarketListingsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyItemMarketListingsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyItemModsInformationParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyItemModsInformationTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyJobParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyJobTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyJobPointsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyJobPointsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyJobRanksParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyJobRanksTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyContactsListParams {
    #[serde(rename = "cat")]
    pub cat: UserListEnum,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyContactsListStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyContactsListSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyContactsListTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyContactsListParams {
    pub fn new(cat: UserListEnum) -> Self {
        Self {
            cat,
            striptags: None,
            limit: None,
            offset: None,
            sort: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyLogsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "log")]
    pub log: Option<Vec<LogId>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<LogCategoryId>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "target")]
    pub target: Option<UserId>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyLogsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "nanostamp")]
    pub nanostamp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetUserLookupParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserLookupTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyMedalsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<UserMedalsCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyMedalsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyMeritsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyMeritsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyMessagesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyMessagesSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyMessagesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyMissionsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyMissionsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyMoneyParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyMoneyTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyNetworthParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyNetworthTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyNewEventsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyNewEventsStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyNewEventsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyNewMessagesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyNewMessagesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyNotificationsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyNotificationsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyOrganizedCrimeParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyOrganizedCrimeTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyAvailableOrganizedCrimesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyAvailableOrganizedCrimesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyPerksParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyPerksTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyPersonalStatsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<PersonalStatsCategoryEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "stat")]
    pub stat: Option<Vec<PersonalStatsStatName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyPlayerListsParams {
    #[serde(rename = "cat")]
    pub cat: UserPlayerListsCategoryEnum,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyPlayerListsStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyPlayerListsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyPlayerListsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyPlayerListsParams {
    pub fn new(cat: UserPlayerListsCategoryEnum) -> Self {
        Self {
            cat,
            striptags: None,
            limit: None,
            offset: None,
            sort: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyProfileParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyProfileStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyProfileTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyPropertiesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<GetMyPropertiesFiltersParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyPropertiesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyPropertyParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyPropertyTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyRacesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyRacesSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<RacingRaceTypeEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyRacesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyRacingRecordsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyRacingRecordsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyReferralsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyReferralsStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyReferralsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyRefillsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyRefillsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyReportsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<ReportTypeEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "target")]
    pub target: Option<UserId>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyReportsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyReportsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyRevivesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<ApiFiltersAttacksRevivesEnum>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sortby")]
    pub sortby: Option<GetMyRevivesSortbyParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyRevivesSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyRevivesStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyRevivesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyRevivesSimplifiedParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<ApiFiltersAttacksRevivesEnum>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sortby")]
    pub sortby: Option<GetMyRevivesSimplifiedSortbyParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyRevivesSimplifiedSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetMyRevivesSimplifiedStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyRevivesSimplifiedTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetUsersSearchParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "name")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<Vec<GetUsersSearchFiltersParameterItem>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetUsersSearchSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cursor")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUsersSearchTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMySkillsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMySkillsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetUsersSnapshotParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUsersSnapshotTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyStocksParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyStocksTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetUserTimestampParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserTimestampTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyTradesParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<TradeCategoryEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetMyTradesSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyTradesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyTravelInformationParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyTravelInformationTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyTravelInventoryParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyTravelInventoryTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyVirusCodingInformationParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyVirusCodingInformationTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyWeaponExpParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyWeaponExpTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetMyWorkstatsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyWorkstatsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyCrimesParams {
    #[serde(rename = "crimeId")]
    pub crime_id: TornCrimeId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyCrimesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyCrimesParams {
    pub fn new(crime_id: TornCrimeId) -> Self {
        Self {
            crime_id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserBasicInformationParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetUserBasicInformationStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserBasicInformationTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserBasicInformationParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            striptags: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserBountiesParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserBountiesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserBountiesParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserCompetitionInfoParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserCompetitionInfoTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserCompetitionInfoParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserCriminalRecordParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserCriminalRecordTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserCriminalRecordParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserDiscordParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserDiscordTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserDiscordParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserDisplayCaseParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<UserItemsCategory>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetUserDisplayCaseSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserDisplayCaseTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserDisplayCaseParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            cat: None,
            offset: None,
            limit: None,
            sort: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserFactionParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserFactionTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserFactionParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserForumPostsParams {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetUserForumPostsStriptagsParameter>,
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetUserForumPostsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserForumPostsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserForumPostsParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            striptags: None,
            id,
            limit: None,
            sort: None,
            r#from: None,
            to: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserForumThreadsParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "sort")]
    pub sort: Option<GetUserForumThreadsSortParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "from")]
    pub r#from: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "to")]
    pub to: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserForumThreadsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserForumThreadsParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            limit: None,
            sort: None,
            r#from: None,
            to: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserHoFParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserHoFTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserHoFParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserIconsParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserIconsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserIconsParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserJobParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserJobTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserJobParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserMedalsParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserMedalsTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserMedalsParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserPersonalStatsParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cat")]
    pub cat: Option<PersonalStatsCategoryEnum>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "stat")]
    pub stat: Option<Vec<PersonalStatsStatName>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserPersonalStatsParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            cat: None,
            stat: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserProfileParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "striptags")]
    pub striptags: Option<GetUserProfileStriptagsParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserProfileTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserProfileParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            striptags: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserPropertiesParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "filters")]
    pub filters: Option<GetUserPropertiesFiltersParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "offset")]
    pub offset: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "limit")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserPropertiesTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserPropertiesParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            filters: None,
            offset: None,
            limit: None,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetUserPropertyParams {
    #[serde(rename = "id")]
    pub id: UserDiscordPathId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetUserPropertyTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetUserPropertyParams {
    pub fn new(id: UserDiscordPathId) -> Self {
        Self {
            id,
            timestamp: None,
            comment: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyDetailedTradeParams {
    #[serde(rename = "tradeId")]
    pub trade_id: TradeId,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "timestamp")]
    pub timestamp: Option<GetMyDetailedTradeTimestampParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "comment")]
    pub comment: Option<String>,
}
impl GetMyDetailedTradeParams {
    pub fn new(trade_id: TradeId) -> Self {
        Self {
            trade_id,
            timestamp: None,
            comment: None,
        }
    }
}
impl<'a, T: HttpTransport> OpenApi<'a, T> {
    #[doc = "Get any Company selection (`GET /company`).\n\nKey access level depends on the required selections. <br> Choose one or more selections (comma separated).\n\nUpstream stability: Stable."]
    pub async fn get_company_generic(
        &self,
        params: GetCompanyGenericParams,
        options: ExecutionOptions,
    ) -> Result<GetCompanyGenericResponse, SdkError> {
        let plan = request_plan("/company", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /company` following `_metadata.links`; each page decodes into [`GetCompanyGenericResponse`]."]
    pub fn get_company_generic_pages(
        &self,
        params: GetCompanyGenericParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, GetCompanyGenericResponse>, SdkError> {
        let plan = request_plan("/company", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Get your company's applications (`GET /company/applications`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_company_applications(
        &self,
        params: GetMyCompanyApplicationsParams,
        options: ExecutionOptions,
    ) -> Result<CompanyApplicationsResponse, SdkError> {
        let plan = request_plan("/company/applications", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get my company's employees (`GET /company/employees`).\n\nRequires public access key. <br>When using Limited, Custom or Full access API keys, the response will be:<br>\n * for director: CompanyEmployeeFull\n * for employee: CompanyEmployeeExtended\n * anyone else: CompanyEmployee.\n\nUpstream stability: Stable."]
    pub async fn get_my_company_employees(
        &self,
        params: GetMyCompanyEmployeesParams,
        options: ExecutionOptions,
    ) -> Result<CompanyEmployeesResponse, SdkError> {
        let plan = request_plan("/company/employees", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your company's income chart (`GET /company/incomechart`).\n\nRequires limited access key. <br>Only available to the company director.<br>Returns the income of the last month by default, or the full history of the company with the 'full' category.<br>The totals cover the returned days.\n\nUpstream stability: Unstable."]
    pub async fn get_my_company_income_chart(
        &self,
        params: GetMyCompanyIncomeChartParams,
        options: ExecutionOptions,
    ) -> Result<CompanyIncomeChartResponse, SdkError> {
        let plan = request_plan("/company/incomechart", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = " (`GET /company/lookup`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_company_lookup(
        &self,
        params: GetCompanyLookupParams,
        options: ExecutionOptions,
    ) -> Result<CompanyLookupResponse, SdkError> {
        let plan = request_plan("/company/lookup", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your company's news details (`GET /company/news`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_company_news(
        &self,
        params: GetMyCompanyNewsParams,
        options: ExecutionOptions,
    ) -> Result<NewsResponse, SdkError> {
        let plan = request_plan("/company/news", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /company/news` following `_metadata.links`; each page decodes into [`NewsResponse`]."]
    pub fn get_my_company_news_pages(
        &self,
        params: GetMyCompanyNewsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, NewsResponse>, SdkError> {
        let plan = request_plan("/company/news", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /company/news` pages: yields every [`News`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_company_news_items(
        &self,
        params: GetMyCompanyNewsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<News, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/company/news", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<News>())
    }
    #[doc = "Get my company's profile (`GET /company/profile`).\n\nRequires public access key. <br>When using Limited, Custom or Full access API keys, the response will be of type CompanyProfileExtended, otherwise it will be CompanyProfile.\n\nUpstream stability: Stable."]
    pub async fn get_my_company_profile(
        &self,
        params: GetMyCompanyProfileParams,
        options: ExecutionOptions,
    ) -> Result<CompanyProfileResponseMixed, SdkError> {
        let plan = request_plan("/company/profile", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Search companies by name or other criteria (`GET /company/search`).\n\nRequires public access key. <br>This selection is standalone and cannot be used together with other selections.\n\nUpstream stability: Stable."]
    pub async fn get_companies_search(
        &self,
        params: GetCompaniesSearchParams,
        options: ExecutionOptions,
    ) -> Result<CompaniesSearchResponse, SdkError> {
        let plan = request_plan("/company/search", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /company/search` following `_metadata.links`; each page decodes into [`CompaniesSearchResponse`]."]
    pub fn get_companies_search_pages(
        &self,
        params: GetCompaniesSearchParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, CompaniesSearchResponse>, SdkError> {
        let plan = request_plan("/company/search", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /company/search` pages: yields every [`CompanySearchProfile`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_companies_search_items(
        &self,
        params: GetCompaniesSearchParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<CompanySearchProfile, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/company/search", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<CompanySearchProfile>())
    }
    #[doc = "Get daily companies snapshot CSV (`GET /company/snapshot`).\n\nRequires public access key.<br>Returns a CSV daily snapshot of companies.<br>This selection is standalone and cannot be used together with other selections.<br>\nCSV columns: id, name, created_at, days_old, image, type, rating, director_id,\nemployees_hired, employees_capacity, daily_income, daily_customers,\nweekly_income, weekly_customers, applications_allowed\n\nUpstream stability: Stable."]
    pub async fn get_companies_snapshot(
        &self,
        params: GetCompaniesSnapshotParams,
        options: ExecutionOptions,
    ) -> Result<String, SdkError> {
        let plan = request_plan("/company/snapshot", &[], &params)?;
        execute_text(self.client, plan, options).await
    }
    #[doc = "Get your company's stock (`GET /company/stock`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_company_stock(
        &self,
        params: GetMyCompanyStockParams,
        options: ExecutionOptions,
    ) -> Result<CompanyStockResponse, SdkError> {
        let plan = request_plan("/company/stock", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get current server time (`GET /company/timestamp`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_company_timestamp(
        &self,
        params: GetCompanyTimestampParams,
        options: ExecutionOptions,
    ) -> Result<TimestampResponse, SdkError> {
        let plan = request_plan("/company/timestamp", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a company's employees (`GET /company/{id}/employees`).\n\nRequires public access key.\n\nUpstream stability: Stable."]
    pub async fn get_company_employees(
        &self,
        params: GetCompanyEmployeesParams,
        options: ExecutionOptions,
    ) -> Result<CompanyEmployeesResponseBasic, SdkError> {
        let plan = request_plan("/company/{id}/employees", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a company's profile (`GET /company/{id}/profile`).\n\nRequires public access key.\n\nUpstream stability: Stable."]
    pub async fn get_company_profile(
        &self,
        params: GetCompanyProfileParams,
        options: ExecutionOptions,
    ) -> Result<CompanyProfileResponse, SdkError> {
        let plan = request_plan("/company/{id}/profile", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a list of companies for a specific company type (`GET /company/{typeId}/companies`).\n\n<b>Globally cached selection (1 hour).</b><br><br>Requires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_companies_list(
        &self,
        params: GetCompaniesListParams,
        options: ExecutionOptions,
    ) -> Result<CompaniesResponse, SdkError> {
        let plan = request_plan("/company/{typeId}/companies", &["typeId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /company/{typeId}/companies` following `_metadata.links`; each page decodes into [`CompaniesResponse`]."]
    pub fn get_companies_list_pages(
        &self,
        params: GetCompaniesListParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, CompaniesResponse>, SdkError> {
        let plan = request_plan("/company/{typeId}/companies", &["typeId"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /company/{typeId}/companies` pages: yields every [`CompanyProfile`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_companies_list_items(
        &self,
        params: GetCompaniesListParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<CompanyProfile, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/company/{typeId}/companies", &["typeId"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<CompanyProfile>())
    }
    #[doc = "Get any Faction selection (`GET /faction`).\n\nKey access level depends on the required selections. <br> Choose one or more selections (comma separated).\n\nUpstream stability: Stable."]
    pub async fn get_faction_generic(
        &self,
        params: GetFactionGenericParams,
        options: ExecutionOptions,
    ) -> Result<GetFactionGenericResponse, SdkError> {
        let plan = request_plan("/faction", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction` following `_metadata.links`; each page decodes into [`GetFactionGenericResponse`]."]
    pub fn get_faction_generic_pages(
        &self,
        params: GetFactionGenericParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, GetFactionGenericResponse>, SdkError> {
        let plan = request_plan("/faction", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Get your faction's applications (`GET /faction/applications`).\n\nRequires minimal access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_applications(
        &self,
        params: GetMyFactionApplicationsParams,
        options: ExecutionOptions,
    ) -> Result<FactionApplicationsResponse, SdkError> {
        let plan = request_plan("/faction/applications", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction's detailed attacks (`GET /faction/attacks`).\n\nRequires limited access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_attacks(
        &self,
        params: GetMyFactionAttacksParams,
        options: ExecutionOptions,
    ) -> Result<AttacksResponse, SdkError> {
        let plan = request_plan("/faction/attacks", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/attacks` following `_metadata.links`; each page decodes into [`AttacksResponse`]."]
    pub fn get_my_faction_attacks_pages(
        &self,
        params: GetMyFactionAttacksParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, AttacksResponse>, SdkError> {
        let plan = request_plan("/faction/attacks", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/attacks` pages: yields every [`Attack`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_attacks_items(
        &self,
        params: GetMyFactionAttacksParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<Attack, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/attacks", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<Attack>())
    }
    #[doc = "Get your faction's simplified attacks (`GET /faction/attacksfull`).\n\nRequires limited access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_attacks_simplified(
        &self,
        params: GetMyFactionAttacksSimplifiedParams,
        options: ExecutionOptions,
    ) -> Result<AttacksFullResponse, SdkError> {
        let plan = request_plan("/faction/attacksfull", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/attacksfull` following `_metadata.links`; each page decodes into [`AttacksFullResponse`]."]
    pub fn get_my_faction_attacks_simplified_pages(
        &self,
        params: GetMyFactionAttacksSimplifiedParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, AttacksFullResponse>, SdkError> {
        let plan = request_plan("/faction/attacksfull", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/attacksfull` pages: yields every [`AttackSimplified`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_attacks_simplified_items(
        &self,
        params: GetMyFactionAttacksSimplifiedParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<AttackSimplified, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/attacksfull", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<AttackSimplified>())
    }
    #[doc = "Get your faction's & member's balance details (`GET /faction/balance`).\n\nRequires limited access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_balance(
        &self,
        params: GetMyFactionBalanceParams,
        options: ExecutionOptions,
    ) -> Result<FactionBalanceResponse, SdkError> {
        let plan = request_plan("/faction/balance", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction's basic details (`GET /faction/basic`).\n\nRequires public access key. <br> The 'is_enlisted' value will be populated if you have API faction permissions (with custom, limited or full access keys), otherwise it will be set as null.\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_basic_information(
        &self,
        params: GetMyFactionBasicInformationParams,
        options: ExecutionOptions,
    ) -> Result<FactionBasicResponse, SdkError> {
        let plan = request_plan("/faction/basic", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction's current chain (`GET /faction/chain`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_chain(
        &self,
        params: GetMyFactionChainParams,
        options: ExecutionOptions,
    ) -> Result<FactionOngoingChainResponse, SdkError> {
        let plan = request_plan("/faction/chain", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction's latest chain report (`GET /faction/chainreport`).\n\nRequires public access key. <br> This includes currently ongoing chains.\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_latest_chain_report(
        &self,
        params: GetMyFactionLatestChainReportParams,
        options: ExecutionOptions,
    ) -> Result<FactionChainReportResponse, SdkError> {
        let plan = request_plan("/faction/chainreport", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a list of your faction's completed chains (`GET /faction/chains`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_completed_chains(
        &self,
        params: GetMyFactionCompletedChainsParams,
        options: ExecutionOptions,
    ) -> Result<FactionChainsResponse, SdkError> {
        let plan = request_plan("/faction/chains", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/chains` following `_metadata.links`; each page decodes into [`FactionChainsResponse`]."]
    pub fn get_my_faction_completed_chains_pages(
        &self,
        params: GetMyFactionCompletedChainsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionChainsResponse>, SdkError> {
        let plan = request_plan("/faction/chains", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/chains` pages: yields every [`FactionChain`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_completed_chains_items(
        &self,
        params: GetMyFactionCompletedChainsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionChain, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/chains", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionChain>())
    }
    #[doc = "Get your faction's challenge contributors (`GET /faction/contributors`).\n\nRequires limiteed access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_contributors(
        &self,
        params: GetMyFactionContributorsParams,
        options: ExecutionOptions,
    ) -> Result<FactionContributorsResponse, SdkError> {
        let plan = request_plan("/faction/contributors", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction members crime experience (`GET /faction/crimeexp`).\n\nRequires minimal access key. <br>Members are ordered descending, from highest crime experience to lowest.\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_crime_exp(
        &self,
        params: GetMyFactionCrimeExpParams,
        options: ExecutionOptions,
    ) -> Result<FactionCrimeExpResponse, SdkError> {
        let plan = request_plan("/faction/crimeexp", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction's organized crimes (`GET /faction/crimes`).\n\nRequires minimal access key with faction API access permissions. <br> It's possible to get older entries either by timestamp range (from, to) or with offset.<br> Crimes are ordered depending on the category chosen:\n * For categories 'all' & 'available', the ordering field is 'created_at'.\n * For categories 'successful', 'failed' & 'completed', the ordering field is 'executed_at'.\n * For categories 'recruiting' & 'expired', the ordering field is 'expired_at'.\n * For category 'planning', the ordering field is 'ready_at'.\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_organized_crimes(
        &self,
        params: GetMyFactionOrganizedCrimesParams,
        options: ExecutionOptions,
    ) -> Result<FactionCrimesResponse, SdkError> {
        let plan = request_plan("/faction/crimes", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/crimes` following `_metadata.links`; each page decodes into [`FactionCrimesResponse`]."]
    pub fn get_my_faction_organized_crimes_pages(
        &self,
        params: GetMyFactionOrganizedCrimesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionCrimesResponse>, SdkError> {
        let plan = request_plan("/faction/crimes", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/crimes` pages: yields every [`FactionCrime`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_organized_crimes_items(
        &self,
        params: GetMyFactionOrganizedCrimesParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionCrime, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/crimes", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionCrime>())
    }
    #[doc = "Get all dirty bombs (`GET /faction/dirtybombs`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_warfare_dirty_bombs(
        &self,
        params: GetWarfareDirtyBombsParams,
        options: ExecutionOptions,
    ) -> Result<FactionWarfareDirtyBombsResponse, SdkError> {
        let plan = request_plan("/faction/dirtybombs", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction's news ticker headlines (`GET /faction/headlines`).\n\nRequires minimal access key with faction API access permissions. <br>Returns the headlines currently shown in your faction's news ticker. 'importance' is 'urgent' for headlines marked as urgent.\n\nUpstream stability: Unstable."]
    pub async fn get_my_faction_headlines(
        &self,
        params: GetMyFactionHeadlinesParams,
        options: ExecutionOptions,
    ) -> Result<FactionHeadlinesResponse, SdkError> {
        let plan = request_plan("/faction/headlines", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction's hall of fame rankings. (`GET /faction/hof`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_my_faction_ho_f(
        &self,
        params: GetMyFactionHoFParams,
        options: ExecutionOptions,
    ) -> Result<FactionHofResponse, SdkError> {
        let plan = request_plan("/faction/hof", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction's inventory items. (`GET /faction/inventory`).\n\n<b>Cached selection (5 minutes, all items cached at once).</b><br><br>Requires limited access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_my_faction_inventory(
        &self,
        params: GetMyFactionInventoryParams,
        options: ExecutionOptions,
    ) -> Result<FactionInventoryResponse, SdkError> {
        let plan = request_plan("/faction/inventory", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/inventory` following `_metadata.links`; each page decodes into [`FactionInventoryResponse`]."]
    pub fn get_my_faction_inventory_pages(
        &self,
        params: GetMyFactionInventoryParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionInventoryResponse>, SdkError> {
        let plan = request_plan("/faction/inventory", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/inventory` pages: yields every [`FactionInventoryItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_inventory_items(
        &self,
        params: GetMyFactionInventoryParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionInventoryItem, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/inventory", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionInventoryItem>())
    }
    #[doc = " (`GET /faction/lookup`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_faction_lookup(
        &self,
        params: GetFactionLookupParams,
        options: ExecutionOptions,
    ) -> Result<FactionLookupResponse, SdkError> {
        let plan = request_plan("/faction/lookup", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a list of your faction's members (`GET /faction/members`).\n\nRequires public access key. <br> The 'revive_setting' value will be populated (not Unknown) if you have faction permissions (with custom, limited or full access keys), otherwise it will be set as 'Unknown'.\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_members(
        &self,
        params: GetMyFactionMembersParams,
        options: ExecutionOptions,
    ) -> Result<FactionMembersResponse, SdkError> {
        let plan = request_plan("/faction/members", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction's news details (`GET /faction/news`).\n\nRequires minimal access key with faction API access permissions. <br> It is possible to pass up to 10 categories at the time (comma separated). Categories 'attack', 'depositFunds' and 'giveFunds' are only available with 'Custom', 'Limited' or 'Full' access keys.<br><br>Pagination: `from` and `to` work at one-second resolution, so to page without gaps or repeats use the `nanostamp` cursor (returned as `_metadata.nanostamp`, sent without `to`); the `prev` link does this automatically when sorting descending.\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_news(
        &self,
        params: GetMyFactionNewsParams,
        options: ExecutionOptions,
    ) -> Result<FactionNewsResponse, SdkError> {
        let plan = request_plan("/faction/news", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/news` following `_metadata.links`; each page decodes into [`FactionNewsResponse`]."]
    pub fn get_my_faction_news_pages(
        &self,
        params: GetMyFactionNewsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionNewsResponse>, SdkError> {
        let plan = request_plan("/faction/news", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/news` pages: yields every [`News`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_news_items(
        &self,
        params: GetMyFactionNewsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<News, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/news", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<News>())
    }
    #[doc = "Get your faction's positions details (`GET /faction/positions`).\n\nRequires minimal access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_positions(
        &self,
        params: GetMyFactionPositionsParams,
        options: ExecutionOptions,
    ) -> Result<FactionPositionsResponse, SdkError> {
        let plan = request_plan("/faction/positions", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a list of current rackets (`GET /faction/rackets`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_faction_rackets(
        &self,
        params: GetFactionRacketsParams,
        options: ExecutionOptions,
    ) -> Result<FactionRacketsResponse, SdkError> {
        let plan = request_plan("/faction/rackets", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get raids history for your faction (`GET /faction/raids`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_raids_history(
        &self,
        params: GetMyFactionRaidsHistoryParams,
        options: ExecutionOptions,
    ) -> Result<FactionRaidsResponse, SdkError> {
        let plan = request_plan("/faction/raids", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/raids` following `_metadata.links`; each page decodes into [`FactionRaidsResponse`]."]
    pub fn get_my_faction_raids_history_pages(
        &self,
        params: GetMyFactionRaidsHistoryParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionRaidsResponse>, SdkError> {
        let plan = request_plan("/faction/raids", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/raids` pages: yields every [`FactionRaidWarfare`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_raids_history_items(
        &self,
        params: GetMyFactionRaidsHistoryParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionRaidWarfare, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/raids", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionRaidWarfare>())
    }
    #[doc = "Get ranked wars history for your faction (`GET /faction/rankedwars`).\n\nRequires public access key. <br> Use offset to get older results which are always ordered descending.\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_ranked_wars_history(
        &self,
        params: GetMyFactionRankedWarsHistoryParams,
        options: ExecutionOptions,
    ) -> Result<FactionRankedWarResponse, SdkError> {
        let plan = request_plan("/faction/rankedwars", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/rankedwars` following `_metadata.links`; each page decodes into [`FactionRankedWarResponse`]."]
    pub fn get_my_faction_ranked_wars_history_pages(
        &self,
        params: GetMyFactionRankedWarsHistoryParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionRankedWarResponse>, SdkError> {
        let plan = request_plan("/faction/rankedwars", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/rankedwars` pages: yields every [`FactionRankedWarDetails`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_ranked_wars_history_items(
        &self,
        params: GetMyFactionRankedWarsHistoryParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionRankedWarDetails, ClientError>> + 'a, SdkError>
    {
        let plan = request_plan("/faction/rankedwars", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionRankedWarDetails>())
    }
    #[doc = "Get faction reports (`GET /faction/reports`).\n\nRequires limited access key. <br>\nThe limit is set to 25 when requesting any category other than 'stats'.<br>\nWhen requesting the 'stats' category, limit can be increased up to 100.\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_reports(
        &self,
        params: GetMyFactionReportsParams,
        options: ExecutionOptions,
    ) -> Result<ReportsResponse, SdkError> {
        let plan = request_plan("/faction/reports", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/reports` following `_metadata.links`; each page decodes into [`ReportsResponse`]."]
    pub fn get_my_faction_reports_pages(
        &self,
        params: GetMyFactionReportsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, ReportsResponse>, SdkError> {
        let plan = request_plan("/faction/reports", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/reports` pages: yields every [`Report`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_reports_items(
        &self,
        params: GetMyFactionReportsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<Report, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/reports", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<Report>())
    }
    #[doc = "Get your faction's detailed revives (`GET /faction/revives`).\n\nRequires minimal access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_revives(
        &self,
        params: GetMyFactionRevivesParams,
        options: ExecutionOptions,
    ) -> Result<RevivesResponse, SdkError> {
        let plan = request_plan("/faction/revives", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/revives` following `_metadata.links`; each page decodes into [`RevivesResponse`]."]
    pub fn get_my_faction_revives_pages(
        &self,
        params: GetMyFactionRevivesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, RevivesResponse>, SdkError> {
        let plan = request_plan("/faction/revives", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/revives` pages: yields every [`Revive`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_revives_items(
        &self,
        params: GetMyFactionRevivesParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<Revive, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/revives", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<Revive>())
    }
    #[doc = "Get your faction's simplified revives (`GET /faction/revivesFull`).\n\nRequires minimal access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_revives_simplified(
        &self,
        params: GetMyFactionRevivesSimplifiedParams,
        options: ExecutionOptions,
    ) -> Result<RevivesFullResponse, SdkError> {
        let plan = request_plan("/faction/revivesFull", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/revivesFull` following `_metadata.links`; each page decodes into [`RevivesFullResponse`]."]
    pub fn get_my_faction_revives_simplified_pages(
        &self,
        params: GetMyFactionRevivesSimplifiedParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, RevivesFullResponse>, SdkError> {
        let plan = request_plan("/faction/revivesFull", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/revivesFull` pages: yields every [`ReviveSimplified`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_faction_revives_simplified_items(
        &self,
        params: GetMyFactionRevivesSimplifiedParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ReviveSimplified, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/revivesFull", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ReviveSimplified>())
    }
    #[doc = "Search factions by name or other criteria (`GET /faction/search`).\n\nRequires public access key. <br>This selection is standalone and cannot be used together with other selections.\n\nUpstream stability: Stable."]
    pub async fn get_faction_search(
        &self,
        params: GetFactionSearchParams,
        options: ExecutionOptions,
    ) -> Result<FactionSearchResponse, SdkError> {
        let plan = request_plan("/faction/search", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/search` following `_metadata.links`; each page decodes into [`FactionSearchResponse`]."]
    pub fn get_faction_search_pages(
        &self,
        params: GetFactionSearchParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionSearchResponse>, SdkError> {
        let plan = request_plan("/faction/search", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/search` pages: yields every [`FactionSearch`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_faction_search_items(
        &self,
        params: GetFactionSearchParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionSearch, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/search", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionSearch>())
    }
    #[doc = "Get daily factions snapshot CSV (`GET /faction/snapshot`).\n\nRequires public access key.<br>Returns a CSV daily snapshot of factions.<br>This selection is standalone and cannot be used together with other selections.<br>\nCSV columns: id, name, tag, tag_image, banner_image, leader_id, co_leader_id, respect, days_old, rank, members, members_max, member_list, recruiting, destroyed_timestamp\n\nUpstream stability: Stable."]
    pub async fn get_factions_snapshot(
        &self,
        params: GetFactionsSnapshotParams,
        options: ExecutionOptions,
    ) -> Result<String, SdkError> {
        let plan = request_plan("/faction/snapshot", &[], &params)?;
        execute_text(self.client, plan, options).await
    }
    #[doc = "Get your faction's challenges stats (`GET /faction/stats`).\n\nRequires minimal access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_stats(
        &self,
        params: GetMyFactionStatsParams,
        options: ExecutionOptions,
    ) -> Result<FactionStatsResponse, SdkError> {
        let plan = request_plan("/faction/stats", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a list of your faction's territories (`GET /faction/territory`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_territory(
        &self,
        params: GetMyFactionTerritoryParams,
        options: ExecutionOptions,
    ) -> Result<FactionTerritoriesResponse, SdkError> {
        let plan = request_plan("/faction/territory", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a list territory ownership (`GET /faction/territoryownership`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_territory_ownership(
        &self,
        params: GetTerritoryOwnershipParams,
        options: ExecutionOptions,
    ) -> Result<FactionTerritoriesOwnershipResponse, SdkError> {
        let plan = request_plan("/faction/territoryownership", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get territory wars history for your faction (`GET /faction/territorywars`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_territory_wars_history(
        &self,
        params: GetMyFactionTerritoryWarsHistoryParams,
        options: ExecutionOptions,
    ) -> Result<FactionTerritoryWarsHistoryResponse, SdkError> {
        let plan = request_plan("/faction/territorywars", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get current server time (`GET /faction/timestamp`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_faction_timestamp(
        &self,
        params: GetFactionTimestampParams,
        options: ExecutionOptions,
    ) -> Result<TimestampResponse, SdkError> {
        let plan = request_plan("/faction/timestamp", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your faction's upgrades (`GET /faction/upgrades`).\n\nRequires minimal access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_upgrades(
        &self,
        params: GetMyFactionUpgradesParams,
        options: ExecutionOptions,
    ) -> Result<FactionUpgradesResponse, SdkError> {
        let plan = request_plan("/faction/upgrades", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get faction warfare (`GET /faction/warfare`).\n\nThis selection is replaced by other warfare selections and 'faction' -> 'dirtybombs'.<br>This will be removed on 1st January 2027<b></b>.<br>Requires public access key. <br>The response depends on the selected category.\n\nUpstream stability: Stable."]
    pub async fn get_warfare(
        &self,
        params: GetWarfareParams,
        options: ExecutionOptions,
    ) -> Result<FactionWarfareResponse, SdkError> {
        let plan = request_plan("/faction/warfare", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/warfare` following `_metadata.links`; each page decodes into [`FactionWarfareResponse`]."]
    pub fn get_warfare_pages(
        &self,
        params: GetWarfareParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionWarfareResponse>, SdkError> {
        let plan = request_plan("/faction/warfare", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/warfare` pages: yields every [`GetWarfareItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_warfare_items(
        &self,
        params: GetWarfareParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<GetWarfareItem, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/warfare", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<GetWarfareItem>())
    }
    #[doc = "Get all chains (`GET /faction/warfarechains`).\n\nRequires public access key. <br>By default, active chains are returned.\n\nUpstream stability: Stable."]
    pub async fn get_warfare_chains(
        &self,
        params: GetWarfareChainsParams,
        options: ExecutionOptions,
    ) -> Result<FactionWarfareChainsResponse, SdkError> {
        let plan = request_plan("/faction/warfarechains", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/warfarechains` following `_metadata.links`; each page decodes into [`FactionWarfareChainsResponse`]."]
    pub fn get_warfare_chains_pages(
        &self,
        params: GetWarfareChainsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionWarfareChainsResponse>, SdkError> {
        let plan = request_plan("/faction/warfarechains", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/warfarechains` pages: yields every [`FactionChainWarfare`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_warfare_chains_items(
        &self,
        params: GetWarfareChainsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionChainWarfare, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/warfarechains", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionChainWarfare>())
    }
    #[doc = "Get all raids (`GET /faction/warfareraids`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_warfare_raids(
        &self,
        params: GetWarfareRaidsParams,
        options: ExecutionOptions,
    ) -> Result<FactionWarfareRaidsResponse, SdkError> {
        let plan = request_plan("/faction/warfareraids", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/warfareraids` following `_metadata.links`; each page decodes into [`FactionWarfareRaidsResponse`]."]
    pub fn get_warfare_raids_pages(
        &self,
        params: GetWarfareRaidsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionWarfareRaidsResponse>, SdkError> {
        let plan = request_plan("/faction/warfareraids", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/warfareraids` pages: yields every [`FactionRaidWarfare`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_warfare_raids_items(
        &self,
        params: GetWarfareRaidsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionRaidWarfare, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/warfareraids", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionRaidWarfare>())
    }
    #[doc = "Get all ranked wars (`GET /faction/warfareranked`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_warfare_ranked_wars(
        &self,
        params: GetWarfareRankedWarsParams,
        options: ExecutionOptions,
    ) -> Result<FactionWarfareRankedResponse, SdkError> {
        let plan = request_plan("/faction/warfareranked", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/warfareranked` following `_metadata.links`; each page decodes into [`FactionWarfareRankedResponse`]."]
    pub fn get_warfare_ranked_wars_pages(
        &self,
        params: GetWarfareRankedWarsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionWarfareRankedResponse>, SdkError> {
        let plan = request_plan("/faction/warfareranked", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/warfareranked` pages: yields every [`FactionRankedWarDetails`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_warfare_ranked_wars_items(
        &self,
        params: GetWarfareRankedWarsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionRankedWarDetails, ClientError>> + 'a, SdkError>
    {
        let plan = request_plan("/faction/warfareranked", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionRankedWarDetails>())
    }
    #[doc = "Get all territory wars (`GET /faction/warfareterritory`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_warfare_territory_wars(
        &self,
        params: GetWarfareTerritoryWarsParams,
        options: ExecutionOptions,
    ) -> Result<FactionWarfareTerritoryWarsResponse, SdkError> {
        let plan = request_plan("/faction/warfareterritory", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/warfareterritory` following `_metadata.links`; each page decodes into [`FactionWarfareTerritoryWarsResponse`]."]
    pub fn get_warfare_territory_wars_pages(
        &self,
        params: GetWarfareTerritoryWarsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionWarfareTerritoryWarsResponse>, SdkError> {
        let plan = request_plan("/faction/warfareterritory", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/warfareterritory` pages: yields every [`FactionTerritoryWarfare`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_warfare_territory_wars_items(
        &self,
        params: GetWarfareTerritoryWarsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionTerritoryWarfare, ClientError>> + 'a, SdkError>
    {
        let plan = request_plan("/faction/warfareterritory", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionTerritoryWarfare>())
    }
    #[doc = "Get your faction's wars & pacts details (`GET /faction/wars`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_my_faction_wars(
        &self,
        params: GetMyFactionWarsParams,
        options: ExecutionOptions,
    ) -> Result<FactionWarsResponse, SdkError> {
        let plan = request_plan("/faction/wars", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a chain report (`GET /faction/{chainId}/chainreport`).\n\nRequires public access key. <br> Chain reports for ongoing chains are available only for your own faction.\n\nUpstream stability: Stable."]
    pub async fn get_chain_report(
        &self,
        params: GetChainReportParams,
        options: ExecutionOptions,
    ) -> Result<FactionChainReportResponse, SdkError> {
        let plan = request_plan("/faction/{chainId}/chainreport", &["chainId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a specific organized crime (`GET /faction/{crimeId}/crime`).\n\nRequires minimal access key with faction API access permissions. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_faction_organized_crime(
        &self,
        params: GetMyFactionOrganizedCrimeParams,
        options: ExecutionOptions,
    ) -> Result<FactionCrimeResponse, SdkError> {
        let plan = request_plan("/faction/{crimeId}/crime", &["crimeId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get the history of a specific organized crime (`GET /faction/{crimeId}/ochistory`).\n\nRequires limited access key with faction API access permissions. <br>Only available for organized crimes of your current faction. Entries are ordered from newest to oldest, limited to the latest 500.<br> The 'details' field depends on the 'action':\n * 'Joined', 'Left' & 'Kicked' return 'FactionOcHistoryRoleDetails'.\n * 'RoleChanged' returns 'FactionOcHistoryRoleChangeDetails'.\n * 'Spawned' returns 'FactionOcHistorySpawnDetails'.\n * 'ItemUsed' & 'ItemLost' return 'FactionOcHistoryItem'.\n * 'Jailed' & 'Hospitalized' return 'FactionOcHistoryPunishmentDetails'.\n * 'Injured' returns 'FactionOcHistoryInjuryDetails'.\n * 'Payout' returns 'FactionOcHistoryPayoutDetails'.\n * 'PayoutReceived' returns 'FactionOcHistoryPayoutReceivedDetails'.\n * 'Completed', 'Failed' & 'Expired' return null.\n\nUpstream stability: Unstable."]
    pub async fn get_my_faction_organized_crime_history(
        &self,
        params: GetMyFactionOrganizedCrimeHistoryParams,
        options: ExecutionOptions,
    ) -> Result<FactionOcHistoryResponse, SdkError> {
        let plan = request_plan("/faction/{crimeId}/ochistory", &["crimeId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a faction's basic details (`GET /faction/{id}/basic`).\n\nRequires public access key. <br> The 'is_enlisted' value will be populated if you're requesting data for your faction and have faction permissions (with custom, limited or full access keys), otherwise it will be set as null.\n\nUpstream stability: Stable."]
    pub async fn get_faction_basic_information(
        &self,
        params: GetFactionBasicInformationParams,
        options: ExecutionOptions,
    ) -> Result<FactionBasicResponse, SdkError> {
        let plan = request_plan("/faction/{id}/basic", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a faction's current chain (`GET /faction/{id}/chain`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_faction_chain(
        &self,
        params: GetFactionChainParams,
        options: ExecutionOptions,
    ) -> Result<FactionOngoingChainResponse, SdkError> {
        let plan = request_plan("/faction/{id}/chain", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a list of a faction's completed chains (`GET /faction/{id}/chains`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_faction_completed_chains(
        &self,
        params: GetFactionCompletedChainsParams,
        options: ExecutionOptions,
    ) -> Result<FactionChainsResponse, SdkError> {
        let plan = request_plan("/faction/{id}/chains", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/{id}/chains` following `_metadata.links`; each page decodes into [`FactionChainsResponse`]."]
    pub fn get_faction_completed_chains_pages(
        &self,
        params: GetFactionCompletedChainsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionChainsResponse>, SdkError> {
        let plan = request_plan("/faction/{id}/chains", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/{id}/chains` pages: yields every [`FactionChain`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_faction_completed_chains_items(
        &self,
        params: GetFactionCompletedChainsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionChain, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/{id}/chains", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionChain>())
    }
    #[doc = "Get a faction's hall of fame rankings. (`GET /faction/{id}/hof`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_faction_ho_f(
        &self,
        params: GetFactionHoFParams,
        options: ExecutionOptions,
    ) -> Result<FactionHofResponse, SdkError> {
        let plan = request_plan("/faction/{id}/hof", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a list of a faction's members (`GET /faction/{id}/members`).\n\nRequires public access key. <br> The 'revive_setting' value will be populated (not Unknown) if you're requesting data for your own faction and have faction permissions (with custom, limited or full access keys), otherwise it will be set as 'Unknown'.\n\nUpstream stability: Stable."]
    pub async fn get_faction_members(
        &self,
        params: GetFactionMembersParams,
        options: ExecutionOptions,
    ) -> Result<FactionMembersResponse, SdkError> {
        let plan = request_plan("/faction/{id}/members", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a faction's raids history (`GET /faction/{id}/raids`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_faction_raids_history(
        &self,
        params: GetFactionRaidsHistoryParams,
        options: ExecutionOptions,
    ) -> Result<FactionRaidsResponse, SdkError> {
        let plan = request_plan("/faction/{id}/raids", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/{id}/raids` following `_metadata.links`; each page decodes into [`FactionRaidsResponse`]."]
    pub fn get_faction_raids_history_pages(
        &self,
        params: GetFactionRaidsHistoryParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionRaidsResponse>, SdkError> {
        let plan = request_plan("/faction/{id}/raids", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/{id}/raids` pages: yields every [`FactionRaidWarfare`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_faction_raids_history_items(
        &self,
        params: GetFactionRaidsHistoryParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionRaidWarfare, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/faction/{id}/raids", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionRaidWarfare>())
    }
    #[doc = "Get a faction's ranked wars history (`GET /faction/{id}/rankedwars`).\n\nRequires public access key. <br> Use offset to get older results which are always ordered descending.\n\nUpstream stability: Stable."]
    pub async fn get_faction_ranked_wars_history(
        &self,
        params: GetFactionRankedWarsHistoryParams,
        options: ExecutionOptions,
    ) -> Result<FactionRankedWarResponse, SdkError> {
        let plan = request_plan("/faction/{id}/rankedwars", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /faction/{id}/rankedwars` following `_metadata.links`; each page decodes into [`FactionRankedWarResponse`]."]
    pub fn get_faction_ranked_wars_history_pages(
        &self,
        params: GetFactionRankedWarsHistoryParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, FactionRankedWarResponse>, SdkError> {
        let plan = request_plan("/faction/{id}/rankedwars", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /faction/{id}/rankedwars` pages: yields every [`FactionRankedWarDetails`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_faction_ranked_wars_history_items(
        &self,
        params: GetFactionRankedWarsHistoryParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<FactionRankedWarDetails, ClientError>> + 'a, SdkError>
    {
        let plan = request_plan("/faction/{id}/rankedwars", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<FactionRankedWarDetails>())
    }
    #[doc = "Get a list of a faction's territories (`GET /faction/{id}/territory`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_faction_territory(
        &self,
        params: GetFactionTerritoryParams,
        options: ExecutionOptions,
    ) -> Result<FactionTerritoriesResponse, SdkError> {
        let plan = request_plan("/faction/{id}/territory", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a faction's territory wars history (`GET /faction/{id}/territorywars`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_faction_territory_wars_history(
        &self,
        params: GetFactionTerritoryWarsHistoryParams,
        options: ExecutionOptions,
    ) -> Result<FactionTerritoryWarsHistoryResponse, SdkError> {
        let plan = request_plan("/faction/{id}/territorywars", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a faction's wars & pacts details (`GET /faction/{id}/wars`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_faction_wars(
        &self,
        params: GetFactionWarsParams,
        options: ExecutionOptions,
    ) -> Result<FactionWarsResponse, SdkError> {
        let plan = request_plan("/faction/{id}/wars", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get raid war details (`GET /faction/{raidWarId}/raidreport`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_raid_report(
        &self,
        params: GetRaidReportParams,
        options: ExecutionOptions,
    ) -> Result<FactionRaidWarReportResponse, SdkError> {
        let plan = request_plan("/faction/{raidWarId}/raidreport", &["raidWarId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get ranked war details (`GET /faction/{rankedWarId}/rankedwarreport`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_ranked_war_report(
        &self,
        params: GetRankedWarReportParams,
        options: ExecutionOptions,
    ) -> Result<FactionRankedWarReportResponse, SdkError> {
        let plan = request_plan(
            "/faction/{rankedWarId}/rankedwarreport",
            &["rankedWarId"],
            &params,
        )?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get territory war details (`GET /faction/{territoryWarId}/territorywarreport`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_territory_war_report(
        &self,
        params: GetTerritoryWarReportParams,
        options: ExecutionOptions,
    ) -> Result<FactionTerritoryWarReportResponse, SdkError> {
        let plan = request_plan(
            "/faction/{territoryWarId}/territorywarreport",
            &["territoryWarId"],
            &params,
        )?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get any Forum selection (`GET /forum`).\n\nRequires public access key. <br>Choose one or more selections (comma separated).\n\nUpstream stability: Stable."]
    pub async fn get_forum_generic(
        &self,
        params: GetForumGenericParams,
        options: ExecutionOptions,
    ) -> Result<GetForumGenericResponse, SdkError> {
        let plan = request_plan("/forum", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /forum` following `_metadata.links`; each page decodes into [`GetForumGenericResponse`]."]
    pub fn get_forum_generic_pages(
        &self,
        params: GetForumGenericParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, GetForumGenericResponse>, SdkError> {
        let plan = request_plan("/forum", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Get publicly available forum categories (`GET /forum/categories`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_forum_categories(
        &self,
        params: GetForumCategoriesParams,
        options: ExecutionOptions,
    ) -> Result<ForumCategoriesResponse, SdkError> {
        let plan = request_plan("/forum/categories", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all available forum selections (`GET /forum/lookup`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_forum_lookup(
        &self,
        params: GetForumLookupParams,
        options: ExecutionOptions,
    ) -> Result<ForumLookupResponse, SdkError> {
        let plan = request_plan("/forum/lookup", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Search forum posts (`GET /forum/search`).\n\nRequires public access key. <br>Searches the publicly available forum categories the same way the forum search does and returns 20 posts per page, newest first. <br>Use the 'prev' and 'next' links in '_metadata' to move between pages; 'total' is counted on the first page and carried over by these links. <br>This selection is standalone and cannot be used together with other selections. <br>Limited to 20 searches per minute per player; error 5 is returned once the limit is reached. <br>The 'name' parameter is the search text. It supports the forum search syntax: '+word' (required), '-word' (excluded) and quoted phrases. <br>The 'target' parameter limits the search to posts of one player ID. <br>The 'cat' parameter limits the search to one forum category ID. <br>Examples:\n * `name=test` - posts containing 'test'.\n * `name=test&target=1` - posts by player 1 containing 'test'.\n * `name=test&target=1&filters=titles` - threads by player 1 with 'test' in the title.\n * `name=+test -bug` - posts containing 'test' but not 'bug'.\n * `name=\"test server\"` - posts containing the exact phrase 'test server'.\n\nUpstream stability: Unstable."]
    pub async fn search_forum_posts(
        &self,
        params: SearchForumPostsParams,
        options: ExecutionOptions,
    ) -> Result<ForumSearchResponse, SdkError> {
        let plan = request_plan("/forum/search", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /forum/search` following `_metadata.links`; each page decodes into [`ForumSearchResponse`]."]
    pub fn search_forum_posts_pages(
        &self,
        params: SearchForumPostsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, ForumSearchResponse>, SdkError> {
        let plan = request_plan("/forum/search", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /forum/search` pages: yields every [`ForumSearchPost`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn search_forum_posts_items(
        &self,
        params: SearchForumPostsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ForumSearchPost, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/forum/search", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ForumSearchPost>())
    }
    #[doc = "Get threads across all forum categories (`GET /forum/threads`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_forum_all_threads(
        &self,
        params: GetForumAllThreadsParams,
        options: ExecutionOptions,
    ) -> Result<ForumThreadsResponse, SdkError> {
        let plan = request_plan("/forum/threads", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /forum/threads` following `_metadata.links`; each page decodes into [`ForumThreadsResponse`]."]
    pub fn get_forum_all_threads_pages(
        &self,
        params: GetForumAllThreadsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, ForumThreadsResponse>, SdkError> {
        let plan = request_plan("/forum/threads", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /forum/threads` pages: yields every [`ForumThreadBase`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_forum_all_threads_items(
        &self,
        params: GetForumAllThreadsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ForumThreadBase, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/forum/threads", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ForumThreadBase>())
    }
    #[doc = "Get current server time (`GET /forum/timestamp`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_forum_timestamp(
        &self,
        params: GetForumTimestampParams,
        options: ExecutionOptions,
    ) -> Result<TimestampResponse, SdkError> {
        let plan = request_plan("/forum/timestamp", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get threads for specific public forum category or categories (`GET /forum/{categoryIds}/threads`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_forum_threads(
        &self,
        params: GetForumThreadsParams,
        options: ExecutionOptions,
    ) -> Result<ForumThreadsResponse, SdkError> {
        let plan = request_plan("/forum/{categoryIds}/threads", &["categoryIds"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /forum/{categoryIds}/threads` following `_metadata.links`; each page decodes into [`ForumThreadsResponse`]."]
    pub fn get_forum_threads_pages(
        &self,
        params: GetForumThreadsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, ForumThreadsResponse>, SdkError> {
        let plan = request_plan("/forum/{categoryIds}/threads", &["categoryIds"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /forum/{categoryIds}/threads` pages: yields every [`ForumThreadBase`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_forum_threads_items(
        &self,
        params: GetForumThreadsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ForumThreadBase, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/forum/{categoryIds}/threads", &["categoryIds"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ForumThreadBase>())
    }
    #[doc = "Get specific forum thread posts (`GET /forum/{threadId}/posts`).\n\nRequires public access key. <br>Returns 20 posts per page for a specific thread. <br> By default, it uses 'offset', but it's possible to filter posts with 'from' & 'to' parameters.\n\nUpstream stability: Stable."]
    pub async fn get_forum_thread_posts(
        &self,
        params: GetForumThreadPostsParams,
        options: ExecutionOptions,
    ) -> Result<ForumPostsResponse, SdkError> {
        let plan = request_plan("/forum/{threadId}/posts", &["threadId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /forum/{threadId}/posts` following `_metadata.links`; each page decodes into [`ForumPostsResponse`]."]
    pub fn get_forum_thread_posts_pages(
        &self,
        params: GetForumThreadPostsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, ForumPostsResponse>, SdkError> {
        let plan = request_plan("/forum/{threadId}/posts", &["threadId"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /forum/{threadId}/posts` pages: yields every [`ForumPost`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_forum_thread_posts_items(
        &self,
        params: GetForumThreadPostsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ForumPost, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/forum/{threadId}/posts", &["threadId"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ForumPost>())
    }
    #[doc = "Get specific thread details (`GET /forum/{threadId}/thread`).\n\nRequires public access key. <br>Contains details of a thread including topic content and poll (if any).\n\nUpstream stability: Stable."]
    pub async fn get_forum_thread(
        &self,
        params: GetForumThreadParams,
        options: ExecutionOptions,
    ) -> Result<ForumThreadResponse, SdkError> {
        let plan = request_plan("/forum/{threadId}/thread", &["threadId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get any Key selection (`GET /key`).\n\n\n\nUpstream stability: Stable."]
    pub async fn get_key_generic(
        &self,
        params: GetKeyGenericParams,
        options: ExecutionOptions,
    ) -> Result<GetKeyGenericResponse, SdkError> {
        let plan = request_plan("/key", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get current key info (`GET /key/info`).\n\nAvailable for any key. <br>'sensitive_data' is true when the key returns the same data as a Limited Access key (e.g. battle stats, revive setting, property and company finances): Limited Access, Full Access and custom keys created with 'Include sensitive data' enabled. Custom keys created before this option existed keep the permissions they had, report false and have 'legacy_permissions' set to true.\n\nUpstream stability: Stable."]
    pub async fn get_key_info(
        &self,
        params: GetKeyInfoParams,
        options: ExecutionOptions,
    ) -> Result<KeyInfoResponse, SdkError> {
        let plan = request_plan("/key/info", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get current key log history (`GET /key/log`).\n\nAvailable for any key. <br>\n * This selection contains up to last 250 request logs.\n\nUpstream stability: Stable."]
    pub async fn get_key_log(
        &self,
        params: GetKeyLogParams,
        options: ExecutionOptions,
    ) -> Result<KeyLogResponse, SdkError> {
        let plan = request_plan("/key/log", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get any Market selection (`GET /market`).\n\nRequires public access key. <br>Choose one or more selections (comma separated).\n\nUpstream stability: Stable."]
    pub async fn get_market_generic(
        &self,
        params: GetMarketGenericParams,
        options: ExecutionOptions,
    ) -> Result<GetMarketGenericResponse, SdkError> {
        let plan = request_plan("/market", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /market` following `_metadata.links`; each page decodes into [`GetMarketGenericResponse`]."]
    pub fn get_market_generic_pages(
        &self,
        params: GetMarketGenericParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, GetMarketGenericResponse>, SdkError> {
        let plan = request_plan("/market", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Get auction house listings (`GET /market/auctionhouse`).\n\n<b>Globally cached selection (15 minutes, ongoing listings only).</b><br><br>Requires public access key. <br>Ongoing listings are cached and delayed; auctionhouse_timestamp and auctionhouse_delay are returned only for the ongoing category. <br>Listings are sorted by their end time: complete listings descending by default, ongoing listings ascending by default.\n\nUpstream stability: Stable."]
    pub async fn get_market_auction_house(
        &self,
        params: GetMarketAuctionHouseParams,
        options: ExecutionOptions,
    ) -> Result<AuctionHouseResponse, SdkError> {
        let plan = request_plan("/market/auctionhouse", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /market/auctionhouse` following `_metadata.links`; each page decodes into [`AuctionHouseResponse`]."]
    pub fn get_market_auction_house_pages(
        &self,
        params: GetMarketAuctionHouseParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, AuctionHouseResponse>, SdkError> {
        let plan = request_plan("/market/auctionhouse", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /market/auctionhouse` pages: yields every [`AuctionHouseListing`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_market_auction_house_items(
        &self,
        params: GetMarketAuctionHouseParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<AuctionHouseListing, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/market/auctionhouse", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<AuctionHouseListing>())
    }
    #[doc = "Get bazaar directory (`GET /market/bazaar`).\n\nRequires public access key. <br> The default response is of type 'BazaarWeekly', but if a category is chosen, the response will be of type 'BazaarSpecialized'.\n\nUpstream stability: Stable."]
    pub async fn get_market_bazaar(
        &self,
        params: GetMarketBazaarParams,
        options: ExecutionOptions,
    ) -> Result<BazaarResponse, SdkError> {
        let plan = request_plan("/market/bazaar", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all available market selections (`GET /market/lookup`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_market_lookup(
        &self,
        params: GetMarketLookupParams,
        options: ExecutionOptions,
    ) -> Result<MarketLookupResponse, SdkError> {
        let plan = request_plan("/market/lookup", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get points price and circulation history (`GET /market/pointshistory`).\n\nRequires public access key. <br>Returns the daily average points market price and the total points in circulation, one entry per day, as used for the points price graph.\n\nUpstream stability: Unstable."]
    pub async fn get_market_points_history(
        &self,
        params: GetMarketPointsHistoryParams,
        options: ExecutionOptions,
    ) -> Result<MarketPointsHistoryResponse, SdkError> {
        let plan = request_plan("/market/pointshistory", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /market/pointshistory` following `_metadata.links`; each page decodes into [`MarketPointsHistoryResponse`]."]
    pub fn get_market_points_history_pages(
        &self,
        params: GetMarketPointsHistoryParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, MarketPointsHistoryResponse>, SdkError> {
        let plan = request_plan("/market/pointshistory", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /market/pointshistory` pages: yields every [`MarketHistoryEntry`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_market_points_history_items(
        &self,
        params: GetMarketPointsHistoryParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<MarketHistoryEntry, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/market/pointshistory", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<MarketHistoryEntry>())
    }
    #[doc = "Get points market listings (`GET /market/pointsmarket`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_market_points(
        &self,
        params: GetMarketPointsParams,
        options: ExecutionOptions,
    ) -> Result<PointsMarketResponse, SdkError> {
        let plan = request_plan("/market/pointsmarket", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get current server time (`GET /market/timestamp`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_market_timestamp(
        &self,
        params: GetMarketTimestampParams,
        options: ExecutionOptions,
    ) -> Result<TimestampResponse, SdkError> {
        let plan = request_plan("/market/timestamp", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get specific item auction house listings (`GET /market/{id}/auctionhouse`).\n\n<b>Globally cached selection (15 minutes, ongoing listings only).</b><br><br>Requires public access key. <br>Ongoing listings are cached and delayed; auctionhouse_timestamp and auctionhouse_delay are returned only for the ongoing category. <br>Listings are sorted by their end time: complete listings descending by default, ongoing listings ascending by default.\n\nUpstream stability: Stable."]
    pub async fn get_market_auction_house_item(
        &self,
        params: GetMarketAuctionHouseItemParams,
        options: ExecutionOptions,
    ) -> Result<AuctionHouseResponse, SdkError> {
        let plan = request_plan("/market/{id}/auctionhouse", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /market/{id}/auctionhouse` following `_metadata.links`; each page decodes into [`AuctionHouseResponse`]."]
    pub fn get_market_auction_house_item_pages(
        &self,
        params: GetMarketAuctionHouseItemParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, AuctionHouseResponse>, SdkError> {
        let plan = request_plan("/market/{id}/auctionhouse", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /market/{id}/auctionhouse` pages: yields every [`AuctionHouseListing`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_market_auction_house_item_items(
        &self,
        params: GetMarketAuctionHouseItemParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<AuctionHouseListing, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/market/{id}/auctionhouse", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<AuctionHouseListing>())
    }
    #[doc = "Get specific item auction house listings (`GET /market/{id}/auctionhouselisting`).\n\n<b>Globally cached selection (15 minutes, ongoing listings only).</b><br><br>Requires public access key. <br>Ongoing listings are returned from the cached and delayed ongoing listings.\n\nUpstream stability: Stable."]
    pub async fn get_market_auction_house_listing(
        &self,
        params: GetMarketAuctionHouseListingParams,
        options: ExecutionOptions,
    ) -> Result<AuctionHouseListingResponse, SdkError> {
        let plan = request_plan("/market/{id}/auctionhouselisting", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get item specialized bazaar directory (`GET /market/{id}/bazaar`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_market_bazaar_item(
        &self,
        params: GetMarketBazaarItemParams,
        options: ExecutionOptions,
    ) -> Result<BazaarResponseSpecialized, SdkError> {
        let plan = request_plan("/market/{id}/bazaar", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get item price and circulation history (`GET /market/{id}/itemhistory`).\n\nRequires public access key. <br>Returns the daily average sale price and circulation of an item, one entry per day, as used for the item value and circulation graphs.\n\nUpstream stability: Unstable."]
    pub async fn get_market_item_history(
        &self,
        params: GetMarketItemHistoryParams,
        options: ExecutionOptions,
    ) -> Result<MarketItemHistoryResponse, SdkError> {
        let plan = request_plan("/market/{id}/itemhistory", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /market/{id}/itemhistory` following `_metadata.links`; each page decodes into [`MarketItemHistoryResponse`]."]
    pub fn get_market_item_history_pages(
        &self,
        params: GetMarketItemHistoryParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, MarketItemHistoryResponse>, SdkError> {
        let plan = request_plan("/market/{id}/itemhistory", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /market/{id}/itemhistory` pages: yields every [`MarketHistoryEntry`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_market_item_history_items(
        &self,
        params: GetMarketItemHistoryParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<MarketHistoryEntry, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/market/{id}/itemhistory", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<MarketHistoryEntry>())
    }
    #[doc = "Get item market listings (`GET /market/{id}/itemmarket`).\n\n<b>Globally cached selection (1 hour).</b><br><br>Requires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_market_item_market_item(
        &self,
        params: GetMarketItemMarketItemParams,
        options: ExecutionOptions,
    ) -> Result<MarketItemMarketResponse, SdkError> {
        let plan = request_plan("/market/{id}/itemmarket", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /market/{id}/itemmarket` following `_metadata.links`; each page decodes into [`MarketItemMarketResponse`]."]
    pub fn get_market_item_market_item_pages(
        &self,
        params: GetMarketItemMarketItemParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, MarketItemMarketResponse>, SdkError> {
        let plan = request_plan("/market/{id}/itemmarket", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /market/{id}/itemmarket` pages: yields every [`ItemMarketListingsItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_market_item_market_item_items(
        &self,
        params: GetMarketItemMarketItemParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ItemMarketListingsItem, ClientError>> + 'a, SdkError>
    {
        let plan = request_plan("/market/{id}/itemmarket", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ItemMarketListingsItem>())
    }
    #[doc = "Get properties market listings (`GET /market/{propertyTypeId}/properties`).\n\n<b>Globally cached selection (1 hour).</b><br><br>Requires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_market_properties(
        &self,
        params: GetMarketPropertiesParams,
        options: ExecutionOptions,
    ) -> Result<MarketPropertiesResponse, SdkError> {
        let plan = request_plan(
            "/market/{propertyTypeId}/properties",
            &["propertyTypeId"],
            &params,
        )?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /market/{propertyTypeId}/properties` following `_metadata.links`; each page decodes into [`MarketPropertiesResponse`]."]
    pub fn get_market_properties_pages(
        &self,
        params: GetMarketPropertiesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, MarketPropertiesResponse>, SdkError> {
        let plan = request_plan(
            "/market/{propertyTypeId}/properties",
            &["propertyTypeId"],
            &params,
        )?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /market/{propertyTypeId}/properties` pages: yields every [`MarketPropertyDetailsListingsItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_market_properties_items(
        &self,
        params: GetMarketPropertiesParams,
        options: PageOptions,
    ) -> Result<
        impl Stream<Item = Result<MarketPropertyDetailsListingsItem, ClientError>> + 'a,
        SdkError,
    > {
        let plan = request_plan(
            "/market/{propertyTypeId}/properties",
            &["propertyTypeId"],
            &params,
        )?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<MarketPropertyDetailsListingsItem>())
    }
    #[doc = "Get properties rental listings (`GET /market/{propertyTypeId}/rentals`).\n\n<b>Globally cached selection (1 hour).</b><br><br>Requires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_market_properties_rental(
        &self,
        params: GetMarketPropertiesRentalParams,
        options: ExecutionOptions,
    ) -> Result<MarketRentalsResponse, SdkError> {
        let plan = request_plan(
            "/market/{propertyTypeId}/rentals",
            &["propertyTypeId"],
            &params,
        )?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /market/{propertyTypeId}/rentals` following `_metadata.links`; each page decodes into [`MarketRentalsResponse`]."]
    pub fn get_market_properties_rental_pages(
        &self,
        params: GetMarketPropertiesRentalParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, MarketRentalsResponse>, SdkError> {
        let plan = request_plan(
            "/market/{propertyTypeId}/rentals",
            &["propertyTypeId"],
            &params,
        )?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /market/{propertyTypeId}/rentals` pages: yields every [`MarketRentalDetailsListingsItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_market_properties_rental_items(
        &self,
        params: GetMarketPropertiesRentalParams,
        options: PageOptions,
    ) -> Result<
        impl Stream<Item = Result<MarketRentalDetailsListingsItem, ClientError>> + 'a,
        SdkError,
    > {
        let plan = request_plan(
            "/market/{propertyTypeId}/rentals",
            &["propertyTypeId"],
            &params,
        )?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<MarketRentalDetailsListingsItem>())
    }
    #[doc = "Get any property selection (`GET /property`).\n\nRequires public access key. <br>Choose one or more selections (comma separated).\n\nUpstream stability: Stable."]
    pub async fn get_property_generic(
        &self,
        params: GetPropertyGenericParams,
        options: ExecutionOptions,
    ) -> Result<GetPropertyGenericResponse, SdkError> {
        let plan = request_plan("/property", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all available property selections (`GET /property/lookup`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_property_lookup(
        &self,
        params: GetPropertyLookupParams,
        options: ExecutionOptions,
    ) -> Result<PropertyLookupResponse, SdkError> {
        let plan = request_plan("/property/lookup", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get current server time (`GET /property/timestamp`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_property_timestamp(
        &self,
        params: GetPropertyTimestampParams,
        options: ExecutionOptions,
    ) -> Result<TimestampResponse, SdkError> {
        let plan = request_plan("/property/timestamp", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a specific property (`GET /property/{id}/property`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_property(
        &self,
        params: GetPropertyParams,
        options: ExecutionOptions,
    ) -> Result<PropertyPropertyResponse, SdkError> {
        let plan = request_plan("/property/{id}/property", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get any Racing selection (`GET /racing`).\n\nRequires public access key. <br>Choose one or more selections (comma separated).\n\nUpstream stability: Stable."]
    pub async fn get_racing_generic(
        &self,
        params: GetRacingGenericParams,
        options: ExecutionOptions,
    ) -> Result<GetRacingGenericResponse, SdkError> {
        let plan = request_plan("/racing", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /racing` following `_metadata.links`; each page decodes into [`GetRacingGenericResponse`]."]
    pub fn get_racing_generic_pages(
        &self,
        params: GetRacingGenericParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, GetRacingGenericResponse>, SdkError> {
        let plan = request_plan("/racing", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Get cars and their racing stats (`GET /racing/cars`).\n\nRequires public access key. <br>Returns the stat details about racing cars.\n\nUpstream stability: Stable."]
    pub async fn get_racing_cars(
        &self,
        params: GetRacingCarsParams,
        options: ExecutionOptions,
    ) -> Result<RacingCarsResponse, SdkError> {
        let plan = request_plan("/racing/cars", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all possible car upgrades (`GET /racing/carupgrades`).\n\nRequires public access key. <br>Returns the details about all possible car upgrades.\n\nUpstream stability: Stable."]
    pub async fn get_racing_car_upgrades(
        &self,
        params: GetRacingCarUpgradesParams,
        options: ExecutionOptions,
    ) -> Result<RacingCarUpgradesResponse, SdkError> {
        let plan = request_plan("/racing/carupgrades", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all available racing selections (`GET /racing/lookup`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_racing_lookup(
        &self,
        params: GetRacingLookupParams,
        options: ExecutionOptions,
    ) -> Result<RacingLookupResponse, SdkError> {
        let plan = request_plan("/racing/lookup", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get races (`GET /racing/races`).\n\nRequires public access key. <br>Returns a list of races, ordered by race start timestamp. <br>Official races are only listed once they have started. <br>The 'available' category returns only custom races which have not started yet and can still be joined; 'from' and 'to' are ignored for this category.\n\nUpstream stability: Stable."]
    pub async fn get_racing_races(
        &self,
        params: GetRacingRacesParams,
        options: ExecutionOptions,
    ) -> Result<RacingRacesResponse, SdkError> {
        let plan = request_plan("/racing/races", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /racing/races` following `_metadata.links`; each page decodes into [`RacingRacesResponse`]."]
    pub fn get_racing_races_pages(
        &self,
        params: GetRacingRacesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, RacingRacesResponse>, SdkError> {
        let plan = request_plan("/racing/races", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /racing/races` pages: yields every [`Race`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_racing_races_items(
        &self,
        params: GetRacingRacesParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<Race, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/racing/races", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<Race>())
    }
    #[doc = "Get current server time (`GET /racing/timestamp`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_racing_timestamp(
        &self,
        params: GetRacingTimestampParams,
        options: ExecutionOptions,
    ) -> Result<TimestampResponse, SdkError> {
        let plan = request_plan("/racing/timestamp", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get race tracks and descriptions (`GET /racing/tracks`).\n\nRequires public access key. <br>Returns the details about racing tracks.\n\nUpstream stability: Stable."]
    pub async fn get_racing_tracks(
        &self,
        params: GetRacingTracksParams,
        options: ExecutionOptions,
    ) -> Result<RacingTracksResponse, SdkError> {
        let plan = request_plan("/racing/tracks", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get specific race details (`GET /racing/{raceId}/race`).\n\nRequires public access key. <br>Returns the details of a race.\n\nUpstream stability: Stable."]
    pub async fn get_racing_race_details(
        &self,
        params: GetRacingRaceDetailsParams,
        options: ExecutionOptions,
    ) -> Result<RacingRaceDetailsResponse, SdkError> {
        let plan = request_plan("/racing/{raceId}/race", &["raceId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get track records (`GET /racing/{trackId}/records`).\n\nRequires public access key. <br>Returns a list of 5 best lap records for the chosen track and car class.\n\nUpstream stability: Stable."]
    pub async fn get_racing_track_records(
        &self,
        params: GetRacingTrackRecordsParams,
        options: ExecutionOptions,
    ) -> Result<RacingTrackRecordsResponse, SdkError> {
        let plan = request_plan("/racing/{trackId}/records", &["trackId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get any Torn selection (`GET /torn`).\n\nRequires public access key. <br> Choose one or more selections (comma separated).\n\nUpstream stability: Stable."]
    pub async fn get_torn_generic(
        &self,
        params: GetTornGenericParams,
        options: ExecutionOptions,
    ) -> Result<GetTornGenericResponse, SdkError> {
        let plan = request_plan("/torn", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /torn` following `_metadata.links`; each page decodes into [`GetTornGenericResponse`]."]
    pub fn get_torn_generic_pages(
        &self,
        params: GetTornGenericParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, GetTornGenericResponse>, SdkError> {
        let plan = request_plan("/torn", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Get attack log details (`GET /torn/attacklog`).\n\nRequires public key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_attack_log(
        &self,
        params: GetTornAttackLogParams,
        options: ExecutionOptions,
    ) -> Result<AttackLogResponse, SdkError> {
        let plan = request_plan("/torn/attacklog", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /torn/attacklog` following `_metadata.links`; each page decodes into [`AttackLogResponse`]."]
    pub fn get_torn_attack_log_pages(
        &self,
        params: GetTornAttackLogParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, AttackLogResponse>, SdkError> {
        let plan = request_plan("/torn/attacklog", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /torn/attacklog` pages: yields every [`AttackLog`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_torn_attack_log_items(
        &self,
        params: GetTornAttackLogParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<AttackLog, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/torn/attacklog", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<AttackLog>())
    }
    #[doc = "Get current bank rates (`GET /torn/bank`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_bank(
        &self,
        params: GetTornBankParams,
        options: ExecutionOptions,
    ) -> Result<TornBankResponse, SdkError> {
        let plan = request_plan("/torn/bank", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get bounties (`GET /torn/bounties`).\n\n<b>Globally cached selection (5 minutes).</b><br><br>Requires public key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_bounties(
        &self,
        params: GetTornBountiesParams,
        options: ExecutionOptions,
    ) -> Result<TornBountiesResponse, SdkError> {
        let plan = request_plan("/torn/bounties", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /torn/bounties` following `_metadata.links`; each page decodes into [`TornBountiesResponse`]."]
    pub fn get_torn_bounties_pages(
        &self,
        params: GetTornBountiesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, TornBountiesResponse>, SdkError> {
        let plan = request_plan("/torn/bounties", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /torn/bounties` pages: yields every [`Bounty`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_torn_bounties_items(
        &self,
        params: GetTornBountiesParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<Bounty, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/torn/bounties", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<Bounty>())
    }
    #[doc = "Get calendar information (`GET /torn/calendar`).\n\nRequires public access key. <br> Get the details about competitions & events in the running year.\n\nUpstream stability: Stable."]
    pub async fn get_torn_calendar(
        &self,
        params: GetTornCalendarParams,
        options: ExecutionOptions,
    ) -> Result<TornCalendarResponse, SdkError> {
        let plan = request_plan("/torn/calendar", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get casino playing cards (`GET /torn/cards`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_cards(
        &self,
        params: GetTornCardsParams,
        options: ExecutionOptions,
    ) -> Result<TornCardsResponse, SdkError> {
        let plan = request_plan("/torn/cards", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get city shops stock information (`GET /torn/cityshops`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_city_shops(
        &self,
        params: GetTornCityShopsParams,
        options: ExecutionOptions,
    ) -> Result<TornCityShopsResponse, SdkError> {
        let plan = request_plan("/torn/cityshops", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all companies details (`GET /torn/companies`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_companies(
        &self,
        params: GetTornCompaniesParams,
        options: ExecutionOptions,
    ) -> Result<TornCompaniesResponse, SdkError> {
        let plan = request_plan("/torn/companies", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get crimes information (`GET /torn/crimes`).\n\nRequires public access key. <br> Return the details about released crimes.\n\nUpstream stability: Stable."]
    pub async fn get_torn_crimes(
        &self,
        params: GetTornCrimesParams,
        options: ExecutionOptions,
    ) -> Result<TornCrimesResponse, SdkError> {
        let plan = request_plan("/torn/crimes", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get education information (`GET /torn/education`).\n\nRequires public access key.<br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_education(
        &self,
        params: GetTornEducationParams,
        options: ExecutionOptions,
    ) -> Result<TornEducationResponse, SdkError> {
        let plan = request_plan("/torn/education", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get current standings for all elimination teams (`GET /torn/elimination`).\n\nRequires public key.\n\nUpstream stability: Unstable."]
    pub async fn get_torn_elimination(
        &self,
        params: GetTornEliminationParams,
        options: ExecutionOptions,
    ) -> Result<TornEliminationTeamsResponse, SdkError> {
        let plan = request_plan("/torn/elimination", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get faction hall of fame positions for a specific category (`GET /torn/factionhof`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_torn_faction_ho_f(
        &self,
        params: GetTornFactionHoFParams,
        options: ExecutionOptions,
    ) -> Result<TornFactionHofResponse, SdkError> {
        let plan = request_plan("/torn/factionhof", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /torn/factionhof` following `_metadata.links`; each page decodes into [`TornFactionHofResponse`]."]
    pub fn get_torn_faction_ho_f_pages(
        &self,
        params: GetTornFactionHoFParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, TornFactionHofResponse>, SdkError> {
        let plan = request_plan("/torn/factionhof", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /torn/factionhof` pages: yields every [`TornFactionHof`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_torn_faction_ho_f_items(
        &self,
        params: GetTornFactionHoFParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<TornFactionHof, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/torn/factionhof", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<TornFactionHof>())
    }
    #[doc = "Get full faction tree (`GET /torn/factiontree`).\n\nRequires public access key. <br> \n\nUpstream stability: Stable."]
    pub async fn get_torn_faction_tree(
        &self,
        params: GetTornFactionTreeParams,
        options: ExecutionOptions,
    ) -> Result<TornFactionTreeResponse, SdkError> {
        let plan = request_plan("/torn/factiontree", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all gyms (`GET /torn/gyms`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_gyms(
        &self,
        params: GetTornGymsParams,
        options: ExecutionOptions,
    ) -> Result<TornGymsResponse, SdkError> {
        let plan = request_plan("/torn/gyms", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get Halloween basket upgrades (`GET /torn/halloween`).\n\nRequires public access key. <br>Returns the list of available Halloween basket upgrades with their benefits, treats cost and unlock requirement.\n\nUpstream stability: Stable."]
    pub async fn get_torn_halloween(
        &self,
        params: GetTornHalloweenParams,
        options: ExecutionOptions,
    ) -> Result<TornHalloweenResponse, SdkError> {
        let plan = request_plan("/torn/halloween", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get news ticker headlines (`GET /torn/headlines`).\n\nRequires public access key. <br>Returns the headlines currently shown in the news ticker. 'importance' is 'urgent' for headlines marked as announcements.\n\nUpstream stability: Unstable."]
    pub async fn get_torn_headlines(
        &self,
        params: GetTornHeadlinesParams,
        options: ExecutionOptions,
    ) -> Result<TornHeadlinesResponse, SdkError> {
        let plan = request_plan("/torn/headlines", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get player hall of fame positions for a specific category (`GET /torn/hof`).\n\nRequires public key.\n\nUpstream stability: Stable."]
    pub async fn get_torn_ho_f(
        &self,
        params: GetTornHoFParams,
        options: ExecutionOptions,
    ) -> Result<TornHofResponse, SdkError> {
        let plan = request_plan("/torn/hof", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /torn/hof` following `_metadata.links`; each page decodes into [`TornHofResponse`]."]
    pub fn get_torn_ho_f_pages(
        &self,
        params: GetTornHoFParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, TornHofResponse>, SdkError> {
        let plan = request_plan("/torn/hof", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /torn/hof` pages: yields every [`TornHof`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_torn_ho_f_items(
        &self,
        params: GetTornHoFParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<TornHof, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/torn/hof", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<TornHof>())
    }
    #[doc = "Get all honors (`GET /torn/honors`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_honors(
        &self,
        params: GetTornHonorsParams,
        options: ExecutionOptions,
    ) -> Result<TornHonorsResponse, SdkError> {
        let plan = request_plan("/torn/honors", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get information about ammo (`GET /torn/itemammo`).\n\nRequires public key.\n\nUpstream stability: Stable."]
    pub async fn get_torn_item_ammo(
        &self,
        params: GetTornItemAmmoParams,
        options: ExecutionOptions,
    ) -> Result<TornItemAmmoResponse, SdkError> {
        let plan = request_plan("/torn/itemammo", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get information about weapon and armor bonuses (`GET /torn/itembonuses`).\n\nRequires public key.<br>For weapon bonuses, 'items' lists the weapons a bonus can appear on: the weapons that can be generated with it as a random bonus, and the weapons that always have it.<br>For armor bonuses, 'items' lists the armor pieces that have the bonus.\n\nUpstream stability: Unstable."]
    pub async fn get_torn_item_bonuses(
        &self,
        params: GetTornItemBonusesParams,
        options: ExecutionOptions,
    ) -> Result<TornItemBonusesResponse, SdkError> {
        let plan = request_plan("/torn/itembonuses", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get information about weapon upgrades (`GET /torn/itemmods`).\n\nRequires public key.\n\nUpstream stability: Stable."]
    pub async fn get_torn_item_mods(
        &self,
        params: GetTornItemModsParams,
        options: ExecutionOptions,
    ) -> Result<TornItemModsResponse, SdkError> {
        let plan = request_plan("/torn/itemmods", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get information about items (`GET /torn/items`).\n\nRequires public key.<br>Default category is 'All'.<br>Details are not populated when requesting the category 'All'.\n\nUpstream stability: Stable."]
    pub async fn get_torn_items(
        &self,
        params: GetTornItemsParams,
        options: ExecutionOptions,
    ) -> Result<TornItemsResponse, SdkError> {
        let plan = request_plan("/torn/items", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get available log categories (`GET /torn/logcategories`).\n\nRequires public key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_log_categories(
        &self,
        params: GetTornLogCategoriesParams,
        options: ExecutionOptions,
    ) -> Result<TornLogCategoriesResponse, SdkError> {
        let plan = request_plan("/torn/logcategories", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all available log ids (`GET /torn/logtypes`).\n\nRequires public key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_log_types(
        &self,
        params: GetTornLogTypesParams,
        options: ExecutionOptions,
    ) -> Result<TornLogTypesResponse, SdkError> {
        let plan = request_plan("/torn/logtypes", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all available torn selections (`GET /torn/lookup`).\n\nRequires public key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_lookup(
        &self,
        params: GetTornLookupParams,
        options: ExecutionOptions,
    ) -> Result<TornLookupResponse, SdkError> {
        let plan = request_plan("/torn/lookup", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all medals (`GET /torn/medals`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_medals(
        &self,
        params: GetTornMedalsParams,
        options: ExecutionOptions,
    ) -> Result<TornMedalsResponse, SdkError> {
        let plan = request_plan("/torn/medals", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all merits (`GET /torn/merits`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_merits(
        &self,
        params: GetTornMeritsParams,
        options: ExecutionOptions,
    ) -> Result<TornMeritsResponse, SdkError> {
        let plan = request_plan("/torn/merits", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all museum sets (`GET /torn/museum`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_museum(
        &self,
        params: GetTornMuseumParams,
        options: ExecutionOptions,
    ) -> Result<TornMuseumResponse, SdkError> {
        let plan = request_plan("/torn/museum", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get organized crimes information (`GET /torn/organizedcrimes`).\n\nRequires public access key. <br> Return the details about released faction organized crimes.\n\nUpstream stability: Stable."]
    pub async fn get_torn_organized_crimes(
        &self,
        params: GetTornOrganizedCrimesParams,
        options: ExecutionOptions,
    ) -> Result<TornOrganizedCrimeResponse, SdkError> {
        let plan = request_plan("/torn/organizedcrimes", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get active poker tables (`GET /torn/pokertables`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_poker_tables(
        &self,
        params: GetTornPokerTablesParams,
        options: ExecutionOptions,
    ) -> Result<TornPokerTablesResponse, SdkError> {
        let plan = request_plan("/torn/pokertables", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get properties details (`GET /torn/properties`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_properties(
        &self,
        params: GetTornPropertiesParams,
        options: ExecutionOptions,
    ) -> Result<TornProperties, SdkError> {
        let plan = request_plan("/torn/properties", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all ranked war modes and rules (`GET /torn/rankedwartemplates`).\n\nRequires public access key. <br>Lists every mode and special rule a ranked war can have. The names match the 'mode' and 'rules' values of the 'template' object returned by the faction ranked war selections.\n\nUpstream stability: Unstable."]
    pub async fn get_torn_ranked_war_templates(
        &self,
        params: GetTornRankedWarTemplatesParams,
        options: ExecutionOptions,
    ) -> Result<TornRankedWarTemplatesResponse, SdkError> {
        let plan = request_plan("/torn/rankedwartemplates", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get rock paper scissors competition stats (`GET /torn/rockpaperscissors`).\n\nRequires public key.\n\nUpstream stability: Stable."]
    pub async fn get_torn_rps(
        &self,
        params: GetTornRpsParams,
        options: ExecutionOptions,
    ) -> Result<TornRockPaperScissorsResponse, SdkError> {
        let plan = request_plan("/torn/rockpaperscissors", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get search for cash crime statuses (`GET /torn/searchforcash`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_search_for_cash(
        &self,
        params: GetTornSearchForCashParams,
        options: ExecutionOptions,
    ) -> Result<TornSearchForCashResponse, SdkError> {
        let plan = request_plan("/torn/searchforcash", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get shoplifting crime statuses (`GET /torn/shoplifting`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_shoplifting(
        &self,
        params: GetTornShopliftingParams,
        options: ExecutionOptions,
    ) -> Result<TornShopliftingResponse, SdkError> {
        let plan = request_plan("/torn/shoplifting", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get daily city stats (`GET /torn/stats`).\n\nRequires public key.\n\nUpstream stability: Stable."]
    pub async fn get_torn_city_stats(
        &self,
        params: GetTornCityStatsParams,
        options: ExecutionOptions,
    ) -> Result<TornCityStatsResponse, SdkError> {
        let plan = request_plan("/torn/stats", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get all stocks (`GET /torn/stocks`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_stocks(
        &self,
        params: GetTornStocksParams,
        options: ExecutionOptions,
    ) -> Result<TornStocksResponse, SdkError> {
        let plan = request_plan("/torn/stocks", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get territory details (`GET /torn/territory`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_territory(
        &self,
        params: GetTornTerritoryParams,
        options: ExecutionOptions,
    ) -> Result<TornTerritoriesResponse, SdkError> {
        let plan = request_plan("/torn/territory", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /torn/territory` following `_metadata.links`; each page decodes into [`TornTerritoriesResponse`]."]
    pub fn get_torn_territory_pages(
        &self,
        params: GetTornTerritoryParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, TornTerritoriesResponse>, SdkError> {
        let plan = request_plan("/torn/territory", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /torn/territory` pages: yields every [`TornTerritory`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_torn_territory_items(
        &self,
        params: GetTornTerritoryParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<TornTerritory, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/torn/territory", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<TornTerritory>())
    }
    #[doc = "Get current server time (`GET /torn/timestamp`).\n\nRequires public key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_timestamp(
        &self,
        params: GetTornTimestampParams,
        options: ExecutionOptions,
    ) -> Result<TimestampResponse, SdkError> {
        let plan = request_plan("/torn/timestamp", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get Subcrimes information (`GET /torn/{crimeId}/subcrimes`).\n\nRequires public access key. <br> Return the details about possible actions for a specific crime.\n\nUpstream stability: Stable."]
    pub async fn get_torn_subcrimes(
        &self,
        params: GetTornSubcrimesParams,
        options: ExecutionOptions,
    ) -> Result<TornSubcrimesResponse, SdkError> {
        let plan = request_plan("/torn/{crimeId}/subcrimes", &["crimeId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get specific honors (`GET /torn/{ids}/honors`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_honors_specific(
        &self,
        params: GetTornHonorsSpecificParams,
        options: ExecutionOptions,
    ) -> Result<TornHonorsResponse, SdkError> {
        let plan = request_plan("/torn/{ids}/honors", &["ids"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get information about specific weapon and armor bonuses (`GET /torn/{ids}/itembonuses`).\n\nRequires public key.<br>For weapon bonuses, 'items' lists the weapons a bonus can appear on: the weapons that can be generated with it as a random bonus, and the weapons that always have it.<br>For armor bonuses, 'items' lists the armor pieces that have the bonus.\n\nUpstream stability: Unstable."]
    pub async fn get_torn_item_bonuses_specific(
        &self,
        params: GetTornItemBonusesSpecificParams,
        options: ExecutionOptions,
    ) -> Result<TornItemBonusesResponse, SdkError> {
        let plan = request_plan("/torn/{ids}/itembonuses", &["ids"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get details for specific item(s) (`GET /torn/{ids}/itemdetails`).\n\nRequires public key.\n\nUpstream stability: Stable."]
    pub async fn get_torn_item_details(
        &self,
        params: GetTornItemDetailsParams,
        options: ExecutionOptions,
    ) -> Result<TornItemDetailsResponse, SdkError> {
        let plan = request_plan("/torn/{ids}/itemdetails", &["ids"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get information about items (`GET /torn/{ids}/items`).\n\nRequires public key.<br>Details are always populated when available.\n\nUpstream stability: Stable."]
    pub async fn get_torn_items_specific(
        &self,
        params: GetTornItemsSpecificParams,
        options: ExecutionOptions,
    ) -> Result<TornItemsResponse, SdkError> {
        let plan = request_plan("/torn/{ids}/items", &["ids"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get specific item(s) stats (`GET /torn/{ids}/itemstats`).\n\nRequires public key.<br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_item_stats(
        &self,
        params: GetTornItemStatsParams,
        options: ExecutionOptions,
    ) -> Result<TornItemStatsResponse, SdkError> {
        let plan = request_plan("/torn/{ids}/itemstats", &["ids"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get specific medals (`GET /torn/{ids}/medals`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_medals_specific(
        &self,
        params: GetTornMedalsSpecificParams,
        options: ExecutionOptions,
    ) -> Result<TornMedalsResponse, SdkError> {
        let plan = request_plan("/torn/{ids}/medals", &["ids"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get players in a specific elimination team (`GET /torn/{id}/eliminationteam`).\n\nRequires public key.\n\nUpstream stability: Unstable."]
    pub async fn get_torn_elimination_team(
        &self,
        params: GetTornEliminationTeamParams,
        options: ExecutionOptions,
    ) -> Result<TornEliminationTeamPlayersResponse, SdkError> {
        let plan = request_plan("/torn/{id}/eliminationteam", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /torn/{id}/eliminationteam` following `_metadata.links`; each page decodes into [`TornEliminationTeamPlayersResponse`]."]
    pub fn get_torn_elimination_team_pages(
        &self,
        params: GetTornEliminationTeamParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, TornEliminationTeamPlayersResponse>, SdkError> {
        let plan = request_plan("/torn/{id}/eliminationteam", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /torn/{id}/eliminationteam` pages: yields every [`TornEliminationTeamPlayer`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_torn_elimination_team_items(
        &self,
        params: GetTornEliminationTeamParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<TornEliminationTeamPlayer, ClientError>> + 'a, SdkError>
    {
        let plan = request_plan("/torn/{id}/eliminationteam", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<TornEliminationTeamPlayer>())
    }
    #[doc = "Get available log ids for a specific log category (`GET /torn/{logCategoryId}/logtypes`).\n\nRequires public key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_log_types_specific(
        &self,
        params: GetTornLogTypesSpecificParams,
        options: ExecutionOptions,
    ) -> Result<TornLogTypesResponse, SdkError> {
        let plan = request_plan(
            "/torn/{logCategoryId}/logtypes",
            &["logCategoryId"],
            &params,
        )?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get stock information for a specific shop (`GET /torn/{shopId}/cityshops`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_city_shop_specific(
        &self,
        params: GetTornCityShopSpecificParams,
        options: ExecutionOptions,
    ) -> Result<TornCityShopsResponse, SdkError> {
        let plan = request_plan("/torn/{shopId}/cityshops", &["shopId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get specific stock with chart history (`GET /torn/{stockId}/stocks`).\n\nRequires public access key. <br>The 'cat' parameter selects the period of 'chart.history', which is the last hour by default.\n\nUpstream stability: Stable."]
    pub async fn get_specific_torn_stock(
        &self,
        params: GetSpecificTornStockParams,
        options: ExecutionOptions,
    ) -> Result<TornStockDetailedResponse, SdkError> {
        let plan = request_plan("/torn/{stockId}/stocks", &["stockId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get specific company details (`GET /torn/{typeId}/companies`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_torn_companies_specific(
        &self,
        params: GetTornCompaniesSpecificParams,
        options: ExecutionOptions,
    ) -> Result<TornCompaniesResponse, SdkError> {
        let plan = request_plan("/torn/{typeId}/companies", &["typeId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get any User selection (`GET /user`).\n\nKey access level depends on the required selections. <br>Choose one or more selections (comma separated).\n\nUpstream stability: Stable."]
    pub async fn get_user_generic(
        &self,
        params: GetUserGenericParams,
        options: ExecutionOptions,
    ) -> Result<GetUserGenericResponse, SdkError> {
        let plan = request_plan("/user", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user` following `_metadata.links`; each page decodes into [`GetUserGenericResponse`]."]
    pub fn get_user_generic_pages(
        &self,
        params: GetUserGenericParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, GetUserGenericResponse>, SdkError> {
        let plan = request_plan("/user", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Get your ammo information (`GET /user/ammo`).\n\nRequires minimal key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_ammo(
        &self,
        params: GetMyAmmoParams,
        options: ExecutionOptions,
    ) -> Result<UserAmmoResponse, SdkError> {
        let plan = request_plan("/user/ammo", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your detailed attacks (`GET /user/attacks`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_attacks(
        &self,
        params: GetMyAttacksParams,
        options: ExecutionOptions,
    ) -> Result<AttacksResponse, SdkError> {
        let plan = request_plan("/user/attacks", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/attacks` following `_metadata.links`; each page decodes into [`AttacksResponse`]."]
    pub fn get_my_attacks_pages(
        &self,
        params: GetMyAttacksParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, AttacksResponse>, SdkError> {
        let plan = request_plan("/user/attacks", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/attacks` pages: yields every [`Attack`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_attacks_items(
        &self,
        params: GetMyAttacksParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<Attack, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/attacks", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<Attack>())
    }
    #[doc = "Get your simplified attacks (`GET /user/attacksfull`).\n\nRequires limited access key. <br>Returns up to 1,000 rows. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_attacks_simplified(
        &self,
        params: GetMyAttacksSimplifiedParams,
        options: ExecutionOptions,
    ) -> Result<AttacksFullResponse, SdkError> {
        let plan = request_plan("/user/attacksfull", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/attacksfull` following `_metadata.links`; each page decodes into [`AttacksFullResponse`]."]
    pub fn get_my_attacks_simplified_pages(
        &self,
        params: GetMyAttacksSimplifiedParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, AttacksFullResponse>, SdkError> {
        let plan = request_plan("/user/attacksfull", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/attacksfull` pages: yields every [`AttackSimplified`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_attacks_simplified_items(
        &self,
        params: GetMyAttacksSimplifiedParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<AttackSimplified, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/attacksfull", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<AttackSimplified>())
    }
    #[doc = "Get your auction house listings (`GET /user/auctionhouse`).\n\nRequires Limited, Full or Custom key with sensitive data enabled. <br>Returns your item listings ordered by their end time.\n\nUpstream stability: Unstable."]
    pub async fn get_my_auction_house_listings(
        &self,
        params: GetMyAuctionHouseListingsParams,
        options: ExecutionOptions,
    ) -> Result<UserAuctionHouseResponse, SdkError> {
        let plan = request_plan("/user/auctionhouse", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/auctionhouse` following `_metadata.links`; each page decodes into [`UserAuctionHouseResponse`]."]
    pub fn get_my_auction_house_listings_pages(
        &self,
        params: GetMyAuctionHouseListingsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserAuctionHouseResponse>, SdkError> {
        let plan = request_plan("/user/auctionhouse", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/auctionhouse` pages: yields every [`UserAuctionHouseListing`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_auction_house_listings_items(
        &self,
        params: GetMyAuctionHouseListingsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserAuctionHouseListing, ClientError>> + 'a, SdkError>
    {
        let plan = request_plan("/user/auctionhouse", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserAuctionHouseListing>())
    }
    #[doc = "Get your bars information (`GET /user/bars`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_bars(
        &self,
        params: GetMyBarsParams,
        options: ExecutionOptions,
    ) -> Result<UserBarsResponse, SdkError> {
        let plan = request_plan("/user/bars", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your basic profile information (`GET /user/basic`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_basic_information(
        &self,
        params: GetMyBasicInformationParams,
        options: ExecutionOptions,
    ) -> Result<UserBasicResponse, SdkError> {
        let plan = request_plan("/user/basic", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your battlestats (`GET /user/battlestats`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_battlestats(
        &self,
        params: GetMyBattlestatsParams,
        options: ExecutionOptions,
    ) -> Result<UserBattleStatsResponse, SdkError> {
        let plan = request_plan("/user/battlestats", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your bazaar (`GET /user/bazaar`).\n\nRequires Limited, Full or Custom key with sensitive data enabled. <br>Item details are included only for the Primary, Secondary, Melee and Defensive categories. <br>The All category returns every item unless a limit is given. <br>Identical items are grouped into one row with their uids listed; limit and offset count individual items.\n\nUpstream stability: Unstable."]
    pub async fn get_my_bazaar(
        &self,
        params: GetMyBazaarParams,
        options: ExecutionOptions,
    ) -> Result<UserBazaarResponse, SdkError> {
        let plan = request_plan("/user/bazaar", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/bazaar` following `_metadata.links`; each page decodes into [`UserBazaarResponse`]."]
    pub fn get_my_bazaar_pages(
        &self,
        params: GetMyBazaarParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserBazaarResponse>, SdkError> {
        let plan = request_plan("/user/bazaar", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/bazaar` pages: yields every [`UserBazaarItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_bazaar_items(
        &self,
        params: GetMyBazaarParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserBazaarItem, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/bazaar", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserBazaarItem>())
    }
    #[doc = "Get your blood type and compatible blood bags (`GET /user/bloodtype`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Unstable."]
    pub async fn get_my_blood_type(
        &self,
        params: GetMyBloodTypeParams,
        options: ExecutionOptions,
    ) -> Result<UserBloodTypeResponse, SdkError> {
        let plan = request_plan("/user/bloodtype", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get bounties placed on you (`GET /user/bounties`).\n\n<b>Globally cached selection (5 minutes).</b><br><br>Requires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_bounties(
        &self,
        params: GetMyBountiesParams,
        options: ExecutionOptions,
    ) -> Result<UserBountiesResponse, SdkError> {
        let plan = request_plan("/user/bounties", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your calendar events start time (`GET /user/calendar`).\n\nRequires minimal access key. <br>Only available to yourself.\n\nUpstream stability: Stable."]
    pub async fn get_my_calendar_time(
        &self,
        params: GetMyCalendarTimeParams,
        options: ExecutionOptions,
    ) -> Result<UserCalendarResponse, SdkError> {
        let plan = request_plan("/user/calendar", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your casino streak & tokens (`GET /user/casino`).\n\nRequires limited access key. <br>Only available to yourself.\n\nUpstream stability: Stable."]
    pub async fn get_my_casino_streak(
        &self,
        params: GetMyCasinoStreakParams,
        options: ExecutionOptions,
    ) -> Result<UserCasinoResponse, SdkError> {
        let plan = request_plan("/user/casino", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your competition information (`GET /user/competition`).\n\nRequires public access key.\n\nUpstream stability: Stable."]
    pub async fn get_my_competition_info(
        &self,
        params: GetMyCompetitionInfoParams,
        options: ExecutionOptions,
    ) -> Result<UserCompetitionResponse, SdkError> {
        let plan = request_plan("/user/competition", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your cooldowns information (`GET /user/cooldowns`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_cooldowns(
        &self,
        params: GetMyCooldownsParams,
        options: ExecutionOptions,
    ) -> Result<UserCooldownsResponse, SdkError> {
        let plan = request_plan("/user/cooldowns", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your criminal record (`GET /user/criminalrecord`).\n\nRequires public access key. <br>UserCriminalRecordV1 is returned only for players who have not yet migrated to Crimes 2.0.\n\nUpstream stability: Unstable."]
    pub async fn get_my_criminal_record(
        &self,
        params: GetMyCriminalRecordParams,
        options: ExecutionOptions,
    ) -> Result<UserCriminalRecordResponse, SdkError> {
        let plan = request_plan("/user/criminalrecord", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your discord information (`GET /user/discord`).\n\nRequires public key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_discord(
        &self,
        params: GetMyDiscordParams,
        options: ExecutionOptions,
    ) -> Result<UserDiscordResponse, SdkError> {
        let plan = request_plan("/user/discord", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your display case (`GET /user/display`).\n\nRequires public access key. <br>Item details are included only for the Primary, Secondary, Melee and Defensive categories. <br>The All category returns every item unless a limit is given. <br>Identical items are grouped into one row with their uids listed; limit and offset count individual items.\n\nUpstream stability: Unstable."]
    pub async fn get_my_display_case(
        &self,
        params: GetMyDisplayCaseParams,
        options: ExecutionOptions,
    ) -> Result<UserDisplayResponse, SdkError> {
        let plan = request_plan("/user/display", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/display` following `_metadata.links`; each page decodes into [`UserDisplayResponse`]."]
    pub fn get_my_display_case_pages(
        &self,
        params: GetMyDisplayCaseParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserDisplayResponse>, SdkError> {
        let plan = request_plan("/user/display", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/display` pages: yields every [`UserDisplayItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_display_case_items(
        &self,
        params: GetMyDisplayCaseParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserDisplayItem, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/display", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserDisplayItem>())
    }
    #[doc = "Get your education information (`GET /user/education`).\n\nRequires minimal access key. <br>The response contains a list of complete eduactions and of a current education (if any).\n\nUpstream stability: Stable."]
    pub async fn get_my_education(
        &self,
        params: GetMyEducationParams,
        options: ExecutionOptions,
    ) -> Result<UserEducationResponse, SdkError> {
        let plan = request_plan("/user/education", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your enlisted cars (`GET /user/enlistedcars`).\n\nRequires minimal access key. <br>Returns a list of all user enlisted cars.\n\nUpstream stability: Stable."]
    pub async fn get_my_enlisted_cars(
        &self,
        params: GetMyEnlistedCarsParams,
        options: ExecutionOptions,
    ) -> Result<UserEnlistedCarsResponse, SdkError> {
        let plan = request_plan("/user/enlistedcars", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your equipment & clothing (`GET /user/equipment`).\n\nRequires minimal access key.\n\nUpstream stability: Stable."]
    pub async fn get_my_equipment(
        &self,
        params: GetMyEquipmentParams,
        options: ExecutionOptions,
    ) -> Result<UserEquipmentResponse, SdkError> {
        let plan = request_plan("/user/equipment", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your events (`GET /user/events`).\n\nRequires limited access key. <br> Unfortunately, the 'sort' parameter is not available for this selection.\n\nUpstream stability: Stable."]
    pub async fn get_my_events(
        &self,
        params: GetMyEventsParams,
        options: ExecutionOptions,
    ) -> Result<UserEventsResponse, SdkError> {
        let plan = request_plan("/user/events", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/events` following `_metadata.links`; each page decodes into [`UserEventsResponse`]."]
    pub fn get_my_events_pages(
        &self,
        params: GetMyEventsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserEventsResponse>, SdkError> {
        let plan = request_plan("/user/events", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/events` pages: yields every [`UserEvent`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_events_items(
        &self,
        params: GetMyEventsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserEvent, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/events", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserEvent>())
    }
    #[doc = "Get your faction information (`GET /user/faction`).\n\nRequires public access key.\n\nUpstream stability: Stable."]
    pub async fn get_my_faction(
        &self,
        params: GetMyFactionParams,
        options: ExecutionOptions,
    ) -> Result<UserFactionResponse, SdkError> {
        let plan = request_plan("/user/faction", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get updates on your threads and posts (`GET /user/forumfeed`).\n\nRequires minimal access key. <br>This selection returns data visible in 'Feed' section on forum page. Feed is sorted by timestamp descending. Only a maximum of 100 rows are returned.\n\nUpstream stability: Stable."]
    pub async fn get_my_forum_feed(
        &self,
        params: GetMyForumFeedParams,
        options: ExecutionOptions,
    ) -> Result<UserForumFeedResponse, SdkError> {
        let plan = request_plan("/user/forumfeed", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get updates on your friends' activity (`GET /user/forumfriends`).\n\nRequires minimal access key. <br>This selection returns data visible in 'Friends' section on forum page. Feed is sorted by timestamp descending. Only a maximum of 100 rows are returned.\n\nUpstream stability: Stable."]
    pub async fn get_my_forum_friends_updates(
        &self,
        params: GetMyForumFriendsUpdatesParams,
        options: ExecutionOptions,
    ) -> Result<UserForumFriendsResponse, SdkError> {
        let plan = request_plan("/user/forumfriends", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your posts (`GET /user/forumposts`).\n\nRequires public access key. <br>Returns 20 posts per page.\n\nUpstream stability: Stable."]
    pub async fn get_my_forum_posts(
        &self,
        params: GetMyForumPostsParams,
        options: ExecutionOptions,
    ) -> Result<UserForumPostsResponse, SdkError> {
        let plan = request_plan("/user/forumposts", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/forumposts` following `_metadata.links`; each page decodes into [`UserForumPostsResponse`]."]
    pub fn get_my_forum_posts_pages(
        &self,
        params: GetMyForumPostsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserForumPostsResponse>, SdkError> {
        let plan = request_plan("/user/forumposts", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/forumposts` pages: yields every [`ForumPost`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_forum_posts_items(
        &self,
        params: GetMyForumPostsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ForumPost, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/forumposts", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ForumPost>())
    }
    #[doc = "Get updates on threads you subscribed to (`GET /user/forumsubscribedthreads`).\n\nRequires minimal access key. <br>This selection returns data visible in 'Subscribed Threads' section on forum page. Threads are sorted in the same way as on site.\n\nUpstream stability: Stable."]
    pub async fn get_my_forum_subscribed_threads(
        &self,
        params: GetMyForumSubscribedThreadsParams,
        options: ExecutionOptions,
    ) -> Result<UserForumSubscribedThreadsResponse, SdkError> {
        let plan = request_plan("/user/forumsubscribedthreads", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your threads (`GET /user/forumthreads`).\n\nRequires public access key. <br>Returns 100 threads per page. The field 'new_posts' is also available, indicating the amount of unread posts with a Minimum API key (or higher).\n\nUpstream stability: Stable."]
    pub async fn get_my_forum_threads(
        &self,
        params: GetMyForumThreadsParams,
        options: ExecutionOptions,
    ) -> Result<UserForumThreadsResponse, SdkError> {
        let plan = request_plan("/user/forumthreads", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/forumthreads` following `_metadata.links`; each page decodes into [`UserForumThreadsResponse`]."]
    pub fn get_my_forum_threads_pages(
        &self,
        params: GetMyForumThreadsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserForumThreadsResponse>, SdkError> {
        let plan = request_plan("/user/forumthreads", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/forumthreads` pages: yields every [`ForumThreadUserExtended`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_forum_threads_items(
        &self,
        params: GetMyForumThreadsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ForumThreadUserExtended, ClientError>> + 'a, SdkError>
    {
        let plan = request_plan("/user/forumthreads", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ForumThreadUserExtended>())
    }
    #[doc = "Get your currently active gym (`GET /user/gym`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_gym(
        &self,
        params: GetMyGymParams,
        options: ExecutionOptions,
    ) -> Result<UserGymResponse, SdkError> {
        let plan = request_plan("/user/gym", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your Halloween treats information (`GET /user/halloween`).\n\nRequires minimal access key. <br>Returns your current and cumulative treats and the IDs of basket upgrades you have unlocked.\n\nUpstream stability: Untable."]
    pub async fn get_my_halloween(
        &self,
        params: GetMyHalloweenParams,
        options: ExecutionOptions,
    ) -> Result<UserHalloweenResponse, SdkError> {
        let plan = request_plan("/user/halloween", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your hall of fame rankings (`GET /user/hof`).\n\nRequires public access key. <br>When requesting selection with Limited, Full or Custom key, battle_stats selection will be populated.\n\nUpstream stability: Stable."]
    pub async fn get_my_ho_f(
        &self,
        params: GetMyHoFParams,
        options: ExecutionOptions,
    ) -> Result<UserHofResponse, SdkError> {
        let plan = request_plan("/user/hof", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your honors (`GET /user/honors`).\n\nRequires minimal access key. <br>By default (category 'all'), only your achieved honors are returned as 'UserHonorsResponse'. <br>When a specific category is requested, all honors of that category are returned as 'UserHonorsDetailedResponse', including the ones you have not achieved yet. <br>The 'latest' category returns your 36 most recently achieved honors.\n\nUpstream stability: Stable."]
    pub async fn get_my_honors(
        &self,
        params: GetMyHonorsParams,
        options: ExecutionOptions,
    ) -> Result<GetMyHonorsResponse, SdkError> {
        let plan = request_plan("/user/honors", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your icons information (`GET /user/icons`).\n\nRequires public access key. <br> When requesting data for yourself with 'Limited' or 'Full' access keys, the response will be of type UserIconPrivate, otherwise UserIconPublic.\n\nUpstream stability: Stable."]
    pub async fn get_my_icons(
        &self,
        params: GetMyIconsParams,
        options: ExecutionOptions,
    ) -> Result<UserIconsResponse, SdkError> {
        let plan = request_plan("/user/icons", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your inventory (`GET /user/inventory`).\n\n<b>Cached selection (15 minutes per category).</b><br><br>Requires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_inventory(
        &self,
        params: GetMyInventoryParams,
        options: ExecutionOptions,
    ) -> Result<UserInventoryResponse, SdkError> {
        let plan = request_plan("/user/inventory", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/inventory` following `_metadata.links`; each page decodes into [`UserInventoryResponse`]."]
    pub fn get_my_inventory_pages(
        &self,
        params: GetMyInventoryParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserInventoryResponse>, SdkError> {
        let plan = request_plan("/user/inventory", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/inventory` pages: yields every [`UserInventoryItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_inventory_items(
        &self,
        params: GetMyInventoryParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserInventoryItem, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/inventory", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserInventoryItem>())
    }
    #[doc = "Get your item market listings (`GET /user/itemmarket`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_item_market_listings(
        &self,
        params: GetMyItemMarketListingsParams,
        options: ExecutionOptions,
    ) -> Result<UserItemMarketResponse, SdkError> {
        let plan = request_plan("/user/itemmarket", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/itemmarket` following `_metadata.links`; each page decodes into [`UserItemMarketResponse`]."]
    pub fn get_my_item_market_listings_pages(
        &self,
        params: GetMyItemMarketListingsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserItemMarketResponse>, SdkError> {
        let plan = request_plan("/user/itemmarket", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/itemmarket` pages: yields every [`UserItemMarketListing`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_item_market_listings_items(
        &self,
        params: GetMyItemMarketListingsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserItemMarketListing, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/itemmarket", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserItemMarketListing>())
    }
    #[doc = "Get your information about available item mods (`GET /user/itemmods`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_item_mods_information(
        &self,
        params: GetMyItemModsInformationParams,
        options: ExecutionOptions,
    ) -> Result<UserItemModsResponse, SdkError> {
        let plan = request_plan("/user/itemmods", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your job information (`GET /user/job`).\n\nRequires public access key.\n\nUpstream stability: Stable."]
    pub async fn get_my_job(
        &self,
        params: GetMyJobParams,
        options: ExecutionOptions,
    ) -> Result<UserJobResponse, SdkError> {
        let plan = request_plan("/user/job", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your jobpoints (`GET /user/jobpoints`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_job_points(
        &self,
        params: GetMyJobPointsParams,
        options: ExecutionOptions,
    ) -> Result<UserJobPointsResponse, SdkError> {
        let plan = request_plan("/user/jobpoints", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your starter job positions (`GET /user/jobranks`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_job_ranks(
        &self,
        params: GetMyJobRanksParams,
        options: ExecutionOptions,
    ) -> Result<UserJobRanksResponse, SdkError> {
        let plan = request_plan("/user/jobranks", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your friends, enemies or targets list (`GET /user/list`).\n\nThis selection is replaced by 'user' -> 'playerlists' and will be removed on 1st of June 2027.<br>Requires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_contacts_list(
        &self,
        params: GetMyContactsListParams,
        options: ExecutionOptions,
    ) -> Result<UserListResponse, SdkError> {
        let plan = request_plan("/user/list", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/list` following `_metadata.links`; each page decodes into [`UserListResponse`]."]
    pub fn get_my_contacts_list_pages(
        &self,
        params: GetMyContactsListParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserListResponse>, SdkError> {
        let plan = request_plan("/user/list", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/list` pages: yields every [`UserList`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_contacts_list_items(
        &self,
        params: GetMyContactsListParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserList, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/list", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserList>())
    }
    #[doc = "Get your logs (`GET /user/log`).\n\nRequires full access key. <br> It's possible to pass a list of log ids or a log category id.<br>This selection is standalone and cannot be used together with other selections.<br><br>Pagination: `from` and `to` are inclusive bounds at one-second resolution. Log timestamps are nanosecond-precise, so to page without gaps or repeats use the `nanostamp` cursor (returned as `_metadata.nanostamp`, sent without `to`); the `prev` link does this automatically.\n\nUpstream stability: Stable."]
    pub async fn get_my_logs(
        &self,
        params: GetMyLogsParams,
        options: ExecutionOptions,
    ) -> Result<UserLogsResponse, SdkError> {
        let plan = request_plan("/user/log", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/log` following `_metadata.links`; each page decodes into [`UserLogsResponse`]."]
    pub fn get_my_logs_pages(
        &self,
        params: GetMyLogsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserLogsResponse>, SdkError> {
        let plan = request_plan("/user/log", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/log` pages: yields every [`UserLog`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_logs_items(
        &self,
        params: GetMyLogsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserLog, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/log", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserLog>())
    }
    #[doc = "Get all available user selections (`GET /user/lookup`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_user_lookup(
        &self,
        params: GetUserLookupParams,
        options: ExecutionOptions,
    ) -> Result<UserLookupResponse, SdkError> {
        let plan = request_plan("/user/lookup", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your medals (`GET /user/medals`).\n\nRequires public access key. <br>By default (category 'all'), only your achieved medals are returned as 'UserMedalsResponse'. <br>When a specific category is requested, all medals of that category are returned as 'UserMedalsDetailedResponse', including the ones you have not achieved yet, with your progress towards them. This requires a minimal access key. <br>The 'latest' category returns your 30 most recently achieved medals.\n\nUpstream stability: Stable."]
    pub async fn get_my_medals(
        &self,
        params: GetMyMedalsParams,
        options: ExecutionOptions,
    ) -> Result<GetMyMedalsResponse, SdkError> {
        let plan = request_plan("/user/medals", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your merits (`GET /user/merits`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_merits(
        &self,
        params: GetMyMeritsParams,
        options: ExecutionOptions,
    ) -> Result<UserMeritsResponse, SdkError> {
        let plan = request_plan("/user/merits", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your messages (`GET /user/messages`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_messages(
        &self,
        params: GetMyMessagesParams,
        options: ExecutionOptions,
    ) -> Result<UserMessagesResponse, SdkError> {
        let plan = request_plan("/user/messages", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/messages` following `_metadata.links`; each page decodes into [`UserMessagesResponse`]."]
    pub fn get_my_messages_pages(
        &self,
        params: GetMyMessagesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserMessagesResponse>, SdkError> {
        let plan = request_plan("/user/messages", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/messages` pages: yields every [`UserMessage`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_messages_items(
        &self,
        params: GetMyMessagesParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserMessage, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/messages", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserMessage>())
    }
    #[doc = "Get your current missions information (`GET /user/missions`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_missions(
        &self,
        params: GetMyMissionsParams,
        options: ExecutionOptions,
    ) -> Result<UserMissionsResponse, SdkError> {
        let plan = request_plan("/user/missions", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your current wealth (`GET /user/money`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_money(
        &self,
        params: GetMyMoneyParams,
        options: ExecutionOptions,
    ) -> Result<UserMoneyResponse, SdkError> {
        let plan = request_plan("/user/money", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your networth (`GET /user/networth`).\n\n<b>Cached selection (15 minutes).</b><br><br>Requires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_networth(
        &self,
        params: GetMyNetworthParams,
        options: ExecutionOptions,
    ) -> Result<UserNetworthResponse, SdkError> {
        let plan = request_plan("/user/networth", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your unseen events (`GET /user/newevents`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_new_events(
        &self,
        params: GetMyNewEventsParams,
        options: ExecutionOptions,
    ) -> Result<UserNewEventsResponse, SdkError> {
        let plan = request_plan("/user/newevents", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your unseen messages (`GET /user/newmessages`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_new_messages(
        &self,
        params: GetMyNewMessagesParams,
        options: ExecutionOptions,
    ) -> Result<UserNewMessagesResponse, SdkError> {
        let plan = request_plan("/user/newmessages", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your notifications (`GET /user/notifications`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_notifications(
        &self,
        params: GetMyNotificationsParams,
        options: ExecutionOptions,
    ) -> Result<UserNotificationsResponse, SdkError> {
        let plan = request_plan("/user/notifications", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your current ongoing organized crime (`GET /user/organizedcrime`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_organized_crime(
        &self,
        params: GetMyOrganizedCrimeParams,
        options: ExecutionOptions,
    ) -> Result<UserOrganizedCrimeResponse, SdkError> {
        let plan = request_plan("/user/organizedcrime", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your available slots for organized crimes with status 'Recruiting' (`GET /user/organizedcrimes`).\n\nRequires minimal access key. <br>Unlike 'faction' -> 'crimes', this selection only shows empty slots, and only for crimes with the 'Recruiting' status.\n\nUpstream stability: Stable."]
    pub async fn get_my_available_organized_crimes(
        &self,
        params: GetMyAvailableOrganizedCrimesParams,
        options: ExecutionOptions,
    ) -> Result<UserOrganizedCrimesResponse, SdkError> {
        let plan = request_plan("/user/organizedcrimes", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your current perks (`GET /user/perks`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_perks(
        &self,
        params: GetMyPerksParams,
        options: ExecutionOptions,
    ) -> Result<UserPerksResponse, SdkError> {
        let plan = request_plan("/user/perks", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your personal stats (`GET /user/personalstats`).\n\nRequires public access key. <br>\n * UserPersonalStatsFull is returned only when this selection is requested with Limited, Full or Custom key access key.\n * UserPersonalStatsFullPublic is returned when the requested category is 'all'.\n * UserPersonalStatsPopular is returned when the requested category is 'popular'. Please try to use UserPersonalStatsPopular over UserPersonalStatsFullPublic wherever possible in order to reduce the server load.\n * Otherwise, UserPersonalStatsCategory is returned for the matched category.\n * Historical stats can be fetched via 'stat' query parameter. It's only possible to pass up to 10 historical stats at once (the rest is trimmed). When requesting historical stats the response will be of type UserPersonalStatsHistoric.\n * Use 'timestamp' query parameter to get historical stats at the certain point in time. It's possible some historical stats didn't exist at the given timestamp, and for such stats you will not receive anything back.\n\nUpstream stability: Stable."]
    pub async fn get_my_personal_stats(
        &self,
        params: GetMyPersonalStatsParams,
        options: ExecutionOptions,
    ) -> Result<UserPersonalStatsResponse, SdkError> {
        let plan = request_plan("/user/personalstats", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your friends, enemies, targets or ignore lists (`GET /user/playerlists`).\n\nRequires limited access key. <br>The 'ignored' category returns the players you ignore, 'ignoredby' the players who ignore you.<br>The 'description' field is only populated for full access keys and custom keys with sensitive data enabled.\n\nUpstream stability: Unstable."]
    pub async fn get_my_player_lists(
        &self,
        params: GetMyPlayerListsParams,
        options: ExecutionOptions,
    ) -> Result<UserPlayerListsResponse, SdkError> {
        let plan = request_plan("/user/playerlists", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/playerlists` following `_metadata.links`; each page decodes into [`UserPlayerListsResponse`]."]
    pub fn get_my_player_lists_pages(
        &self,
        params: GetMyPlayerListsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserPlayerListsResponse>, SdkError> {
        let plan = request_plan("/user/playerlists", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/playerlists` pages: yields every [`UserPlayerList`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_player_lists_items(
        &self,
        params: GetMyPlayerListsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserPlayerList, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/playerlists", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserPlayerList>())
    }
    #[doc = "Get your own profile (`GET /user/profile`).\n\nRequires public access key.\n\nUpstream stability: Stable."]
    pub async fn get_my_profile(
        &self,
        params: GetMyProfileParams,
        options: ExecutionOptions,
    ) -> Result<UserProfileResponse, SdkError> {
        let plan = request_plan("/user/profile", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your own properties (`GET /user/properties`).\n\n<b>Cached selection (1 hour).</b><br><br>Requires public access key. <br>Extended responses are available when requesting the data with Limited or higher access keys. <br>The cache is skipped when requesting your own or your spouse's properties with a Limited or higher access key.\n\nUpstream stability: Stable."]
    pub async fn get_my_properties(
        &self,
        params: GetMyPropertiesParams,
        options: ExecutionOptions,
    ) -> Result<UserPropertiesResponse, SdkError> {
        let plan = request_plan("/user/properties", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/properties` following `_metadata.links`; each page decodes into [`UserPropertiesResponse`]."]
    pub fn get_my_properties_pages(
        &self,
        params: GetMyPropertiesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserPropertiesResponse>, SdkError> {
        let plan = request_plan("/user/properties", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/properties` pages: yields every [`UserPropertiesResponsePropertiesItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_properties_items(
        &self,
        params: GetMyPropertiesParams,
        options: PageOptions,
    ) -> Result<
        impl Stream<Item = Result<UserPropertiesResponsePropertiesItem, ClientError>> + 'a,
        SdkError,
    > {
        let plan = request_plan("/user/properties", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserPropertiesResponsePropertiesItem>())
    }
    #[doc = "Get your current property (`GET /user/property`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_property(
        &self,
        params: GetMyPropertyParams,
        options: ExecutionOptions,
    ) -> Result<UserPropertyResponse, SdkError> {
        let plan = request_plan("/user/property", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your races (`GET /user/races`).\n\nRequires minimal access key. <br>Returns a list of user races, ordered by race start timestamp.\n\nUpstream stability: Stable."]
    pub async fn get_my_races(
        &self,
        params: GetMyRacesParams,
        options: ExecutionOptions,
    ) -> Result<UserRacesResponse, SdkError> {
        let plan = request_plan("/user/races", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/races` following `_metadata.links`; each page decodes into [`UserRacesResponse`]."]
    pub fn get_my_races_pages(
        &self,
        params: GetMyRacesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserRacesResponse>, SdkError> {
        let plan = request_plan("/user/races", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/races` pages: yields every [`UserRaceDetails`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_races_items(
        &self,
        params: GetMyRacesParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserRaceDetails, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/races", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserRaceDetails>())
    }
    #[doc = "Get your current racing records (`GET /user/racingrecords`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_racing_records(
        &self,
        params: GetMyRacingRecordsParams,
        options: ExecutionOptions,
    ) -> Result<UserRacingRecordsResponse, SdkError> {
        let plan = request_plan("/user/racingrecords", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get the players you referred (`GET /user/referrals`).\n\nRequires minimal access key. <br>Sorted by level, highest first.\n\nUpstream stability: Unstable."]
    pub async fn get_my_referrals(
        &self,
        params: GetMyReferralsParams,
        options: ExecutionOptions,
    ) -> Result<UserReferralsResponse, SdkError> {
        let plan = request_plan("/user/referrals", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/referrals` following `_metadata.links`; each page decodes into [`UserReferralsResponse`]."]
    pub fn get_my_referrals_pages(
        &self,
        params: GetMyReferralsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserReferralsResponse>, SdkError> {
        let plan = request_plan("/user/referrals", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/referrals` pages: yields every [`UserReferral`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_referrals_items(
        &self,
        params: GetMyReferralsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserReferral, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/referrals", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserReferral>())
    }
    #[doc = "Get your refills information (`GET /user/refills`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_refills(
        &self,
        params: GetMyRefillsParams,
        options: ExecutionOptions,
    ) -> Result<UserRefillsResponse, SdkError> {
        let plan = request_plan("/user/refills", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your reports (`GET /user/reports`).\n\nRequires limited access key. <br>\nThe limit is set to 25 when requesting any category other than 'stats'.<br>\nWhen requesting the 'stats' category, limit can be increased up to 100.\n\nUpstream stability: Stable."]
    pub async fn get_my_reports(
        &self,
        params: GetMyReportsParams,
        options: ExecutionOptions,
    ) -> Result<ReportsResponse, SdkError> {
        let plan = request_plan("/user/reports", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/reports` following `_metadata.links`; each page decodes into [`ReportsResponse`]."]
    pub fn get_my_reports_pages(
        &self,
        params: GetMyReportsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, ReportsResponse>, SdkError> {
        let plan = request_plan("/user/reports", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/reports` pages: yields every [`Report`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_reports_items(
        &self,
        params: GetMyReportsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<Report, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/reports", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<Report>())
    }
    #[doc = "Get your detailed revives (`GET /user/revives`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_revives(
        &self,
        params: GetMyRevivesParams,
        options: ExecutionOptions,
    ) -> Result<RevivesResponse, SdkError> {
        let plan = request_plan("/user/revives", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/revives` following `_metadata.links`; each page decodes into [`RevivesResponse`]."]
    pub fn get_my_revives_pages(
        &self,
        params: GetMyRevivesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, RevivesResponse>, SdkError> {
        let plan = request_plan("/user/revives", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/revives` pages: yields every [`Revive`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_revives_items(
        &self,
        params: GetMyRevivesParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<Revive, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/revives", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<Revive>())
    }
    #[doc = "Get your simplified revives (`GET /user/revivesFull`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_revives_simplified(
        &self,
        params: GetMyRevivesSimplifiedParams,
        options: ExecutionOptions,
    ) -> Result<RevivesFullResponse, SdkError> {
        let plan = request_plan("/user/revivesFull", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/revivesFull` following `_metadata.links`; each page decodes into [`RevivesFullResponse`]."]
    pub fn get_my_revives_simplified_pages(
        &self,
        params: GetMyRevivesSimplifiedParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, RevivesFullResponse>, SdkError> {
        let plan = request_plan("/user/revivesFull", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/revivesFull` pages: yields every [`ReviveSimplified`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_revives_simplified_items(
        &self,
        params: GetMyRevivesSimplifiedParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ReviveSimplified, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/revivesFull", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ReviveSimplified>())
    }
    #[doc = "Search users by name or other criteria (`GET /user/search`).\n\nRequires public access key. <br>This selection is standalone and cannot be used together with other selections.<br>It's always limited to return just 25 records.<br>Limited to 20 searches per minute per player; error 5 is returned once the limit is reached.\n\nUpstream stability: Unstable."]
    pub async fn get_users_search(
        &self,
        params: GetUsersSearchParams,
        options: ExecutionOptions,
    ) -> Result<UserSearchResponse, SdkError> {
        let plan = request_plan("/user/search", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/search` following `_metadata.links`; each page decodes into [`UserSearchResponse`]."]
    pub fn get_users_search_pages(
        &self,
        params: GetUsersSearchParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserSearchResponse>, SdkError> {
        let plan = request_plan("/user/search", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/search` pages: yields every [`UserSearch`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_users_search_items(
        &self,
        params: GetUsersSearchParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserSearch, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/search", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserSearch>())
    }
    #[doc = "Get your skills (`GET /user/skills`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_skills(
        &self,
        params: GetMySkillsParams,
        options: ExecutionOptions,
    ) -> Result<UserSkillsResponse, SdkError> {
        let plan = request_plan("/user/skills", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get daily active players snapshot CSV (`GET /user/snapshot`).\n\nRequires public access key.<br>Returns a CSV daily snapshot of active players.<br>This selection is standalone and cannot be used together with other selections.<br>\nCSV columns: id, name, gender, signed_up, level, rank, donator, faction, company, job, spouse, display_case, bazaar, fed, fed_reason, time_played, awards\n\nUpstream stability: Unstable."]
    pub async fn get_users_snapshot(
        &self,
        params: GetUsersSnapshotParams,
        options: ExecutionOptions,
    ) -> Result<String, SdkError> {
        let plan = request_plan("/user/snapshot", &[], &params)?;
        execute_text(self.client, plan, options).await
    }
    #[doc = "Get your stocks (`GET /user/stocks`).\n\nRequires limited access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_stocks(
        &self,
        params: GetMyStocksParams,
        options: ExecutionOptions,
    ) -> Result<UserStocksResponse, SdkError> {
        let plan = request_plan("/user/stocks", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get current server time (`GET /user/timestamp`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_user_timestamp(
        &self,
        params: GetUserTimestampParams,
        options: ExecutionOptions,
    ) -> Result<TimestampResponse, SdkError> {
        let plan = request_plan("/user/timestamp", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your trades (`GET /user/trades`).\n\nRequires limited access key. <br> When requesting 'ongoing' trades (default), limit/offset/sort are not being used.\n\nUpstream stability: Stable."]
    pub async fn get_my_trades(
        &self,
        params: GetMyTradesParams,
        options: ExecutionOptions,
    ) -> Result<UserTradesResponse, SdkError> {
        let plan = request_plan("/user/trades", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/trades` following `_metadata.links`; each page decodes into [`UserTradesResponse`]."]
    pub fn get_my_trades_pages(
        &self,
        params: GetMyTradesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserTradesResponse>, SdkError> {
        let plan = request_plan("/user/trades", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/trades` pages: yields every [`UserTrade`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_my_trades_items(
        &self,
        params: GetMyTradesParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserTrade, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/trades", &[], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserTrade>())
    }
    #[doc = "Get your travel information (`GET /user/travel`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_travel_information(
        &self,
        params: GetMyTravelInformationParams,
        options: ExecutionOptions,
    ) -> Result<UserTravelResponse, SdkError> {
        let plan = request_plan("/user/travel", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your travel inventory capacity (`GET /user/travelinventory`).\n\nRequires limited access key. <br>\n\nUpstream stability: Unstable."]
    pub async fn get_my_travel_inventory(
        &self,
        params: GetMyTravelInventoryParams,
        options: ExecutionOptions,
    ) -> Result<UserTravelInventoryResponse, SdkError> {
        let plan = request_plan("/user/travelinventory", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your virus coding information (`GET /user/virus`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_virus_coding_information(
        &self,
        params: GetMyVirusCodingInformationParams,
        options: ExecutionOptions,
    ) -> Result<UserVirusResponse, SdkError> {
        let plan = request_plan("/user/virus", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your weapon experience information (`GET /user/weaponexp`).\n\nRequires minimal key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_weapon_exp(
        &self,
        params: GetMyWeaponExpParams,
        options: ExecutionOptions,
    ) -> Result<UserWeaponExpResponse, SdkError> {
        let plan = request_plan("/user/weaponexp", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your working stats (`GET /user/workstats`).\n\nRequires minimal access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_my_workstats(
        &self,
        params: GetMyWorkstatsParams,
        options: ExecutionOptions,
    ) -> Result<UserWorkStatsResponse, SdkError> {
        let plan = request_plan("/user/workstats", &[], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your crime statistics (`GET /user/{crimeId}/crimes`).\n\nRequires minimal access key. <br>Return the details and statistics about for a specific crime.\n\nUpstream stability: Stable."]
    pub async fn get_my_crimes(
        &self,
        params: GetMyCrimesParams,
        options: ExecutionOptions,
    ) -> Result<UserCrimesResponse, SdkError> {
        let plan = request_plan("/user/{crimeId}/crimes", &["crimeId"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get basic profile information for a specific user (`GET /user/{id}/basic`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_user_basic_information(
        &self,
        params: GetUserBasicInformationParams,
        options: ExecutionOptions,
    ) -> Result<UserBasicResponse, SdkError> {
        let plan = request_plan("/user/{id}/basic", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get bounties placed on a specific user (`GET /user/{id}/bounties`).\n\n<b>Globally cached selection (5 minutes).</b><br><br>Requires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_user_bounties(
        &self,
        params: GetUserBountiesParams,
        options: ExecutionOptions,
    ) -> Result<UserBountiesResponse, SdkError> {
        let plan = request_plan("/user/{id}/bounties", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get competition information for a specific player (`GET /user/{id}/competition`).\n\nRequires public access key.\n\nUpstream stability: Stable."]
    pub async fn get_user_competition_info(
        &self,
        params: GetUserCompetitionInfoParams,
        options: ExecutionOptions,
    ) -> Result<UserCompetitionResponse, SdkError> {
        let plan = request_plan("/user/{id}/competition", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get criminal record for a specific player (`GET /user/{id}/criminalrecord`).\n\nRequires public access key. <br>UserCriminalRecordV1 is returned only for players who have not yet migrated to Crimes 2.0.\n\nUpstream stability: Unstable."]
    pub async fn get_user_criminal_record(
        &self,
        params: GetUserCriminalRecordParams,
        options: ExecutionOptions,
    ) -> Result<UserCriminalRecordResponse, SdkError> {
        let plan = request_plan("/user/{id}/criminalrecord", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get discord information for a specific user (`GET /user/{id}/discord`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_user_discord(
        &self,
        params: GetUserDiscordParams,
        options: ExecutionOptions,
    ) -> Result<UserDiscordResponse, SdkError> {
        let plan = request_plan("/user/{id}/discord", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get display case for a specific player (`GET /user/{id}/display`).\n\nRequires public access key. <br>Item details are included only for the Primary, Secondary, Melee and Defensive categories. <br>The All category returns every item unless a limit is given. <br>Identical items are grouped into one row with their uids listed; limit and offset count individual items.\n\nUpstream stability: Unstable."]
    pub async fn get_user_display_case(
        &self,
        params: GetUserDisplayCaseParams,
        options: ExecutionOptions,
    ) -> Result<UserDisplayResponse, SdkError> {
        let plan = request_plan("/user/{id}/display", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/{id}/display` following `_metadata.links`; each page decodes into [`UserDisplayResponse`]."]
    pub fn get_user_display_case_pages(
        &self,
        params: GetUserDisplayCaseParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserDisplayResponse>, SdkError> {
        let plan = request_plan("/user/{id}/display", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/{id}/display` pages: yields every [`UserDisplayItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_user_display_case_items(
        &self,
        params: GetUserDisplayCaseParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<UserDisplayItem, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/{id}/display", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserDisplayItem>())
    }
    #[doc = "Get faction information for a specific player (`GET /user/{id}/faction`).\n\nRequires public access key.\n\nUpstream stability: Stable."]
    pub async fn get_user_faction(
        &self,
        params: GetUserFactionParams,
        options: ExecutionOptions,
    ) -> Result<UserFactionResponse, SdkError> {
        let plan = request_plan("/user/{id}/faction", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get posts for a specific player (`GET /user/{id}/forumposts`).\n\nRequires public access key. <br>Returns 20 posts per page for a specific player.\n\nUpstream stability: Stable."]
    pub async fn get_user_forum_posts(
        &self,
        params: GetUserForumPostsParams,
        options: ExecutionOptions,
    ) -> Result<UserForumPostsResponse, SdkError> {
        let plan = request_plan("/user/{id}/forumposts", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/{id}/forumposts` following `_metadata.links`; each page decodes into [`UserForumPostsResponse`]."]
    pub fn get_user_forum_posts_pages(
        &self,
        params: GetUserForumPostsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserForumPostsResponse>, SdkError> {
        let plan = request_plan("/user/{id}/forumposts", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/{id}/forumposts` pages: yields every [`ForumPost`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_user_forum_posts_items(
        &self,
        params: GetUserForumPostsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ForumPost, ClientError>> + 'a, SdkError> {
        let plan = request_plan("/user/{id}/forumposts", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ForumPost>())
    }
    #[doc = "Get threads for a specific player (`GET /user/{id}/forumthreads`).\n\nRequires public access key. <br>Returns 100 threads per page for a specific player. When requesting data for the key owner, a field 'new_posts' is also available, indicating the amount of unread posts. Minimum API key is required for that.\n\nUpstream stability: Stable."]
    pub async fn get_user_forum_threads(
        &self,
        params: GetUserForumThreadsParams,
        options: ExecutionOptions,
    ) -> Result<UserForumThreadsResponse, SdkError> {
        let plan = request_plan("/user/{id}/forumthreads", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/{id}/forumthreads` following `_metadata.links`; each page decodes into [`UserForumThreadsResponse`]."]
    pub fn get_user_forum_threads_pages(
        &self,
        params: GetUserForumThreadsParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserForumThreadsResponse>, SdkError> {
        let plan = request_plan("/user/{id}/forumthreads", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/{id}/forumthreads` pages: yields every [`ForumThreadUserExtended`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_user_forum_threads_items(
        &self,
        params: GetUserForumThreadsParams,
        options: PageOptions,
    ) -> Result<impl Stream<Item = Result<ForumThreadUserExtended, ClientError>> + 'a, SdkError>
    {
        let plan = request_plan("/user/{id}/forumthreads", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<ForumThreadUserExtended>())
    }
    #[doc = "Get hall of fame rankings for a specific player (`GET /user/{id}/hof`).\n\nRequires public access key. <br>The battle_stats selection will be populated only when requesting selection with Limited, Full or Custom key and for yourself.\n\nUpstream stability: Stable."]
    pub async fn get_user_ho_f(
        &self,
        params: GetUserHoFParams,
        options: ExecutionOptions,
    ) -> Result<UserHofResponse, SdkError> {
        let plan = request_plan("/user/{id}/hof", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get icons information for a specific player (`GET /user/{id}/icons`).\n\nRequires public access key.<br> When requesting data for yourself with 'Custom', 'Limited' or 'Full' access keys, the response will be of type UserIconPrivate, otherwise UserIconPublic.\n\nUpstream stability: Stable."]
    pub async fn get_user_icons(
        &self,
        params: GetUserIconsParams,
        options: ExecutionOptions,
    ) -> Result<UserIconsResponse, SdkError> {
        let plan = request_plan("/user/{id}/icons", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get job information for a specific player (`GET /user/{id}/job`).\n\nRequires public access key.\n\nUpstream stability: Stable."]
    pub async fn get_user_job(
        &self,
        params: GetUserJobParams,
        options: ExecutionOptions,
    ) -> Result<UserJobResponse, SdkError> {
        let plan = request_plan("/user/{id}/job", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get medals achieved by a specific player (`GET /user/{id}/medals`).\n\nRequires public access key.<br>Returns only highest medal in each category (just like profiles on site).\n\nUpstream stability: Stable."]
    pub async fn get_user_medals(
        &self,
        params: GetUserMedalsParams,
        options: ExecutionOptions,
    ) -> Result<UserMedalsResponse, SdkError> {
        let plan = request_plan("/user/{id}/medals", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get a player's personal stats (`GET /user/{id}/personalstats`).\n\nRequires public access key. <br>\n *  UserPersonalStatsFull is returned only when this selection is requested for the key owner with Limited, Full or Custom key.\n *  UserPersonalStatsFullPublic is returned when the requested category is 'all'.\n *  UserPersonalStatsPopular is returned when the requested category is 'popular'. Please try to use UserPersonalStatsPopular over UserPersonalStatsFullPublic wherever possible in order to reduce the server load.\n *  Otherwise, UserPersonalStatsCategory is returned for the matched category.\n *  It's possible to request specific stats via 'stat' parameter. In this case the response will vary depending on the stats requested. Private stats are still available only to the key owner (with Limited or higher key).\n *  Additionally, historical stats can also be fetched via 'stat' query parameter, but 'timestamp' parameter must be provided as well. It's only possible to pass up to 10 historical stats at once (the rest is trimmed). When requesting historical stats the response will be of type UserPersonalStatsHistoric.\n\nUpstream stability: Stable."]
    pub async fn get_user_personal_stats(
        &self,
        params: GetUserPersonalStatsParams,
        options: ExecutionOptions,
    ) -> Result<UserPersonalStatsResponse, SdkError> {
        let plan = request_plan("/user/{id}/personalstats", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get profile information for a specific player (`GET /user/{id}/profile`).\n\nRequires public access key.\n\nUpstream stability: Stable."]
    pub async fn get_user_profile(
        &self,
        params: GetUserProfileParams,
        options: ExecutionOptions,
    ) -> Result<UserProfileResponse, SdkError> {
        let plan = request_plan("/user/{id}/profile", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get specific user's properties (`GET /user/{id}/properties`).\n\n<b>Cached selection (1 hour).</b><br><br>Requires public access key. <br>Extended responses are available when requesting the data with Limited or higher access keys for yourself or your spouse. <br>The cache is skipped when requesting your own or your spouse's properties with a Limited or higher access key.\n\nUpstream stability: Stable."]
    pub async fn get_user_properties(
        &self,
        params: GetUserPropertiesParams,
        options: ExecutionOptions,
    ) -> Result<UserPropertiesResponse, SdkError> {
        let plan = request_plan("/user/{id}/properties", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Pager over `GET /user/{id}/properties` following `_metadata.links`; each page decodes into [`UserPropertiesResponse`]."]
    pub fn get_user_properties_pages(
        &self,
        params: GetUserPropertiesParams,
        options: PageOptions,
    ) -> Result<TypedPaginator<'a, T, UserPropertiesResponse>, SdkError> {
        let plan = request_plan("/user/{id}/properties", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed())
    }
    #[doc = "Typed item stream over `GET /user/{id}/properties` pages: yields every [`UserPropertiesResponsePropertiesItem`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."]
    pub fn get_user_properties_items(
        &self,
        params: GetUserPropertiesParams,
        options: PageOptions,
    ) -> Result<
        impl Stream<Item = Result<UserPropertiesResponsePropertiesItem, ClientError>> + 'a,
        SdkError,
    > {
        let plan = request_plan("/user/{id}/properties", &["id"], &params)?;
        Ok(self
            .client
            .paginate_request(first_request(plan)?, options)
            .typed_items::<UserPropertiesResponsePropertiesItem>())
    }
    #[doc = "Get specific user's property (`GET /user/{id}/property`).\n\nRequires public access key. <br>\n\nUpstream stability: Stable."]
    pub async fn get_user_property(
        &self,
        params: GetUserPropertyParams,
        options: ExecutionOptions,
    ) -> Result<UserPropertyResponse, SdkError> {
        let plan = request_plan("/user/{id}/property", &["id"], &params)?;
        execute_json(self.client, plan, options).await
    }
    #[doc = "Get your detailed trade (`GET /user/{tradeId}/trade`).\n\nRequires limited access key. <br>Only possible to get trades you participated in.\n\nUpstream stability: Stable."]
    pub async fn get_my_detailed_trade(
        &self,
        params: GetMyDetailedTradeParams,
        options: ExecutionOptions,
    ) -> Result<UserTradeResponse, SdkError> {
        let plan = request_plan("/user/{tradeId}/trade", &["tradeId"], &params)?;
        execute_json(self.client, plan, options).await
    }
}
/// Decodes `json` into the generated response type of `operation_id` (tolerant or strict).
///
/// Returns `None` for unknown operations and CSV endpoints. Used by the live sweep.
pub fn decode_operation_response(
    operation_id: &str,
    json: &serde_json::Value,
    mode: crate::decode::DecodeMode,
) -> Option<Result<crate::models::support::DecodeObservations, crate::decode::DecodeError>> {
    Some(match operation_id {
        "getCompanyGeneric" => decode_as::<GetCompanyGenericResponse>(json, mode),
        "getMyCompanyApplications" => decode_as::<CompanyApplicationsResponse>(json, mode),
        "getMyCompanyEmployees" => decode_as::<CompanyEmployeesResponse>(json, mode),
        "getMyCompanyIncomeChart" => decode_as::<CompanyIncomeChartResponse>(json, mode),
        "getCompanyLookup" => decode_as::<CompanyLookupResponse>(json, mode),
        "getMyCompanyNews" => decode_as::<NewsResponse>(json, mode),
        "getMyCompanyProfile" => decode_as::<CompanyProfileResponseMixed>(json, mode),
        "getCompaniesSearch" => decode_as::<CompaniesSearchResponse>(json, mode),
        "getMyCompanyStock" => decode_as::<CompanyStockResponse>(json, mode),
        "getCompanyTimestamp" => decode_as::<TimestampResponse>(json, mode),
        "getCompanyEmployees" => decode_as::<CompanyEmployeesResponseBasic>(json, mode),
        "getCompanyProfile" => decode_as::<CompanyProfileResponse>(json, mode),
        "getCompaniesList" => decode_as::<CompaniesResponse>(json, mode),
        "getFactionGeneric" => decode_as::<GetFactionGenericResponse>(json, mode),
        "getMyFactionApplications" => decode_as::<FactionApplicationsResponse>(json, mode),
        "getMyFactionAttacks" => decode_as::<AttacksResponse>(json, mode),
        "getMyFactionAttacksSimplified" => decode_as::<AttacksFullResponse>(json, mode),
        "getMyFactionBalance" => decode_as::<FactionBalanceResponse>(json, mode),
        "getMyFactionBasicInformation" => decode_as::<FactionBasicResponse>(json, mode),
        "getMyFactionChain" => decode_as::<FactionOngoingChainResponse>(json, mode),
        "getMyFactionLatestChainReport" => decode_as::<FactionChainReportResponse>(json, mode),
        "getMyFactionCompletedChains" => decode_as::<FactionChainsResponse>(json, mode),
        "getMyFactionContributors" => decode_as::<FactionContributorsResponse>(json, mode),
        "getMyFactionCrimeExp" => decode_as::<FactionCrimeExpResponse>(json, mode),
        "getMyFactionOrganizedCrimes" => decode_as::<FactionCrimesResponse>(json, mode),
        "getWarfareDirtyBombs" => decode_as::<FactionWarfareDirtyBombsResponse>(json, mode),
        "getMyFactionHeadlines" => decode_as::<FactionHeadlinesResponse>(json, mode),
        "getMyFactionHoF" => decode_as::<FactionHofResponse>(json, mode),
        "getMyFactionInventory" => decode_as::<FactionInventoryResponse>(json, mode),
        "getFactionLookup" => decode_as::<FactionLookupResponse>(json, mode),
        "getMyFactionMembers" => decode_as::<FactionMembersResponse>(json, mode),
        "getMyFactionNews" => decode_as::<FactionNewsResponse>(json, mode),
        "getMyFactionPositions" => decode_as::<FactionPositionsResponse>(json, mode),
        "getFactionRackets" => decode_as::<FactionRacketsResponse>(json, mode),
        "getMyFactionRaidsHistory" => decode_as::<FactionRaidsResponse>(json, mode),
        "getMyFactionRankedWarsHistory" => decode_as::<FactionRankedWarResponse>(json, mode),
        "getMyFactionReports" => decode_as::<ReportsResponse>(json, mode),
        "getMyFactionRevives" => decode_as::<RevivesResponse>(json, mode),
        "getMyFactionRevivesSimplified" => decode_as::<RevivesFullResponse>(json, mode),
        "getFactionSearch" => decode_as::<FactionSearchResponse>(json, mode),
        "getMyFactionStats" => decode_as::<FactionStatsResponse>(json, mode),
        "getMyFactionTerritory" => decode_as::<FactionTerritoriesResponse>(json, mode),
        "getTerritoryOwnership" => decode_as::<FactionTerritoriesOwnershipResponse>(json, mode),
        "getMyFactionTerritoryWarsHistory" => {
            decode_as::<FactionTerritoryWarsHistoryResponse>(json, mode)
        }
        "getFactionTimestamp" => decode_as::<TimestampResponse>(json, mode),
        "getMyFactionUpgrades" => decode_as::<FactionUpgradesResponse>(json, mode),
        "getWarfare" => decode_as::<FactionWarfareResponse>(json, mode),
        "getWarfareChains" => decode_as::<FactionWarfareChainsResponse>(json, mode),
        "getWarfareRaids" => decode_as::<FactionWarfareRaidsResponse>(json, mode),
        "getWarfareRankedWars" => decode_as::<FactionWarfareRankedResponse>(json, mode),
        "getWarfareTerritoryWars" => decode_as::<FactionWarfareTerritoryWarsResponse>(json, mode),
        "getMyFactionWars" => decode_as::<FactionWarsResponse>(json, mode),
        "getChainReport" => decode_as::<FactionChainReportResponse>(json, mode),
        "getMyFactionOrganizedCrime" => decode_as::<FactionCrimeResponse>(json, mode),
        "getMyFactionOrganizedCrimeHistory" => decode_as::<FactionOcHistoryResponse>(json, mode),
        "getFactionBasicInformation" => decode_as::<FactionBasicResponse>(json, mode),
        "getFactionChain" => decode_as::<FactionOngoingChainResponse>(json, mode),
        "getFactionCompletedChains" => decode_as::<FactionChainsResponse>(json, mode),
        "getFactionHoF" => decode_as::<FactionHofResponse>(json, mode),
        "getFactionMembers" => decode_as::<FactionMembersResponse>(json, mode),
        "getFactionRaidsHistory" => decode_as::<FactionRaidsResponse>(json, mode),
        "getFactionRankedWarsHistory" => decode_as::<FactionRankedWarResponse>(json, mode),
        "getFactionTerritory" => decode_as::<FactionTerritoriesResponse>(json, mode),
        "getFactionTerritoryWarsHistory" => {
            decode_as::<FactionTerritoryWarsHistoryResponse>(json, mode)
        }
        "getFactionWars" => decode_as::<FactionWarsResponse>(json, mode),
        "getRaidReport" => decode_as::<FactionRaidWarReportResponse>(json, mode),
        "getRankedWarReport" => decode_as::<FactionRankedWarReportResponse>(json, mode),
        "getTerritoryWarReport" => decode_as::<FactionTerritoryWarReportResponse>(json, mode),
        "getForumGeneric" => decode_as::<GetForumGenericResponse>(json, mode),
        "getForumCategories" => decode_as::<ForumCategoriesResponse>(json, mode),
        "getForumLookup" => decode_as::<ForumLookupResponse>(json, mode),
        "searchForumPosts" => decode_as::<ForumSearchResponse>(json, mode),
        "getForumAllThreads" => decode_as::<ForumThreadsResponse>(json, mode),
        "getForumTimestamp" => decode_as::<TimestampResponse>(json, mode),
        "getForumThreads" => decode_as::<ForumThreadsResponse>(json, mode),
        "getForumThreadPosts" => decode_as::<ForumPostsResponse>(json, mode),
        "getForumThread" => decode_as::<ForumThreadResponse>(json, mode),
        "getKeyGeneric" => decode_as::<GetKeyGenericResponse>(json, mode),
        "getKeyInfo" => decode_as::<KeyInfoResponse>(json, mode),
        "getKeyLog" => decode_as::<KeyLogResponse>(json, mode),
        "getMarketGeneric" => decode_as::<GetMarketGenericResponse>(json, mode),
        "getMarketAuctionHouse" => decode_as::<AuctionHouseResponse>(json, mode),
        "getMarketBazaar" => decode_as::<BazaarResponse>(json, mode),
        "getMarketLookup" => decode_as::<MarketLookupResponse>(json, mode),
        "getMarketPointsHistory" => decode_as::<MarketPointsHistoryResponse>(json, mode),
        "getMarketPoints" => decode_as::<PointsMarketResponse>(json, mode),
        "getMarketTimestamp" => decode_as::<TimestampResponse>(json, mode),
        "getMarketAuctionHouseItem" => decode_as::<AuctionHouseResponse>(json, mode),
        "getMarketAuctionHouseListing" => decode_as::<AuctionHouseListingResponse>(json, mode),
        "getMarketBazaarItem" => decode_as::<BazaarResponseSpecialized>(json, mode),
        "getMarketItemHistory" => decode_as::<MarketItemHistoryResponse>(json, mode),
        "getMarketItemMarketItem" => decode_as::<MarketItemMarketResponse>(json, mode),
        "getMarketProperties" => decode_as::<MarketPropertiesResponse>(json, mode),
        "getMarketPropertiesRental" => decode_as::<MarketRentalsResponse>(json, mode),
        "getPropertyGeneric" => decode_as::<GetPropertyGenericResponse>(json, mode),
        "getPropertyLookup" => decode_as::<PropertyLookupResponse>(json, mode),
        "getPropertyTimestamp" => decode_as::<TimestampResponse>(json, mode),
        "getProperty" => decode_as::<PropertyPropertyResponse>(json, mode),
        "getRacingGeneric" => decode_as::<GetRacingGenericResponse>(json, mode),
        "getRacingCars" => decode_as::<RacingCarsResponse>(json, mode),
        "getRacingCarUpgrades" => decode_as::<RacingCarUpgradesResponse>(json, mode),
        "getRacingLookup" => decode_as::<RacingLookupResponse>(json, mode),
        "getRacingRaces" => decode_as::<RacingRacesResponse>(json, mode),
        "getRacingTimestamp" => decode_as::<TimestampResponse>(json, mode),
        "getRacingTracks" => decode_as::<RacingTracksResponse>(json, mode),
        "getRacingRaceDetails" => decode_as::<RacingRaceDetailsResponse>(json, mode),
        "getRacingTrackRecords" => decode_as::<RacingTrackRecordsResponse>(json, mode),
        "getTornGeneric" => decode_as::<GetTornGenericResponse>(json, mode),
        "getTornAttackLog" => decode_as::<AttackLogResponse>(json, mode),
        "getTornBank" => decode_as::<TornBankResponse>(json, mode),
        "getTornBounties" => decode_as::<TornBountiesResponse>(json, mode),
        "getTornCalendar" => decode_as::<TornCalendarResponse>(json, mode),
        "getTornCards" => decode_as::<TornCardsResponse>(json, mode),
        "getTornCityShops" => decode_as::<TornCityShopsResponse>(json, mode),
        "getTornCompanies" => decode_as::<TornCompaniesResponse>(json, mode),
        "getTornCrimes" => decode_as::<TornCrimesResponse>(json, mode),
        "getTornEducation" => decode_as::<TornEducationResponse>(json, mode),
        "getTornElimination" => decode_as::<TornEliminationTeamsResponse>(json, mode),
        "getTornFactionHoF" => decode_as::<TornFactionHofResponse>(json, mode),
        "getTornFactionTree" => decode_as::<TornFactionTreeResponse>(json, mode),
        "getTornGyms" => decode_as::<TornGymsResponse>(json, mode),
        "getTornHalloween" => decode_as::<TornHalloweenResponse>(json, mode),
        "getTornHeadlines" => decode_as::<TornHeadlinesResponse>(json, mode),
        "getTornHoF" => decode_as::<TornHofResponse>(json, mode),
        "getTornHonors" => decode_as::<TornHonorsResponse>(json, mode),
        "getTornItemAmmo" => decode_as::<TornItemAmmoResponse>(json, mode),
        "getTornItemBonuses" => decode_as::<TornItemBonusesResponse>(json, mode),
        "getTornItemMods" => decode_as::<TornItemModsResponse>(json, mode),
        "getTornItems" => decode_as::<TornItemsResponse>(json, mode),
        "getTornLogCategories" => decode_as::<TornLogCategoriesResponse>(json, mode),
        "getTornLogTypes" => decode_as::<TornLogTypesResponse>(json, mode),
        "getTornLookup" => decode_as::<TornLookupResponse>(json, mode),
        "getTornMedals" => decode_as::<TornMedalsResponse>(json, mode),
        "getTornMerits" => decode_as::<TornMeritsResponse>(json, mode),
        "getTornMuseum" => decode_as::<TornMuseumResponse>(json, mode),
        "getTornOrganizedCrimes" => decode_as::<TornOrganizedCrimeResponse>(json, mode),
        "getTornPokerTables" => decode_as::<TornPokerTablesResponse>(json, mode),
        "getTornProperties" => decode_as::<TornProperties>(json, mode),
        "getTornRankedWarTemplates" => decode_as::<TornRankedWarTemplatesResponse>(json, mode),
        "getTornRps" => decode_as::<TornRockPaperScissorsResponse>(json, mode),
        "getTornSearchForCash" => decode_as::<TornSearchForCashResponse>(json, mode),
        "getTornShoplifting" => decode_as::<TornShopliftingResponse>(json, mode),
        "getTornCityStats" => decode_as::<TornCityStatsResponse>(json, mode),
        "getTornStocks" => decode_as::<TornStocksResponse>(json, mode),
        "getTornTerritory" => decode_as::<TornTerritoriesResponse>(json, mode),
        "getTornTimestamp" => decode_as::<TimestampResponse>(json, mode),
        "getTornSubcrimes" => decode_as::<TornSubcrimesResponse>(json, mode),
        "getTornHonorsSpecific" => decode_as::<TornHonorsResponse>(json, mode),
        "getTornItemBonusesSpecific" => decode_as::<TornItemBonusesResponse>(json, mode),
        "getTornItemDetails" => decode_as::<TornItemDetailsResponse>(json, mode),
        "getTornItemsSpecific" => decode_as::<TornItemsResponse>(json, mode),
        "getTornItemStats" => decode_as::<TornItemStatsResponse>(json, mode),
        "getTornMedalsSpecific" => decode_as::<TornMedalsResponse>(json, mode),
        "getTornEliminationTeam" => decode_as::<TornEliminationTeamPlayersResponse>(json, mode),
        "getTornLogTypesSpecific" => decode_as::<TornLogTypesResponse>(json, mode),
        "getTornCityShopSpecific" => decode_as::<TornCityShopsResponse>(json, mode),
        "getSpecificTornStock" => decode_as::<TornStockDetailedResponse>(json, mode),
        "getTornCompaniesSpecific" => decode_as::<TornCompaniesResponse>(json, mode),
        "getUserGeneric" => decode_as::<GetUserGenericResponse>(json, mode),
        "getMyAmmo" => decode_as::<UserAmmoResponse>(json, mode),
        "getMyAttacks" => decode_as::<AttacksResponse>(json, mode),
        "getMyAttacksSimplified" => decode_as::<AttacksFullResponse>(json, mode),
        "getMyAuctionHouseListings" => decode_as::<UserAuctionHouseResponse>(json, mode),
        "getMyBars" => decode_as::<UserBarsResponse>(json, mode),
        "getMyBasicInformation" => decode_as::<UserBasicResponse>(json, mode),
        "getMyBattlestats" => decode_as::<UserBattleStatsResponse>(json, mode),
        "getMyBazaar" => decode_as::<UserBazaarResponse>(json, mode),
        "getMyBloodType" => decode_as::<UserBloodTypeResponse>(json, mode),
        "getMyBounties" => decode_as::<UserBountiesResponse>(json, mode),
        "getMyCalendarTime" => decode_as::<UserCalendarResponse>(json, mode),
        "getMyCasinoStreak" => decode_as::<UserCasinoResponse>(json, mode),
        "getMyCompetitionInfo" => decode_as::<UserCompetitionResponse>(json, mode),
        "getMyCooldowns" => decode_as::<UserCooldownsResponse>(json, mode),
        "getMyCriminalRecord" => decode_as::<UserCriminalRecordResponse>(json, mode),
        "getMyDiscord" => decode_as::<UserDiscordResponse>(json, mode),
        "getMyDisplayCase" => decode_as::<UserDisplayResponse>(json, mode),
        "getMyEducation" => decode_as::<UserEducationResponse>(json, mode),
        "getMyEnlistedCars" => decode_as::<UserEnlistedCarsResponse>(json, mode),
        "getMyEquipment" => decode_as::<UserEquipmentResponse>(json, mode),
        "getMyEvents" => decode_as::<UserEventsResponse>(json, mode),
        "getMyFaction" => decode_as::<UserFactionResponse>(json, mode),
        "getMyForumFeed" => decode_as::<UserForumFeedResponse>(json, mode),
        "getMyForumFriendsUpdates" => decode_as::<UserForumFriendsResponse>(json, mode),
        "getMyForumPosts" => decode_as::<UserForumPostsResponse>(json, mode),
        "getMyForumSubscribedThreads" => {
            decode_as::<UserForumSubscribedThreadsResponse>(json, mode)
        }
        "getMyForumThreads" => decode_as::<UserForumThreadsResponse>(json, mode),
        "getMyGym" => decode_as::<UserGymResponse>(json, mode),
        "getMyHalloween" => decode_as::<UserHalloweenResponse>(json, mode),
        "getMyHoF" => decode_as::<UserHofResponse>(json, mode),
        "getMyHonors" => decode_as::<GetMyHonorsResponse>(json, mode),
        "getMyIcons" => decode_as::<UserIconsResponse>(json, mode),
        "getMyInventory" => decode_as::<UserInventoryResponse>(json, mode),
        "getMyItemMarketListings" => decode_as::<UserItemMarketResponse>(json, mode),
        "getMyItemModsInformation" => decode_as::<UserItemModsResponse>(json, mode),
        "getMyJob" => decode_as::<UserJobResponse>(json, mode),
        "getMyJobPoints" => decode_as::<UserJobPointsResponse>(json, mode),
        "getMyJobRanks" => decode_as::<UserJobRanksResponse>(json, mode),
        "getMyContactsList" => decode_as::<UserListResponse>(json, mode),
        "getMyLogs" => decode_as::<UserLogsResponse>(json, mode),
        "getUserLookup" => decode_as::<UserLookupResponse>(json, mode),
        "getMyMedals" => decode_as::<GetMyMedalsResponse>(json, mode),
        "getMyMerits" => decode_as::<UserMeritsResponse>(json, mode),
        "getMyMessages" => decode_as::<UserMessagesResponse>(json, mode),
        "getMyMissions" => decode_as::<UserMissionsResponse>(json, mode),
        "getMyMoney" => decode_as::<UserMoneyResponse>(json, mode),
        "getMyNetworth" => decode_as::<UserNetworthResponse>(json, mode),
        "getMyNewEvents" => decode_as::<UserNewEventsResponse>(json, mode),
        "getMyNewMessages" => decode_as::<UserNewMessagesResponse>(json, mode),
        "getMyNotifications" => decode_as::<UserNotificationsResponse>(json, mode),
        "getMyOrganizedCrime" => decode_as::<UserOrganizedCrimeResponse>(json, mode),
        "getMyAvailableOrganizedCrimes" => decode_as::<UserOrganizedCrimesResponse>(json, mode),
        "getMyPerks" => decode_as::<UserPerksResponse>(json, mode),
        "getMyPersonalStats" => decode_as::<UserPersonalStatsResponse>(json, mode),
        "getMyPlayerLists" => decode_as::<UserPlayerListsResponse>(json, mode),
        "getMyProfile" => decode_as::<UserProfileResponse>(json, mode),
        "getMyProperties" => decode_as::<UserPropertiesResponse>(json, mode),
        "getMyProperty" => decode_as::<UserPropertyResponse>(json, mode),
        "getMyRaces" => decode_as::<UserRacesResponse>(json, mode),
        "getMyRacingRecords" => decode_as::<UserRacingRecordsResponse>(json, mode),
        "getMyReferrals" => decode_as::<UserReferralsResponse>(json, mode),
        "getMyRefills" => decode_as::<UserRefillsResponse>(json, mode),
        "getMyReports" => decode_as::<ReportsResponse>(json, mode),
        "getMyRevives" => decode_as::<RevivesResponse>(json, mode),
        "getMyRevivesSimplified" => decode_as::<RevivesFullResponse>(json, mode),
        "getUsersSearch" => decode_as::<UserSearchResponse>(json, mode),
        "getMySkills" => decode_as::<UserSkillsResponse>(json, mode),
        "getMyStocks" => decode_as::<UserStocksResponse>(json, mode),
        "getUserTimestamp" => decode_as::<TimestampResponse>(json, mode),
        "getMyTrades" => decode_as::<UserTradesResponse>(json, mode),
        "getMyTravelInformation" => decode_as::<UserTravelResponse>(json, mode),
        "getMyTravelInventory" => decode_as::<UserTravelInventoryResponse>(json, mode),
        "getMyVirusCodingInformation" => decode_as::<UserVirusResponse>(json, mode),
        "getMyWeaponExp" => decode_as::<UserWeaponExpResponse>(json, mode),
        "getMyWorkstats" => decode_as::<UserWorkStatsResponse>(json, mode),
        "getMyCrimes" => decode_as::<UserCrimesResponse>(json, mode),
        "getUserBasicInformation" => decode_as::<UserBasicResponse>(json, mode),
        "getUserBounties" => decode_as::<UserBountiesResponse>(json, mode),
        "getUserCompetitionInfo" => decode_as::<UserCompetitionResponse>(json, mode),
        "getUserCriminalRecord" => decode_as::<UserCriminalRecordResponse>(json, mode),
        "getUserDiscord" => decode_as::<UserDiscordResponse>(json, mode),
        "getUserDisplayCase" => decode_as::<UserDisplayResponse>(json, mode),
        "getUserFaction" => decode_as::<UserFactionResponse>(json, mode),
        "getUserForumPosts" => decode_as::<UserForumPostsResponse>(json, mode),
        "getUserForumThreads" => decode_as::<UserForumThreadsResponse>(json, mode),
        "getUserHoF" => decode_as::<UserHofResponse>(json, mode),
        "getUserIcons" => decode_as::<UserIconsResponse>(json, mode),
        "getUserJob" => decode_as::<UserJobResponse>(json, mode),
        "getUserMedals" => decode_as::<UserMedalsResponse>(json, mode),
        "getUserPersonalStats" => decode_as::<UserPersonalStatsResponse>(json, mode),
        "getUserProfile" => decode_as::<UserProfileResponse>(json, mode),
        "getUserProperties" => decode_as::<UserPropertiesResponse>(json, mode),
        "getUserProperty" => decode_as::<UserPropertyResponse>(json, mode),
        "getMyDetailedTrade" => decode_as::<UserTradeResponse>(json, mode),
        _ => return None,
    })
}
