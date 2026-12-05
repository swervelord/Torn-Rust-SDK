use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;
use torn_sdk::CapabilitiesDocument;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TypingClass {
    StrictTyped,
    TypedWithExtra,
    DynamicFacade,
    RawOnly,
    MissingSchema,
    SchemaExistsButNotWired,
}

impl TypingClass {
    pub fn label(&self) -> &'static str {
        match self {
            Self::StrictTyped => "strict typed",
            Self::TypedWithExtra => "typed with extra",
            Self::DynamicFacade => "dynamic facade",
            Self::RawOnly => "raw-only",
            Self::MissingSchema => "missing schema",
            Self::SchemaExistsButNotWired => "schema exists but not wired",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SelectionTyping {
    pub resource: String,
    pub selection: String,
    pub class: TypingClass,
    pub helper: Option<String>,
    pub return_type: Option<String>,
    pub schema_refs: Vec<String>,
    pub missing_schema_refs: Vec<String>,
    pub notes: Vec<String>,
}

impl SelectionTyping {
    pub fn key(&self) -> String {
        format!("{}.{}", self.resource, self.selection)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TypingGapReport {
    pub total_selections: usize,
    pub typed_helpers: usize,
    pub resources: BTreeMap<String, ResourceTypingSummary>,
    pub selections: Vec<SelectionTyping>,
    /// Generated model fields that are untyped JSON (`Schema.field`). Only fields the
    /// spec leaves without a schema or documents as open maps may appear here.
    pub untyped_generated_fields: Vec<String>,
}

#[allow(dead_code)]
impl TypingGapReport {
    pub fn class_counts(&self) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for selection in &self.selections {
            *counts
                .entry(selection.class.label().to_string())
                .or_insert(0) += 1;
        }
        counts
    }

    pub fn missing_helpers(&self) -> Vec<&SelectionTyping> {
        self.selections
            .iter()
            .filter(|selection| selection.helper.is_none())
            .collect()
    }

    pub fn unexpected_raw_helpers(&self) -> Vec<&SelectionTyping> {
        self.selections
            .iter()
            .filter(|selection| {
                matches!(selection.class, TypingClass::RawOnly)
                    && selection
                        .helper
                        .as_deref()
                        .is_some_and(|helper| !helper.ends_with("_raw"))
            })
            .collect()
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ResourceTypingSummary {
    pub total: usize,
    pub typed_helpers: usize,
    pub classes: BTreeMap<String, usize>,
}

#[derive(Debug, Clone)]
struct HelperInfo {
    method: String,
    return_type: String,
}

#[derive(Debug, Clone, Default)]
struct ModelAnalysis {
    has_extra: bool,
    has_dynamic: bool,
    missing_model: bool,
}

#[derive(Debug, Clone)]
struct TypeBlock {
    body: String,
    alias_target: Option<String>,
}

/// Generated struct fields typed as raw JSON (`serde_json::Value`, maps or lists of it).
pub fn untyped_generated_fields(
    root: impl AsRef<Path>,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let source = fs::read_to_string(root.as_ref().join("src/models/generated/openapi.rs"))?;
    let mut fields = Vec::new();
    let mut current: Option<String> = None;
    let mut wire: Option<String> = None;
    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("pub struct ") {
            current = rest.split([' ', '{']).next().map(str::to_string);
        } else if trimmed == "}" {
            current = None;
        } else if let Some(rest) = trimmed.strip_prefix("#[serde(rename = \"") {
            wire = rest.split('"').next().map(str::to_string);
        } else if trimmed.starts_with("pub ") && trimmed.contains("serde_json::Value") {
            if let (Some(schema), Some(name)) = (&current, &wire) {
                fields.push(format!("{schema}.{name}"));
            }
        }
    }
    fields.sort();
    Ok(fields)
}

pub fn load_report(root: impl AsRef<Path>) -> Result<TypingGapReport, Box<dyn std::error::Error>> {
    let root = root.as_ref();
    let capabilities_path = root.join("spec").join("capabilities.json");
    let openapi_path = root.join("spec").join("torn-openapi-current.json");
    let capabilities = CapabilitiesDocument::from_path(&capabilities_path)?;
    let schema_names = openapi_schema_names(&openapi_path)?;
    let helpers = wrapper_helpers(root)?;
    let models = model_blocks(root)?;

    let mut selections = Vec::new();
    let mut resources = BTreeMap::<String, ResourceTypingSummary>::new();

    for (resource, capabilities) in capabilities.resources {
        for capability in capabilities.selections {
            let key = format!("{}.{}", resource, capability.name);
            let schema_refs = capability.response_schema_refs;
            let missing_schema_refs = missing_schema_refs(&schema_refs, &schema_names);
            let helper = helpers.get(&key);
            let model = helper
                .map(|helper| analyze_model(&helper.return_type, &models))
                .unwrap_or_default();

            let class = classify(helper, &schema_refs, &missing_schema_refs, &model);
            let mut notes = capability.notes;
            if model.has_extra {
                notes.push("manual model preserves unknown fields in extra".to_string());
            }
            if model.has_dynamic {
                notes.push("manual model contains dynamic JSON or open union fields".to_string());
            }
            if model.missing_model {
                notes.push(
                    "wrapper return type was not found in manual/generated models".to_string(),
                );
            }
            if !missing_schema_refs.is_empty() {
                notes.push(
                    "capability response schema reference is absent from OpenAPI components"
                        .to_string(),
                );
            }
            if schema_refs.is_empty() {
                notes.push("capability selection has no response schema reference".to_string());
            }

            let selection = SelectionTyping {
                resource: resource.clone(),
                selection: capability.name,
                class,
                helper: helper.map(|helper| helper.method.clone()),
                return_type: helper.map(|helper| helper.return_type.clone()),
                schema_refs,
                missing_schema_refs,
                notes,
            };
            let summary = resources.entry(resource.clone()).or_default();
            summary.total += 1;
            if selection.helper.is_some() {
                summary.typed_helpers += 1;
            }
            *summary
                .classes
                .entry(selection.class.label().to_string())
                .or_insert(0) += 1;
            selections.push(selection);
        }
    }

    selections.sort_by_key(|a| a.key());
    let total_selections = selections.len();
    let typed_helpers = selections
        .iter()
        .filter(|selection| selection.helper.is_some())
        .count();

    Ok(TypingGapReport {
        total_selections,
        typed_helpers,
        resources,
        selections,
        untyped_generated_fields: untyped_generated_fields(root)?,
    })
}

fn classify(
    helper: Option<&HelperInfo>,
    schema_refs: &[String],
    missing_schema_refs: &[String],
    model: &ModelAnalysis,
) -> TypingClass {
    let Some(helper) = helper else {
        if !schema_refs.is_empty() && missing_schema_refs.is_empty() {
            return TypingClass::SchemaExistsButNotWired;
        }
        return TypingClass::MissingSchema;
    };

    if helper.return_type == "RawSelectionBundle" {
        return TypingClass::RawOnly;
    }
    if schema_refs.is_empty() || !missing_schema_refs.is_empty() {
        return TypingClass::MissingSchema;
    }
    if model.missing_model {
        return TypingClass::SchemaExistsButNotWired;
    }
    if model.has_dynamic {
        return TypingClass::DynamicFacade;
    }
    if model.has_extra {
        return TypingClass::TypedWithExtra;
    }
    TypingClass::StrictTyped
}

fn openapi_schema_names(path: &Path) -> Result<BTreeSet<String>, Box<dyn std::error::Error>> {
    let spec: Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let schemas = spec
        .pointer("/components/schemas")
        .and_then(Value::as_object)
        .ok_or_else(|| format!("{} does not contain components.schemas", path.display()))?;
    Ok(schemas.keys().cloned().collect())
}

fn missing_schema_refs(refs: &[String], schema_names: &BTreeSet<String>) -> Vec<String> {
    refs.iter()
        .filter(|schema_ref| {
            schema_ref
                .strip_prefix("#/components/schemas/")
                .is_none_or(|name| !schema_names.contains(name))
        })
        .cloned()
        .collect()
}

fn wrapper_helpers(
    root: &Path,
) -> Result<BTreeMap<String, HelperInfo>, Box<dyn std::error::Error>> {
    let mut helpers = BTreeMap::<String, HelperInfo>::new();
    let wrapper_dir = root.join("src").join("wrapper");
    for resource in [
        "company", "faction", "forum", "key", "market", "property", "racing", "torn", "user",
    ] {
        let content = fs::read_to_string(wrapper_dir.join(format!("{resource}.rs")))?;
        let lines = content.lines().collect::<Vec<_>>();
        for (index, line) in lines.iter().enumerate() {
            if !line.contains("Typed helper for") {
                continue;
            }
            let Some(selection) = documented_selection(line, resource) else {
                continue;
            };
            let signature = collect_signature(&lines[index + 1..]);
            let Some(method) = parse_method_name(&signature) else {
                continue;
            };
            let Some(return_type) = parse_result_type(&signature) else {
                continue;
            };
            let key = format!("{resource}.{selection}");
            let helper = HelperInfo {
                method,
                return_type,
            };
            match helpers.get(&key) {
                Some(existing) if existing.method == selection => {}
                Some(_) if helper.method == selection => {
                    helpers.insert(key, helper);
                }
                None => {
                    helpers.insert(key, helper);
                }
                Some(_) => {}
            }
        }
    }
    Ok(helpers)
}

fn documented_selection(line: &str, resource: &str) -> Option<String> {
    let mut rest = line;
    while let Some(start) = rest.find('`') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('`') else {
            break;
        };
        let token = &rest[..end];
        if let Some(selection) = token.strip_prefix(&format!("{resource}.")) {
            return Some(selection.to_string());
        }
        rest = &rest[end + 1..];
    }
    None
}

fn collect_signature(lines: &[&str]) -> String {
    let mut signature = String::new();
    for line in lines.iter().take(20) {
        signature.push_str(line.trim());
        signature.push(' ');
        if line.contains('{') {
            break;
        }
    }
    signature
}

fn parse_method_name(signature: &str) -> Option<String> {
    signature
        .split("pub async fn ")
        .nth(1)
        .and_then(|rest| rest.split('(').next())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(ToOwned::to_owned)
}

fn parse_result_type(signature: &str) -> Option<String> {
    let rest = signature.split("Result<").nth(1)?;
    let mut depth = 0usize;
    let mut result = String::new();
    for character in rest.chars() {
        match character {
            '<' => {
                depth += 1;
                result.push(character);
            }
            '>' if depth > 0 => {
                depth -= 1;
                result.push(character);
            }
            ',' if depth == 0 => break,
            character => result.push(character),
        }
    }
    Some(result.trim().to_string())
}

fn model_blocks(root: &Path) -> Result<BTreeMap<String, TypeBlock>, Box<dyn std::error::Error>> {
    let mut blocks = BTreeMap::new();
    let manual_dir = root.join("src").join("models").join("manual");
    for entry in fs::read_dir(manual_dir)? {
        let path = entry?.path();
        if path.extension().and_then(|value| value.to_str()) != Some("rs") {
            continue;
        }
        let content = fs::read_to_string(path)?;
        collect_type_blocks(&content, &mut blocks);
    }

    let generated_dir = root.join("src").join("models").join("generated");
    for entry in fs::read_dir(generated_dir)? {
        let path = entry?.path();
        if path.extension().and_then(|value| value.to_str()) != Some("rs") {
            continue;
        }
        let content = fs::read_to_string(path)?;
        collect_type_blocks(&content, &mut blocks);
    }

    Ok(blocks)
}

fn collect_type_blocks(content: &str, blocks: &mut BTreeMap<String, TypeBlock>) {
    let lines = content.lines().collect::<Vec<_>>();
    let mut index = 0usize;
    while index < lines.len() {
        let line = lines[index].trim();
        if let Some(name) = line.strip_prefix("pub type ").and_then(|rest| {
            rest.split([' ', '='])
                .next()
                .filter(|name| !name.is_empty())
                .map(ToOwned::to_owned)
        }) {
            let declaration = line.to_string();
            let alias_target = declaration
                .split('=')
                .nth(1)
                .map(|rest| rest.trim().trim_end_matches(';').to_string());
            blocks.insert(
                name,
                TypeBlock {
                    body: declaration,
                    alias_target,
                },
            );
        } else if line.starts_with("pub struct ") || line.starts_with("pub enum ") {
            if let Some(name) = line.split_whitespace().nth(2) {
                let name = name.trim_end_matches('{').trim_end_matches(';').to_string();
                let body = collect_braced_block(&lines[index..]);
                blocks.insert(
                    name,
                    TypeBlock {
                        body,
                        alias_target: None,
                    },
                );
            }
        }
        index += 1;
    }
}

fn collect_braced_block(lines: &[&str]) -> String {
    let mut body = String::new();
    let mut opened = false;
    let mut depth = 0isize;
    for line in lines {
        for character in line.chars() {
            if character == '{' {
                opened = true;
                depth += 1;
            } else if character == '}' {
                depth -= 1;
            }
        }
        body.push_str(line);
        body.push('\n');
        if opened && depth <= 0 {
            break;
        }
    }
    body
}

fn analyze_model(return_type: &str, blocks: &BTreeMap<String, TypeBlock>) -> ModelAnalysis {
    let mut visited = BTreeSet::new();
    analyze_type(return_type, blocks, &mut visited)
}

fn analyze_type(
    type_name: &str,
    blocks: &BTreeMap<String, TypeBlock>,
    visited: &mut BTreeSet<String>,
) -> ModelAnalysis {
    let type_name = unwrap_type_name(type_name);
    if !visited.insert(type_name.clone()) {
        return ModelAnalysis::default();
    }
    let Some(block) = blocks.get(&type_name) else {
        return ModelAnalysis {
            missing_model: true,
            ..ModelAnalysis::default()
        };
    };
    if let Some(alias_target) = &block.alias_target {
        return analyze_type(alias_target, blocks, visited);
    }

    let mut analysis = ModelAnalysis {
        has_extra: block.body.contains("extra:"),
        has_dynamic: block.body.contains("DynamicValue")
            || block.body.contains("Unknown(")
            || block.body.contains("Raw(")
            || block.body.contains("serde_json::Value")
            || block.body.contains(": Value")
            || block.body.contains("<Value")
            || block.body.contains("(Value"),
        missing_model: false,
    };

    for referenced in referenced_type_names(&block.body) {
        let nested = analyze_type(&referenced, blocks, visited);
        analysis.has_extra |= nested.has_extra;
        analysis.has_dynamic |= nested.has_dynamic;
    }

    analysis
}

fn unwrap_type_name(type_name: &str) -> String {
    type_name
        .trim()
        .trim_start_matches("Option<")
        .trim_start_matches("Vec<")
        .trim_start_matches("BTreeMap<String,")
        .trim_end_matches('>')
        .trim()
        .to_string()
}

fn referenced_type_names(body: &str) -> BTreeSet<String> {
    let ignored = [
        "BTreeMap", "Box", "Option", "Result", "String", "Vec", "Value",
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    let mut names = BTreeSet::new();
    let mut token = String::new();

    for character in body.chars().chain(std::iter::once(' ')) {
        if character == '_' || character.is_ascii_alphanumeric() {
            token.push(character);
            continue;
        }
        if token
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_uppercase())
            && !ignored.contains(token.as_str())
            && token != "Self"
        {
            names.insert(token.clone());
        }
        token.clear();
    }

    names
}
