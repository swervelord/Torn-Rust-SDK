use crate::{Result, json as read_json, output, pretty};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
const SOURCE: &str = "https://www.torn.com/swagger/openapi.json";
const USER_AGENT: &str = "torn-rust-sdk-spec-sync/1.0";
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn array(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
fn deref<'a>(spec: &'a Value, v: &'a Value) -> &'a Value {
    v.get("$ref")
        .and_then(Value::as_str)
        .and_then(|r| r.strip_prefix('#'))
        .and_then(|r| spec.pointer(r))
        .unwrap_or(v)
}
fn params(spec: &Value, values: Vec<Value>) -> Vec<Value> {
    let mut result: Vec<Value> = values
        .iter()
        .map(|v| {
            let p = deref(spec, v);
            let mut m = serde_json::Map::new();
            for k in ["name", "in", "required", "schema"] {
                if let Some(v) = p.get(k) {
                    m.insert(k.into(), v.clone());
                }
            }
            Value::Object(m)
        })
        .collect();
    result.sort_by(|a, b| {
        (text(&a["in"]), text(&a["name"])).cmp(&(text(&b["in"]), text(&b["name"])))
    });
    result
}
fn walk(
    spec: &Value,
    node: &Value,
    prefix: &str,
    seen: &BTreeSet<String>,
    refs: &mut BTreeSet<String>,
    fields: &mut BTreeSet<String>,
    paths: &mut BTreeSet<String>,
) {
    if let Some(r) = node.get("$ref").and_then(Value::as_str) {
        refs.insert(r.into());
        if seen.contains(r) {
            return;
        }
        let mut next = seen.clone();
        next.insert(r.into());
        walk(spec, deref(spec, node), prefix, &next, refs, fields, paths);
        return;
    }
    for variant in ["allOf", "anyOf", "oneOf"] {
        for item in array(&node[variant]) {
            walk(spec, &item, prefix, seen, refs, fields, paths);
        }
    }
    if let Some(properties) = node["properties"].as_object() {
        for (name, child) in properties {
            let path = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}.{name}")
            };
            paths.insert(path.clone());
            if prefix.is_empty() {
                fields.insert(name.clone());
            }
            walk(spec, child, &path, seen, refs, fields, paths);
        }
    }
    if let Some(items) = node.get("items") {
        let path = format!("{prefix}[]");
        paths.insert(path.clone());
        walk(spec, items, &path, seen, refs, fields, paths);
    }
    if node["additionalProperties"].is_object() {
        let path = format!("{prefix}.*");
        paths.insert(path.clone());
        walk(
            spec,
            &node["additionalProperties"],
            &path,
            seen,
            refs,
            fields,
            paths,
        );
    }
}
fn response_info(spec: &Value, op: &Value) -> Value {
    let (mut refs, mut fields, mut paths) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    if let Some(content) = deref(spec, &op["responses"]["200"])["content"].as_object() {
        for item in content.values() {
            walk(
                spec,
                &item["schema"],
                "",
                &BTreeSet::new(),
                &mut refs,
                &mut fields,
                &mut paths,
            );
        }
    }
    json!({"response_schema_refs":refs,"response_top_level_fields":fields,"response_field_paths":paths})
}
fn strings(values: &Value) -> BTreeSet<String> {
    array(values)
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
fn union_field(endpoints: &[Value], key: &str) -> Value {
    let values: BTreeSet<String> = endpoints.iter().flat_map(|e| strings(&e[key])).collect();
    json!(values)
}
fn quoted(segment: &str) -> BTreeSet<String> {
    segment
        .split('\'')
        .enumerate()
        .filter(|(i, _)| i % 2 == 1)
        .map(|(_, s)| s.to_lowercase())
        .collect()
}
pub fn generate(spec: &Value, overrides: &Value) -> Value {
    let paths = spec["paths"].as_object().expect("OpenAPI paths");
    let names: BTreeSet<&str> = paths.keys().filter_map(|p| p.split('/').nth(1)).collect();
    let mut resources = serde_json::Map::new();
    for resource in names {
        let generic_path = format!("/{resource}");
        let generic = &spec["paths"][&generic_path]["get"];
        let mut chars = resource.chars();
        let schema_name = format!(
            "{}{}SelectionName",
            chars.next().unwrap_or(' ').to_uppercase(),
            chars.as_str()
        );
        let schema = &spec["components"]["schemas"][&schema_name];
        let variants = schema
            .get("oneOf")
            .map(array)
            .unwrap_or_else(|| vec![schema.clone()]);
        let enum_names: BTreeSet<String> = variants
            .iter()
            .flat_map(|v| strings(&v["enum"]))
            .map(|s| s.to_lowercase())
            .collect();
        let mut names = enum_names.clone();
        let description = variants
            .iter()
            .map(|v| text(&v["description"]))
            .collect::<Vec<_>>()
            .join("\n");
        let (mut unavailable, mut fallback) = (BTreeSet::new(), BTreeSet::new());
        for segment in description.split("The following selections") {
            if segment.contains("not available") {
                unavailable.extend(quoted(segment));
            } else if segment.contains("fallback") {
                fallback.extend(quoted(segment));
            }
        }
        names.extend(fallback.iter().cloned());
        names.extend(strings(&overrides["legacy_selections"][resource]));
        // Compatibility aliases (`selection_aliases` in spec/capability-overrides.json): a
        // published selection name that upstream renamed keeps routing to the dedicated
        // endpoint of its replacement.
        let aliases: BTreeMap<String, String> = overrides["selection_aliases"][resource]
            .as_object()
            .map(|m| {
                m.iter()
                    .map(|(k, v)| (k.to_lowercase(), text(v).to_lowercase()))
                    .collect()
            })
            .unwrap_or_default();
        names.extend(aliases.keys().cloned());
        let mut endpoints = Vec::new();
        let mut ordered_paths: Vec<_> = paths.iter().collect();
        ordered_paths.sort_by_key(|(p, _)| *p);
        for (path, item) in ordered_paths {
            if path.split('/').nth(1) != Some(resource) || path == &generic_path {
                continue;
            }
            let mut methods: Vec<_> = item.as_object().unwrap().iter().collect();
            methods.sort_by_key(|(m, _)| *m);
            for (method, op) in methods {
                if !["get", "post", "put", "patch", "delete"].contains(&method.as_str()) {
                    continue;
                }
                let hint = path.rsplit('/').next().unwrap();
                if hint.starts_with('{') {
                    continue;
                }
                let hint = overrides["endpoint_selection_overrides"][path]
                    .as_str()
                    .unwrap_or(hint)
                    .to_lowercase();
                names.insert(hint.clone());
                let mut raw_params = array(&item["parameters"]);
                raw_params.extend(array(&op["parameters"]));
                let content_types: BTreeSet<String> =
                    deref(spec, &op["responses"]["200"])["content"]
                        .as_object()
                        .map(|m| m.keys().cloned().collect())
                        .unwrap_or_default();
                let mut e = json!({"path":path,"method":method,"operation_id":op.get("operationId"),"description":op.get("description"),"stability":op.get("x-stability"),"selection_hint":hint,"standalone_only":text(&op["description"]).to_lowercase().contains("standalone"),"parameters":params(spec,raw_params),"response_content_types":content_types});
                e.as_object_mut()
                    .unwrap()
                    .extend(response_info(spec, op).as_object().unwrap().clone());
                endpoints.push(e);
            }
        }
        let mut selections = Vec::new();
        for name in names {
            let matching_name = aliases.get(&name).unwrap_or(&name);
            let matching: Vec<Value> = endpoints
                .iter()
                .filter(|e| text(&e["selection_hint"]) == matching_name.as_str())
                .cloned()
                .collect();
            let standalone = overrides["standalone_selections"][resource][&name]
                .as_bool()
                .unwrap_or_else(|| matching.iter().any(|e| e["standalone_only"] == true));
            let is_fallback = fallback.contains(&name) && matching.is_empty();
            let is_unavailable = unavailable.contains(&name) && matching.is_empty();
            let mut generic_ok =
                !generic.is_null() && enum_names.contains(&name) && !is_unavailable;
            if aliases.contains_key(&name)
                || matching
                    .iter()
                    .any(|e| strings(&e["response_content_types"]).contains("text/csv"))
            {
                generic_ok = false;
            }
            let endpoint_paths: BTreeSet<&str> =
                matching.iter().map(|e| text(&e["path"])).collect();
            let query: BTreeSet<String> = matching
                .iter()
                .flat_map(|e| array(&e["parameters"]))
                .filter(|p| p["in"] == "query")
                .map(|p| text(&p["name"]).to_owned())
                .collect();
            let required: BTreeSet<String> = matching
                .iter()
                .flat_map(|e| array(&e["parameters"]))
                .filter(|p| p["in"] == "path" && p["required"] == true)
                .map(|p| text(&p["name"]).to_owned())
                .collect();
            let mut s = json!({"name":name,"in_selection_enum":enum_names.contains(&name),"standalone_only":standalone,"fallback_to_v1":is_fallback,"unavailable_in_v2":is_unavailable,"endpoints":endpoint_paths,"query_parameters":query,"required_path_parameters":required});
            for k in [
                "response_schema_refs",
                "response_top_level_fields",
                "response_field_paths",
            ] {
                s[k] = union_field(&matching, k);
            }
            s["notes"] = overrides["selection_notes"][resource]
                .get(&name)
                .cloned()
                .unwrap_or(json!([]));
            s["can_use_generic_endpoint"] = json!(generic_ok);
            s["requires_direct_endpoint_only"] = json!(!generic_ok);
            for k in [
                "can_use_generic_endpoint",
                "requires_direct_endpoint_only",
                "standalone_only",
                "fallback_to_v1",
                "unavailable_in_v2",
            ] {
                if let Some(v) = overrides["selection_routing_overrides"][resource][&name].get(k) {
                    s[k] = v.clone();
                }
            }
            selections.push(s);
        }
        let gp = params(spec, array(&generic["parameters"]));
        let lookup = format!("/{resource}/lookup");
        let timestamp = format!("/{resource}/timestamp");
        let filter: Vec<_> = gp
            .iter()
            .filter(|p| {
                !["key", "comment", "selections", "id", "legacy"].contains(&text(&p["name"]))
            })
            .collect();
        resources.insert(resource.into(),json!({"generic_path":if generic.is_null(){None}else{Some(&generic_path)},"lookup_path":if paths.contains_key(&lookup){Some(&lookup)}else{None},"timestamp_path":if paths.contains_key(&timestamp){Some(&timestamp)}else{None},"selection_schema":schema_name,"selection_schema_ref":format!("#/components/schemas/{schema_name}"),"selections_accept_unknown_strings":variants.iter().any(|v|v.get("enum").is_none()),"selection_count":selections.len(),"generic_supports_legacy":gp.iter().any(|p|p["name"]=="legacy"),"generic_parameters":gp,"generic_filter_parameters":filter,"selections":selections,"endpoints":endpoints}));
    }
    json!({"spec":{"title":spec["info"]["title"],"version":spec["info"]["version"],"openapi":spec["openapi"],"source_file":"spec/torn-openapi-current.json"},"planner_notes":["Dedicated v2 endpoints take precedence over legacy selection descriptions.","Selection compatibility is not fully machine-readable; standalone selections are isolated and API errors can trigger request splitting."],"resources":resources})
}
// Gregorian civil date from Unix days, avoiding a date library in the tooling.
fn timestamp() -> String {
    let duration = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let seconds = duration.as_secs();
    let z = (seconds / 86400) as i64 + 719468;
    let era = z / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    y += i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z",
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60,
        duration.subsec_millis()
    )
}
pub fn run(root: &Path, input: Option<&Path>, check: bool) -> Result<()> {
    let spec = if let Some(path) = input {
        read_json(path)?
    } else {
        let bytes = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()?
            .get(SOURCE)
            .header("User-Agent", USER_AGENT)
            .send()?
            .error_for_status()?
            .bytes()?;
        serde_json::from_slice(&bytes)?
    };
    let version = text(&spec["info"]["version"]);
    if version.is_empty()
        || !version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return Err("Invalid spec version".into());
    }
    let caps = pretty(&generate(
        &spec,
        &read_json(&root.join("spec/capability-overrides.json"))?,
    ))?;
    output(&root.join("spec/capabilities.json"), &caps, check)?;
    if !check {
        let canonical = pretty(&spec)?;
        fs::write(root.join("spec/torn-openapi-current.json"), &canonical)?;
        let metadata = json!({"source_url":SOURCE,"current_version":version,"current_file":"spec/torn-openapi-current.json","sha256":format!("{:X}",Sha256::digest(&canonical)),"fetched_at_utc":timestamp(),"user_agent":USER_AGENT});
        fs::write(root.join("spec/metadata.json"), pretty(&metadata)?)?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_refresh_preserves_snapshot_and_provenance() {
        let dir = std::env::temp_dir().join(format!("torn-codegen-refresh-{}", std::process::id()));
        fs::create_dir_all(dir.join("spec")).unwrap();
        fs::copy(
            crate::root().join("spec/capability-overrides.json"),
            dir.join("spec/capability-overrides.json"),
        )
        .unwrap();
        let source = crate::root().join("spec/torn-openapi-current.json");
        run(&dir, Some(&source), false).unwrap();
        run(&dir, Some(&source), true).unwrap();
        let current = fs::read(dir.join("spec/torn-openapi-current.json")).unwrap();
        assert_eq!(current, fs::read(source).unwrap());
        let metadata = read_json(&dir.join("spec/metadata.json")).unwrap();
        assert_eq!(
            text(&metadata["sha256"]),
            format!("{:X}", Sha256::digest(&current))
        );
        assert!(text(&metadata["fetched_at_utc"]).ends_with('Z'));
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn names_are_normalized_without_prose_tombstones() {
        let caps = generate(
            &snapshot(),
            &read_json(&crate::root().join("spec/capability-overrides.json")).unwrap(),
        );
        for resource in caps["resources"].as_object().unwrap().values() {
            let names: Vec<_> = resource["selections"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| text(&s["name"]))
                .collect();
            assert_eq!(names.len(), names.iter().collect::<BTreeSet<_>>().len());
            assert!(names.iter().all(|s| *s == s.to_lowercase()));
        }
        for (resource, name) in [
            ("faction", "armorynews"),
            ("company", "details"),
            ("torn", "rankedwarreport"),
        ] {
            assert!(
                !caps["resources"][resource]["selections"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|s| s["name"] == name)
            );
        }
    }
    fn snapshot() -> Value {
        read_json(&crate::root().join("spec/torn-openapi-current.json")).unwrap()
    }
    fn selections<'a>(caps: &'a Value, resource: &str, name: &str) -> &'a Value {
        caps["resources"][resource]["selections"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["name"] == name)
            .unwrap()
    }
    #[test]
    fn pinned_capabilities_match() {
        let caps = generate(
            &snapshot(),
            &read_json(&crate::root().join("spec/capability-overrides.json")).unwrap(),
        );
        assert_eq!(
            pretty(&caps).unwrap(),
            fs::read(crate::root().join("spec/capabilities.json")).unwrap()
        );
    }
    #[test]
    fn snapshot_provenance_matches() {
        let m = read_json(&crate::root().join("spec/metadata.json")).unwrap();
        let bytes = fs::read(crate::root().join(text(&m["current_file"]))).unwrap();
        assert_eq!(format!("{:X}", Sha256::digest(&bytes)), text(&m["sha256"]));
        assert_eq!(snapshot()["info"]["version"], m["current_version"]);
    }
    #[test]
    fn overrides_and_v2_precedence() {
        let caps = generate(
            &snapshot(),
            &json!({"endpoint_selection_overrides":{"/user/profile":"customprofile"},"standalone_selections":{"user":{"customprofile":true}},"selection_notes":{"user":{"customprofile":["Explicit routing policy"]}},"selection_routing_overrides":{"user":{"customprofile":{"can_use_generic_endpoint":false,"requires_direct_endpoint_only":true}}}}),
        );
        let custom = selections(&caps, "user", "customprofile");
        assert_eq!(custom["endpoints"], json!(["/user/profile"]));
        assert_eq!(custom["standalone_only"], true);
        assert_eq!(custom["notes"], json!(["Explicit routing policy"]));
        assert_eq!(custom["can_use_generic_endpoint"], false);
        assert_eq!(
            selections(&caps, "user", "networth")["fallback_to_v1"],
            false
        );
        // user.bazaar is native v2; torn competition still falls back to v1.
        assert_eq!(selections(&caps, "user", "bazaar")["fallback_to_v1"], false);
        assert_eq!(
            selections(&caps, "torn", "competition")["fallback_to_v1"],
            true
        );
    }
    #[test]
    fn csv_and_compatibility_routes_are_direct() {
        let caps = generate(
            &snapshot(),
            &read_json(&crate::root().join("spec/capability-overrides.json")).unwrap(),
        );
        for r in ["company", "user", "faction"] {
            assert_eq!(
                selections(&caps, r, "snapshot")["can_use_generic_endpoint"],
                false
            );
        }
        for n in [
            "lookup",
            "timestamp",
            "applications",
            "companies",
            "employees",
            "profile",
            "stock",
        ] {
            assert_eq!(
                selections(&caps, "company", n)["requires_direct_endpoint_only"],
                true
            );
        }
        // `selection_aliases`: renamed selection names keep the replacement's endpoints but
        // never join generic batches (upstream no longer accepts them there).
        for (resource, alias, target) in [
            ("user", "itemmod", "itemmods"),
            ("faction", "dirtbombs", "dirtybombs"),
        ] {
            let alias = selections(&caps, resource, alias);
            assert_eq!(
                alias["endpoints"],
                selections(&caps, resource, target)["endpoints"]
            );
            assert_eq!(alias["in_selection_enum"], false);
            assert_eq!(alias["can_use_generic_endpoint"], false);
        }
        assert_eq!(
            selections(&caps, "faction", "armor")["unavailable_in_v2"],
            true
        );
    }
    #[test]
    fn every_dedicated_operation_is_present() {
        let spec = snapshot();
        let caps = generate(&spec, &json!({}));
        let observed: BTreeSet<(String, String)> = caps["resources"]
            .as_object()
            .unwrap()
            .values()
            .flat_map(|r| array(&r["endpoints"]))
            .map(|e| (text(&e["path"]).into(), text(&e["method"]).into()))
            .collect();
        let expected: BTreeSet<(String, String)> = spec["paths"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(p, _)| p.matches('/').count() > 1)
            .flat_map(|(p, item)| {
                item.as_object()
                    .unwrap()
                    .keys()
                    .filter(|m| ["get", "post", "put", "patch", "delete"].contains(&m.as_str()))
                    .map(|m| (p.clone(), m.clone()))
            })
            .collect();
        assert_eq!(observed, expected);
    }
}
