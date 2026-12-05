//! Key access levels per operation and selection.
//!
//! The table is generated from `spec/shared/access-levels.json` into
//! `src/generated/operations.rs`, together with pagination and upstream cache metadata.

use std::fmt;

/// Torn API key access level, ordered from least to most privileged.
///
/// `Custom` keys can have any selection set, so they are never rejected client-side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AccessLevel {
    /// Public-only key.
    Public,
    /// Minimal access key.
    Minimal,
    /// Limited access key.
    Limited,
    /// Full access key.
    Full,
    /// Custom key (selection-specific permissions).
    Custom,
}

impl AccessLevel {
    /// Lowercase name as used in `access-levels.json` (`public`, `minimal`, ...).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Minimal => "minimal",
            Self::Limited => "limited",
            Self::Full => "full",
            Self::Custom => "custom",
        }
    }

    /// Parses `public|minimal|limited|full|custom`, also accepting the `key/info` labels
    /// (`Public Only`, `Minimal Access`, `Limited Access`, `Full Access`, `Custom`).
    pub fn parse(text: &str) -> Option<Self> {
        let lower = text.trim().to_ascii_lowercase();
        let first = lower.split_whitespace().next().unwrap_or_default();
        match first {
            "public" => Some(Self::Public),
            "minimal" => Some(Self::Minimal),
            "limited" => Some(Self::Limited),
            "full" => Some(Self::Full),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    /// Returns whether a key at this level can call something that requires `required`.
    ///
    /// Custom keys (and custom requirements) are always allowed: Torn decides.
    pub fn satisfies(self, required: AccessLevel) -> bool {
        self == Self::Custom || required == Self::Custom || self >= required
    }
}

impl fmt::Display for AccessLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Generated metadata for one pinned operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationInfo {
    /// OpenAPI `operationId`, for example `getMyAttacks`.
    pub operation_id: &'static str,
    /// Path template without the `/v2` prefix, for example `/user/{id}/basic`.
    pub path: &'static str,
    /// Required key access level.
    pub access: AccessLevel,
    /// Whether the response carries `_metadata.links`.
    pub paginated: bool,
    /// Spec-known list of a paginated, non-generic response (`attacks`, `bazaar.items`): what
    /// pager item streams yield.
    pub list_field: Option<&'static str>,
    /// Upstream cache duration parsed from the operation description.
    pub upstream_cache_ttl_secs: Option<u64>,
    /// Upstream `x-stability` value.
    pub stability: &'static str,
}

/// Every pinned operation, sorted by path.
pub fn operations() -> &'static [OperationInfo] {
    crate::generated::operations::OPERATIONS
}

/// Looks up an operation by `operationId`.
pub fn operation(operation_id: &str) -> Option<&'static OperationInfo> {
    operations()
        .iter()
        .find(|op| op.operation_id == operation_id)
}

/// Finds the operation serving a concrete v2 path (for example `/user/3637232/basic`).
///
/// Literal path segments win over `{param}` templates.
pub fn operation_for_path(path: &str) -> Option<&'static OperationInfo> {
    let path = path.trim_end_matches('/');
    let concrete: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let mut best: Option<(&'static OperationInfo, usize)> = None;
    for op in operations() {
        let template: Vec<&str> = op.path.trim_start_matches('/').split('/').collect();
        if template.len() != concrete.len() {
            continue;
        }
        let mut literal_matches = 0;
        let matches = template.iter().zip(&concrete).all(|(t, c)| {
            if t.starts_with('{') {
                !c.is_empty()
            } else if t == c {
                literal_matches += 1;
                true
            } else {
                false
            }
        });
        if matches && best.is_none_or(|(_, score)| literal_matches > score) {
            best = Some((op, literal_matches));
        }
    }
    best.map(|(op, _)| op)
}

/// Required access level of `resource.selection` (via its dedicated `/resource/selection`
/// endpoint). `None` when the selection has no dedicated endpoint (Torn decides).
pub fn selection_access(resource: &str, selection: &str) -> Option<AccessLevel> {
    let literal = format!("/{resource}/{selection}");
    operations()
        .iter()
        .find(|op| op.path.eq_ignore_ascii_case(&literal))
        .or_else(|| {
            let with_id = format!("/{resource}/{{id}}/{selection}");
            operations()
                .iter()
                .find(|op| op.path.eq_ignore_ascii_case(&with_id))
        })
        .map(|op| op.access)
}

/// Required access level for `selections` of `resource`: the strictest level among
/// them. Selections whose level is `custom` (Torn decides per key) and selections without a
/// dedicated endpoint are skipped, so they never disable the check for the other selections;
/// `Some(Custom)` is returned only when every known selection is custom.
pub fn required_access_for<S: AsRef<str>>(resource: &str, selections: &[S]) -> Option<AccessLevel> {
    let levels: Vec<AccessLevel> = selections
        .iter()
        .filter_map(|selection| selection_access(resource, selection.as_ref()))
        .collect();
    levels
        .iter()
        .copied()
        .filter(|level| *level != AccessLevel::Custom)
        .max()
        .or_else(|| levels.first().copied())
}

/// Required access level for a planned v2 request: the strictest level of its selections on a
/// generic `/{resource}` path (see [`required_access_for`]), else the level of the operation
/// serving `path`.
pub fn required_access(path: &str, selections: &[String]) -> Option<AccessLevel> {
    let trimmed = path.trim_matches('/');
    if !trimmed.contains('/') && !selections.is_empty() {
        return required_access_for(trimmed, selections);
    }
    operation_for_path(path).map(|op| op.access)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_operation_has_an_access_level() {
        assert_eq!(operations().len(), 249);
        assert_eq!(
            operation("getMyTravelInventory").map(|op| op.access),
            Some(AccessLevel::Limited)
        );
    }

    #[test]
    fn concrete_paths_resolve_to_templates() {
        let op = operation_for_path("/user/3637232/basic").expect("template match");
        assert_eq!(op.path, "/user/{id}/basic");
        assert_eq!(
            operation_for_path("/user/travelinventory").map(|op| op.path),
            Some("/user/travelinventory")
        );
    }

    #[test]
    fn selection_requirements_use_the_strictest_selection() {
        assert_eq!(
            required_access("/user", &["basic".into(), "travelinventory".into()]),
            Some(AccessLevel::Limited)
        );
        assert_eq!(required_access("/user", &["futureselection".into()]), None);
        assert_eq!(
            required_access("/user/attacks", &[]),
            Some(AccessLevel::Limited)
        );
    }

    #[test]
    fn custom_selections_do_not_disable_the_check_for_the_rest() {
        // `custom` used to win `max()` (Custom > Full) and satisfy every key.
        let levels = |levels: &[AccessLevel]| {
            levels
                .iter()
                .copied()
                .filter(|level| *level != AccessLevel::Custom)
                .max()
                .or_else(|| levels.first().copied())
        };
        assert_eq!(
            levels(&[AccessLevel::Custom, AccessLevel::Limited]),
            Some(AccessLevel::Limited)
        );
        assert_eq!(levels(&[AccessLevel::Custom]), Some(AccessLevel::Custom));
        assert_eq!(
            required_access_for("user", &["basic", "travelinventory", "unknownfuture"]),
            Some(AccessLevel::Limited)
        );
        assert_eq!(required_access_for::<&str>("user", &[]), None);
        // Spec 6.22.0 access changes.
        assert_eq!(selection_access("user", "gym"), Some(AccessLevel::Minimal));
        assert_eq!(
            selection_access("user", "perks"),
            Some(AccessLevel::Minimal)
        );
        assert_eq!(
            selection_access("user", "itemmods"),
            Some(AccessLevel::Minimal)
        );
        assert_eq!(
            selection_access("torn", "halloween"),
            Some(AccessLevel::Public)
        );
        assert_eq!(
            selection_access("torn", "rankedwartemplates"),
            Some(AccessLevel::Public)
        );
    }

    #[test]
    fn operations_are_found_by_id_and_by_path_with_stability() {
        let op = operation("getTornRankedWarTemplates").expect("6.22.0 operation");
        assert_eq!(op.path, "/torn/rankedwartemplates");
        assert_eq!(op.stability, "Unstable");
        assert_eq!(
            operation_for_path("/torn/rankedwartemplates").map(|op| op.operation_id),
            Some("getTornRankedWarTemplates")
        );
    }

    #[test]
    fn levels_compare_and_parse_key_info_labels() {
        assert!(AccessLevel::Full.satisfies(AccessLevel::Limited));
        assert!(!AccessLevel::Public.satisfies(AccessLevel::Limited));
        assert!(AccessLevel::Custom.satisfies(AccessLevel::Full));
        assert_eq!(
            AccessLevel::parse("Limited Access"),
            Some(AccessLevel::Limited)
        );
        assert_eq!(AccessLevel::parse("Public Only"), Some(AccessLevel::Public));
    }

    #[test]
    fn pagination_and_cache_metadata_are_generated() {
        let attacks = operation("getMyAttacks").expect("op");
        assert!(attacks.paginated);
        assert_eq!(
            operation("getMyInventory").and_then(|op| op.upstream_cache_ttl_secs),
            Some(900)
        );
    }
}
