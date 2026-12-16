use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn object(v: &Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}
fn array(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
fn truth(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
fn string(v: &Value) -> String {
    v.as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| v.to_string())
}
fn quoted(s: &str) -> String {
    serde_json::to_string(s).unwrap()
}
/// Spells out a trailing plus or minus, so `A+` and `A-` get distinct variant names.
fn spell_sign(s: &str) -> String {
    if let Some(head) = s.strip_suffix('+') {
        format!("{head} plus")
    } else if let Some(head) = s.strip_suffix('-') {
        format!("{head} minus")
    } else {
        s.to_string()
    }
}
pub fn pascal(s: &str) -> String {
    let mut result = String::new();
    for word in s
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
    {
        let mut chars = word.chars();
        result.extend(chars.next().unwrap().to_uppercase());
        result.extend(chars);
    }
    if result.is_empty() {
        result = "Empty".into();
    }
    if result.starts_with(|c: char| c.is_ascii_digit()) {
        result.insert_str(0, "Value");
    }
    result
}
fn field_name(s: &str) -> String {
    let mut result = String::new();
    let mut previous = ' ';
    for original in s.chars() {
        let c = if original.is_ascii_alphanumeric() || original == '_' {
            original
        } else {
            '_'
        };
        if c.is_ascii_uppercase() && (previous.is_ascii_lowercase() || previous.is_ascii_digit()) {
            result.push('_');
        }
        result.push(c.to_ascii_lowercase());
        previous = c;
    }
    if result.starts_with(|c: char| c.is_ascii_digit()) {
        result.insert_str(0, "field_");
    }
    if ["self", "super", "crate"].contains(&result.as_str()) {
        result.push('_');
    } else if [
        "type", "ref", "match", "enum", "struct", "fn", "mod", "pub", "use", "where", "move",
        "loop", "in", "as", "async", "await", "dyn", "impl", "trait", "const", "static", "return",
        "box", "abstract", "virtual", "override", "final", "try", "let", "mut", "unsafe", "extern",
        "break", "continue", "for", "if", "else", "while", "true", "false",
    ]
    .contains(&result.as_str())
    {
        result.insert_str(0, "r#");
    }
    result
}
/// One entry of `spec/shared/spec-overrides.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct SpecOverride {
    pub schema: String,
    /// Dot-separated path of inline object properties (arrays descend into their items) under
    /// `schema` that holds `property`; resolved to the generated inline struct name.
    pub within: Option<String>,
    pub property: String,
    /// `optional`, `nullable`, `optional_nullable`, `wire_name` or `type`.
    pub change: String,
    /// `wire_name` changes: the property name Torn actually sends.
    pub wire_name: Option<String>,
    /// `type` changes: the schema that replaces the property's spec schema.
    pub schema_override: Option<Value>,
}

impl SpecOverride {
    fn key(&self) -> String {
        format!("{}.{}", self.schema, self.property)
    }
    fn default_fn(&self) -> String {
        format!(
            "spec_override_{}_{}",
            field_name(&self.schema).trim_start_matches("r#"),
            field_name(&self.property).trim_start_matches("r#")
        )
    }
}

/// Rewrites `within` overrides to the generated name of the inline struct they target:
/// `{schema}{Pascal(step)}` per property step, plus `Item` when the step is an array.
fn resolve_within(
    spec: &Value,
    overrides: &[SpecOverride],
) -> Result<Vec<SpecOverride>, Box<dyn std::error::Error>> {
    overrides
        .iter()
        .map(|o| {
            let Some(within) = &o.within else {
                return Ok(o.clone());
            };
            let mut node = &spec["components"]["schemas"][&o.schema];
            let mut name = o.schema.clone();
            for step in within.split('.') {
                node = &node["properties"][step];
                name = format!("{name}{}", pascal(step));
                if node["type"] == "array" {
                    node = &node["items"];
                    name.push_str("Item");
                }
                if !node.is_object() || node.get("$ref").is_some() {
                    return Err(format!(
                        "spec override {}.{within} is not an inline object path",
                        o.schema
                    )
                    .into());
                }
            }
            Ok(SpecOverride {
                schema: name,
                within: None,
                ..o.clone()
            })
        })
        .collect()
}

/// Parses `spec/shared/spec-overrides.json`.
pub fn parse_overrides(document: &Value) -> Result<Vec<SpecOverride>, Box<dyn std::error::Error>> {
    let mut result = Vec::new();
    for entry in array(&document["overrides"]) {
        let field = |name: &str| -> Result<String, Box<dyn std::error::Error>> {
            entry[name]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("spec override is missing '{name}': {entry}").into())
        };
        let change = field("change")?;
        let (mut wire_name, mut schema_override) = (None, None);
        match change.as_str() {
            "optional" | "nullable" | "optional_nullable" => {}
            "wire_name" => {
                let name = field("wire_name")?;
                if name.is_empty() {
                    return Err(format!("spec override has an empty 'wire_name': {entry}").into());
                }
                wire_name = Some(name);
            }
            "type" => {
                let schema = &entry["schema_override"];
                if !schema.is_object() {
                    return Err(
                        format!("spec override is missing 'schema_override': {entry}").into(),
                    );
                }
                schema_override = Some(schema.clone());
            }
            _ => return Err(format!("unsupported spec override change '{change}'").into()),
        }
        result.push(SpecOverride {
            schema: field("schema")?,
            within: entry["within"].as_str().map(str::to_owned),
            property: field("property")?,
            change,
            wire_name,
            schema_override,
        });
    }
    Ok(result)
}

/// One entry of `spec/deprecated-aliases.json`: a public generated type name that a spec bump
/// renamed or removed, kept as a `#[deprecated]` type alias of its replacement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeprecatedAlias {
    pub alias: String,
    pub target: String,
    pub since: String,
    pub note: String,
}

/// Parses `spec/deprecated-aliases.json`.
pub fn parse_aliases(document: &Value) -> Result<Vec<DeprecatedAlias>, Box<dyn std::error::Error>> {
    let mut result = Vec::new();
    for entry in array(&document["aliases"]) {
        let field = |name: &str| -> Result<String, Box<dyn std::error::Error>> {
            entry[name]
                .as_str()
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| format!("deprecated alias is missing '{name}': {entry}").into())
        };
        result.push(DeprecatedAlias {
            alias: field("alias")?,
            target: field("target")?,
            since: field("since")?,
            note: field("note")?,
        });
    }
    Ok(result)
}

pub struct Generator<'a> {
    schemas: &'a Value,
    pending: Map<String, Value>,
    definitions: BTreeMap<String, String>,
    overrides: Vec<SpecOverride>,
    applied_overrides: BTreeSet<String>,
    relaxed_functions: BTreeMap<String, String>,
    /// `impl` blocks with the spec-name accessors of `wire_name` overrides, keyed by type.
    alias_accessors: BTreeMap<String, String>,
}
impl<'a> Generator<'a> {
    pub fn new(spec: &'a Value) -> Self {
        Self {
            schemas: &spec["components"]["schemas"],
            pending: Map::new(),
            definitions: BTreeMap::new(),
            overrides: Vec::new(),
            applied_overrides: BTreeSet::new(),
            relaxed_functions: BTreeMap::new(),
            alias_accessors: BTreeMap::new(),
        }
    }

    fn merged(&self, s: &Value) -> Value {
        if let Some(r) = s["$ref"].as_str() {
            return self.merged(&self.schemas[r.rsplit('/').next().unwrap()]);
        }
        if s.get("allOf").is_none() {
            return s.clone();
        }
        let mut properties = Map::new();
        let mut required = Vec::new();
        for part in array(&s["allOf"]) {
            let part = self.merged(&part);
            properties.extend(object(&part["properties"]));
            required.extend(array(&part["required"]));
        }
        json!({"type":"object","properties":properties,"required":required})
    }
    pub fn type_for(&mut self, s: &Value, name: &str) -> String {
        if let Some(r) = s["$ref"].as_str() {
            return r.rsplit('/').next().unwrap().into();
        }
        let mut s = if s.get("allOf").is_some() {
            self.merged(s)
        } else {
            s.clone()
        };
        let union = array(s.get("oneOf").unwrap_or(&s["anyOf"]));
        if !union.is_empty() {
            let nonnull: Vec<_> = union
                .iter()
                .filter(|p| p["type"] != "null")
                .cloned()
                .collect();
            if nonnull.len() != union.len() {
                let inner = if nonnull.len() == 1 {
                    self.type_for(&nonnull[0], name)
                } else {
                    self.type_for(&json!({"oneOf":nonnull}), name)
                };
                return format!("Option<{inner}>");
            }
        }
        if truth(&s["nullable"]) {
            s.as_object_mut().unwrap().remove("nullable");
            return format!("Option<{}>", self.type_for(&s, name));
        }
        let kind = s["type"].as_str().unwrap_or("");
        if truth(&s["enum"]) || !union.is_empty() || kind == "object" && truth(&s["properties"]) {
            let mut candidate = name.to_owned();
            let mut n = 2;
            while self.pending.get(&candidate).is_some_and(|old| old != &s) {
                candidate = format!("{name}{n}");
                n += 1;
            }
            self.pending.insert(candidate.clone(), s);
            return candidate;
        }
        match kind {
            "array" => format!(
                "Vec<{}>",
                self.type_for(&s["items"], &format!("{name}Item"))
            ),
            "object" => {
                let additional = if s["additionalProperties"].is_object() {
                    s["additionalProperties"].clone()
                } else {
                    json!({})
                };
                format!(
                    "BTreeMap<String, {}>",
                    self.type_for(&additional, &format!("{name}Value"))
                )
            }
            "string" => "String".into(),
            "integer" => "i64".into(),
            "number" => "f64".into(),
            "boolean" => "bool".into(),
            "null" => "()".into(),
            _ => "serde_json::Value".into(),
        }
    }
    fn specificity(&self, s: &Value) -> f64 {
        let s = self.merged(s);
        if s["type"] == "array" {
            self.specificity(&s["items"])
        } else {
            array(&s["required"]).len() as f64 + object(&s["properties"]).len() as f64 / 1000.0
        }
    }
    /// Specificity of an object's property schemas (for unions of same-shaped envelopes).
    fn nested_specificity(&self, s: &Value) -> f64 {
        let s = self.merged(s);
        object(&s["properties"])
            .values()
            .map(|p| self.specificity(p))
            .sum()
    }
    /// Property names of an object whose properties are all arrays (a list envelope).
    fn list_envelope(&self, s: &Value) -> BTreeSet<String> {
        let properties = object(&self.merged(s)["properties"]);
        if properties
            .values()
            .all(|p| self.merged(p)["type"] == "array")
        {
            properties.keys().cloned().collect()
        } else {
            BTreeSet::new()
        }
    }
    fn width(&self, s: &Value, depth: usize) -> usize {
        if depth > 20 {
            return 1;
        }
        let s = self.merged(s);
        match s["type"].as_str() {
            Some("object") => object(&s["properties"])
                .values()
                .map(|v| self.width(v, depth + 1))
                .sum(),
            Some("array" | "string") => 3,
            _ => {
                let choices = array(s.get("oneOf").unwrap_or(&s["anyOf"]));
                if choices.is_empty() {
                    1
                } else {
                    choices
                        .iter()
                        .map(|v| self.width(v, depth + 1))
                        .max()
                        .unwrap()
                        + 1
                }
            }
        }
    }
    fn definition(&mut self, name: &str, s: &Value) -> String {
        let s = self.merged(s);
        let values = array(&s["enum"]);
        if !values.is_empty() {
            // Open enums: `Unknown(raw)` is reserved for values outside the
            // pinned spec, so a spec value literally named "Unknown" becomes `UnknownValue`.
            let mut seen = BTreeSet::from(["Unknown".to_string()]);
            let variants: Vec<_> = values
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let mut variant = pascal(&spell_sign(&string(v)));
                    if variant == "Unknown" {
                        variant = "UnknownValue".into();
                    }
                    if seen.contains(&variant) {
                        variant.push_str(&i.to_string());
                    }
                    seen.insert(variant.clone());
                    (variant, v)
                })
                .collect();
            let (macro_name, render): (&str, fn(&Value) -> String) = if s["type"] == "integer" {
                ("open_int_enum", |v| v.to_string())
            } else {
                ("open_str_enum", |v| quoted(&string(v)))
            };
            let mut lines = vec![format!("crate::{macro_name}! {{"), format!("    {name} {{")];
            for (v, value) in variants {
                lines.push(format!("        {v} => {},", render(value)));
            }
            lines.extend(["    }".into(), "}".into()]);
            return lines.join("\n");
        }
        let mut union = array(s.get("oneOf").unwrap_or(&s["anyOf"]));
        if !union.is_empty() {
            union.sort_by(|a, b| {
                self.specificity(b)
                    .partial_cmp(&self.specificity(a))
                    .unwrap()
            });
            // List envelopes with the same property names (`{honors: [basic]}` vs
            // `{honors: [detailed]}`) are ordered by what their lists hold, so the richer item
            // shape is tried before the one that would also accept it by ignoring fields.
            let names = self.list_envelope(&union[0]);
            if !names.is_empty() && union.iter().all(|part| self.list_envelope(part) == names) {
                union.sort_by(|a, b| {
                    self.nested_specificity(b)
                        .partial_cmp(&self.nested_specificity(a))
                        .unwrap()
                });
            }
            // Untagged unions decode with per-variant JSON-path diagnostics. Every
            // union is open: tolerant decoding keeps a payload that matches no known
            // variant as `Unknown(value)`; strict decoding reports it.
            let mut lines = vec![
                "crate::open_untagged_union! {".to_string(),
                format!("    {name} {{"),
            ];
            for (i, part) in union.iter().enumerate() {
                let mut ty = self.type_for(part, &format!("{name}Variant{}", i + 1));
                if self.merged(part)["type"] == "object" && self.width(part, 0) > 16 {
                    ty = format!("Box<{ty}>");
                }
                lines.push(format!("        Variant{}({ty}),", i + 1));
            }
            lines.extend(["    }".into(), "}".into()]);
            return lines.join("\n");
        }
        let mut properties = object(&s["properties"]);
        // Required names without schemas still have presence and lossless JSON semantics.
        for key in array(&s["required"]).iter().filter_map(Value::as_str) {
            properties
                .entry(key.to_owned())
                .or_insert_with(|| json!({}));
        }
        // Spec overrides: relax properties proven wrong by the live sweep.
        let mut required = array(&s["required"]);
        let mut relaxed = BTreeMap::new();
        let mut wire_names = BTreeMap::new();
        for spec_override in self.overrides.iter().filter(|o| o.schema == name) {
            if !properties.contains_key(&spec_override.property) {
                continue;
            }
            self.applied_overrides.insert(spec_override.key());
            if let Some(schema) = &spec_override.schema_override {
                properties.insert(spec_override.property.clone(), schema.clone());
                continue;
            }
            if let Some(wire) = &spec_override.wire_name {
                wire_names.insert(spec_override.property.clone(), wire.clone());
                continue;
            }
            if spec_override.change != "nullable" {
                required.retain(|r| r.as_str() != Some(spec_override.property.as_str()));
            }
            relaxed.insert(spec_override.property.clone(), spec_override.clone());
        }
        let mut accessors = Vec::new();
        if s["type"] == "object" && !properties.is_empty() {
            let mut lines = vec![
                "#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]".into(),
                format!("pub struct {name} {{"),
            ];
            for (key, part) in properties {
                let mut ty = self.type_for(&part, &format!("{name}{}", pascal(&key)));
                let relaxed_override = relaxed.get(&key);
                if relaxed_override.is_some_and(|o| o.change == "nullable")
                    && !ty.starts_with("Option<")
                {
                    ty = format!("Option<{ty}>");
                }
                if !required.contains(&Value::String(key.clone())) {
                    if !ty.starts_with("Option<") {
                        ty = format!("Option<{ty}>");
                    }
                    if let Some(spec_override) = relaxed_override {
                        let function = spec_override.default_fn();
                        self.relaxed_functions.insert(
                            function.clone(),
                            format!(
                                "fn {function}<T: Default>() -> T {{\n    crate::models::support::note_relaxed_field({});\n    T::default()\n}}",
                                quoted(&spec_override.key())
                            ),
                        );
                        lines.push(format!(
                            "    #[serde(default = \"{function}\", skip_serializing_if = \"Option::is_none\")]"
                        ));
                    } else {
                        lines.push(
                            "    #[serde(default, skip_serializing_if = \"Option::is_none\")]"
                                .into(),
                        );
                    }
                } else if ty == "serde_json::Value" {
                    lines.push(
                        "    #[serde(deserialize_with = \"Deserialize::deserialize\")]".into(),
                    );
                } else if ty.starts_with("Option<") {
                    lines.push(
                        "    #[serde(deserialize_with = \"deserialize_required_nullable\")]".into(),
                    );
                }
                if let Some(wire) = wire_names.get(&key) {
                    // `wire_name`: decode both names, serialize the wire name, and
                    // expose the property under both names (field + accessor).
                    lines.push(format!(
                        "    #[serde(rename = {}, alias = {})]",
                        quoted(wire),
                        quoted(&key)
                    ));
                    lines.push(format!(
                        "    /// Sent by Torn as `{wire}` (spec name `{key}`, `wire_name` override); also available as [`{name}::{}`].",
                        field_name(wire).trim_start_matches("r#")
                    ));
                    let accessor = field_name(wire);
                    accessors.push(format!(
                        "    /// The `{key}` property under its wire name `{wire}` (`wire_name` override).\n    pub fn {accessor}(&self) -> &{ty} {{\n        &self.{}\n    }}",
                        field_name(&key)
                    ));
                } else {
                    lines.push(format!("    #[serde(rename = {})]", quoted(&key)));
                }
                lines.push(format!("    pub {}: {ty},", field_name(&key)));
            }
            if truth(&s["additionalProperties"]) {
                let additional = if s["additionalProperties"].is_object() {
                    s["additionalProperties"].clone()
                } else {
                    json!({})
                };
                let ty = self.type_for(&additional, &format!("{name}AdditionalValue"));
                lines.extend([
                    "    #[serde(flatten)]".into(),
                    format!("    pub additional_properties: BTreeMap<String, {ty}>,"),
                ]);
            }
            lines.push("}".into());
            if !accessors.is_empty() {
                self.alias_accessors.insert(
                    name.to_owned(),
                    format!("impl {name} {{\n{}\n}}", accessors.join("\n")),
                );
            }
            return lines.join("\n");
        }
        format!(
            "pub type {name} = {};",
            self.type_for(&s, &format!("{name}Value"))
        )
    }
    pub fn register_operations(&mut self, spec: &Value) -> BTreeMap<String, String> {
        let mut result = BTreeMap::new();
        for (_, methods) in object(&spec["paths"]) {
            for (method, operation) in object(&methods) {
                if !["get", "post", "put", "delete", "patch", "head", "options"]
                    .contains(&method.as_str())
                {
                    continue;
                }
                let op = pascal(operation["operationId"].as_str().unwrap());
                for mut p in array(&operation["parameters"]) {
                    if let Some(r) = p["$ref"].as_str() {
                        p = spec["components"]["parameters"][r.rsplit('/').next().unwrap()].clone();
                    }
                    let name = format!("{op}{}Parameter", pascal(p["name"].as_str().unwrap()));
                    result.insert(name.clone(), self.type_for(&p["schema"], &name));
                }
                let mut response =
                    operation["responses"]["200"]["content"]["application/json"]["schema"].clone();
                if !truth(&response) {
                    continue;
                }
                if response.get("anyOf").is_some() {
                    let mut properties = Map::new();
                    for part in array(&response["anyOf"]) {
                        for (key, value) in object(&self.merged(&part)["properties"]) {
                            match properties.get(&key).cloned() {
                                None => {
                                    properties.insert(key, value);
                                }
                                Some(previous) if previous == value => {}
                                Some(previous) if key == "_metadata" => {
                                    let old = self.merged(&previous);
                                    let new = self.merged(&value);
                                    let mut p = object(&old["properties"]);
                                    p.extend(object(&new["properties"]));
                                    let old_required = array(&old["required"]);
                                    let new_required = array(&new["required"]);
                                    let mut required: Vec<_> = old_required
                                        .into_iter()
                                        .filter(|r| new_required.contains(r))
                                        .collect();
                                    required.sort_by_key(string);
                                    required.dedup();
                                    properties.insert(
                                        key,
                                        json!({"type":"object","properties":p,"required":required}),
                                    );
                                }
                                Some(previous) => {
                                    let mut choices = previous
                                        .get("oneOf")
                                        .map(array)
                                        .unwrap_or_else(|| vec![previous]);
                                    if !choices.contains(&value) {
                                        choices.push(value);
                                    }
                                    properties.insert(key, json!({"oneOf":choices}));
                                }
                            }
                        }
                    }
                    response = json!({"type":"object","properties":properties,"required":[]});
                }
                let name = format!("{op}Response");
                result.insert(name.clone(), self.type_for(&response, &name));
            }
        }
        result
    }
}
pub fn generate(
    spec: &Value,
    overrides: &[SpecOverride],
    aliases: &[DeprecatedAlias],
) -> Result<String, Box<dyn std::error::Error>> {
    let mut generator = Generator {
        schemas: &spec["components"]["schemas"],
        pending: object(&spec["components"]["schemas"]),
        definitions: BTreeMap::new(),
        overrides: resolve_within(spec, overrides)?,
        applied_overrides: BTreeSet::new(),
        relaxed_functions: BTreeMap::new(),
        alias_accessors: BTreeMap::new(),
    };
    generator.register_operations(spec);
    loop {
        let todo: Vec<_> = generator
            .pending
            .keys()
            .filter(|name| !generator.definitions.contains_key(*name))
            .cloned()
            .collect();
        if todo.is_empty() {
            break;
        }
        for name in todo {
            let schema = generator.pending[&name].clone();
            let definition = generator.definition(&name, &schema);
            generator.definitions.insert(name, definition);
        }
    }
    for spec_override in &generator.overrides.clone() {
        if !generator.applied_overrides.contains(&spec_override.key()) {
            return Err(format!(
                "spec override {} does not match any schema property; drop or fix it",
                spec_override.key()
            )
            .into());
        }
    }
    let mut alias_definitions = Vec::new();
    for alias in aliases {
        if generator.definitions.contains_key(&alias.alias) {
            return Err(format!(
                "deprecated alias {} collides with a generated type; drop it",
                alias.alias
            )
            .into());
        }
        if !generator.definitions.contains_key(&alias.target) {
            return Err(format!(
                "deprecated alias {} targets {}, which is not generated; fix or drop it",
                alias.alias, alias.target
            )
            .into());
        }
        alias_definitions.push(format!(
            "#[deprecated(since = {}, note = {})]
pub type {} = {};",
            quoted(&alias.since),
            quoted(&alias.note),
            alias.alias,
            alias.target
        ));
    }
    let override_table = overrides
        .iter()
        .map(|o| {
            format!(
                "    ({}, {}, {}),",
                quoted(&o.schema),
                quoted(&o.property),
                quoted(&o.change)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let mut sections = vec![format!(
        "/// Spec overrides applied from `spec/shared/spec-overrides.json`: `(schema, property, change)`.\npub const SPEC_OVERRIDES: &[(&str, &str, &str)] = &[\n{override_table}\n];"
    )];
    sections.extend(generator.relaxed_functions.values().cloned());
    sections.extend(generator.definitions.values().cloned());
    sections.extend(generator.alias_accessors.values().cloned());
    sections.extend(alias_definitions);
    Ok(format!(
        "// Generated by tools/codegen. Do not edit.\n#![allow(missing_docs)]\nuse serde::{{Deserialize, Serialize}};\nuse std::collections::BTreeMap;\n\nfn deserialize_required_nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>\nwhere D: serde::Deserializer<'de>, T: Deserialize<'de> {{\n    Option::<T>::deserialize(deserializer)\n}}\n\n{}\n",
        sections.join("\n\n")
    ))
}

pub fn register_operations(
    generator: &mut Generator<'_>,
    spec: &Value,
) -> BTreeMap<String, String> {
    generator.register_operations(spec)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_nullable_fields_remain_required() {
        let spec = json!({"components":{"schemas":{"Example":{"type":"object","required":["requiredValue"],"properties":{"requiredValue":{"oneOf":[{"type":"integer"},{"type":"null"}]},"optionalValue":{"type":"string"}}}}},"paths":{}});
        let rendered = generate(&spec, &[], &[]).unwrap();
        assert!(rendered.contains("#[serde(deserialize_with = \"deserialize_required_nullable\")]\n    #[serde(rename = \"requiredValue\")]\n    pub required_value: Option<i64>"));
        assert!(rendered.contains("#[serde(default, skip_serializing_if = \"Option::is_none\")]\n    #[serde(rename = \"optionalValue\")]"));
    }

    #[test]
    fn specific_union_variants_precede_base_objects() {
        let spec = json!({"components":{"schemas":{"Choice":{"oneOf":[{"type":"object","properties":{"id":{"type":"integer"}},"required":["id"]},{"type":"object","properties":{"id":{"type":"integer"},"name":{"type":"string"}},"required":["id","name"]}]}}},"paths":{}});
        let rendered = generate(&spec, &[], &[]).unwrap();
        let start = rendered.find("pub struct ChoiceVariant1").unwrap();
        assert!(
            rendered[start..]
                .split("pub struct ChoiceVariant2")
                .next()
                .unwrap()
                .contains("pub name: String")
        );
    }

    #[test]
    fn same_shaped_envelopes_try_the_richer_payload_first() {
        let spec = json!({"components":{"schemas":{
            "Basic":{"type":"object","required":["id"],"properties":{"id":{"type":"integer"}}},
            "Detailed":{"type":"object","required":["id","name"],"properties":{"id":{"type":"integer"},"name":{"type":"string"}}},
            "BasicResponse":{"type":"object","required":["items"],"properties":{"items":{"type":"array","items":{"$ref":"#/components/schemas/Basic"}}}},
            "DetailedResponse":{"type":"object","required":["items"],"properties":{"items":{"type":"array","items":{"$ref":"#/components/schemas/Detailed"}}}},
            "Either":{"oneOf":[{"$ref":"#/components/schemas/BasicResponse"},{"$ref":"#/components/schemas/DetailedResponse"}]}}},"paths":{}});
        let rendered = generate(&spec, &[], &[]).unwrap();
        assert!(rendered.contains(
            "    Either {
        Variant1(DetailedResponse),
        Variant2(BasicResponse),"
        ));
    }

    #[test]
    fn enums_are_open_and_reserve_unknown() {
        let spec = json!({"components":{"schemas":{"Mood":{"type":"string","enum":["Happy","Unknown"]},"Level":{"type":"integer","enum":[1,2]}}},"paths":{}});
        let rendered = generate(&spec, &[], &[]).unwrap();
        assert!(rendered.contains(
            "crate::open_str_enum! {
    Mood {
        Happy => \"Happy\",
        UnknownValue => \"Unknown\","
        ));
        assert!(rendered.contains(
            "crate::open_int_enum! {
    Level {
        Value1 => 1,"
        ));
    }

    #[test]
    fn spec_overrides_relax_required_properties_and_reject_stale_entries() {
        let spec = json!({"components":{"schemas":{"Upgrade":{"type":"object","required":["id","type"],"properties":{"id":{"type":"integer"}}}}},"paths":{}});
        let overrides = parse_overrides(
            &json!({"overrides":[{"schema":"Upgrade","property":"type","change":"optional"}]}),
        )
        .unwrap();
        let rendered = generate(&spec, &overrides, &[]).unwrap();
        assert!(rendered.contains("#[serde(default = \"spec_override_upgrade_type\", skip_serializing_if = \"Option::is_none\")]
    #[serde(rename = \"type\")]
    pub r#type: Option<serde_json::Value>,"));
        assert!(rendered.contains("note_relaxed_field(\"Upgrade.type\")"));
        let stale = parse_overrides(
            &json!({"overrides":[{"schema":"Upgrade","property":"gone","change":"optional"}]}),
        )
        .unwrap();
        assert!(generate(&spec, &stale, &[]).is_err());
        assert!(
            parse_overrides(
                &json!({"overrides":[{"schema":"A","property":"b","change":"delete"}]})
            )
            .is_err()
        );
    }

    #[test]
    fn wire_name_and_type_overrides_rename_and_retype_properties() {
        // `wire_name` decodes both names, serializes the wire name and exposes both;
        // `type` replaces the property's schema.
        let spec = json!({"components":{"schemas":{
            "Stat":{"type":"object","required":["name"],"properties":{"name":{"$ref":"#/components/schemas/Title"}}},
            "Title":{"type":"string","enum":["Damage"]},
            "StatsResponse":{"type":"object","required":["itemdetails"],"properties":{"itemdetails":{"type":"array","items":{"$ref":"#/components/schemas/Stat"}}}}}},"paths":{}});
        let overrides = parse_overrides(&json!({"overrides":[
            {"schema":"StatsResponse","property":"itemdetails","change":"wire_name","wire_name":"itemstats"},
            {"schema":"Stat","property":"name","change":"type","schema_override":{"type":"string"}}]}))
        .unwrap();
        let rendered = generate(&spec, &overrides, &[]).unwrap();
        assert!(rendered.contains("#[serde(rename = \"itemstats\", alias = \"itemdetails\")]"));
        assert!(rendered.contains("pub itemdetails: Vec<Stat>,"));
        assert!(rendered.contains("pub fn itemstats(&self) -> &Vec<Stat> {"));
        assert!(rendered.contains("pub name: String,"));
        assert!(rendered.contains("(\"StatsResponse\", \"itemdetails\", \"wire_name\"),"));
        assert!(!rendered.contains("spec_override_stat_name"));
        for invalid in [
            json!({"overrides":[{"schema":"A","property":"b","change":"wire_name"}]}),
            json!({"overrides":[{"schema":"A","property":"b","change":"type"}]}),
        ] {
            assert!(parse_overrides(&invalid).is_err());
        }
    }

    #[test]
    fn deprecated_aliases_point_at_generated_types_and_reject_stale_entries() {
        let spec = json!({"components":{"schemas":{"Item":{"type":"object","required":["id"],"properties":{"id":{"type":"integer"}}}}},"paths":{}});
        let aliases = parse_aliases(&json!({"aliases":[{"alias":"OldItem","target":"Item","since":"1.1.0","note":"use Item"}]})).unwrap();
        let rendered = generate(&spec, &[], &aliases).unwrap();
        assert!(rendered.contains(
            "#[deprecated(since = \"1.1.0\", note = \"use Item\")]
pub type OldItem = Item;"
        ));
        let missing_target = parse_aliases(
            &json!({"aliases":[{"alias":"OldItem","target":"Gone","since":"1.1.0","note":"x"}]}),
        )
        .unwrap();
        assert!(generate(&spec, &[], &missing_target).is_err());
        let collision = parse_aliases(
            &json!({"aliases":[{"alias":"Item","target":"Item","since":"1.1.0","note":"x"}]}),
        )
        .unwrap();
        assert!(generate(&spec, &[], &collision).is_err());
        assert!(parse_aliases(&json!({"aliases":[{"alias":"OldItem","target":"Item"}]})).is_err());
    }

    #[test]
    fn every_union_is_open() {
        // A payload matching no variant decodes as `Unknown(value)` in tolerant mode.
        let spec = json!({"components":{"schemas":{"Entry":{"type":"object","required":["details"],"properties":{"details":{"oneOf":[{"type":"object","required":["a"],"properties":{"a":{"type":"integer"}}},{"type":"object","required":["b"],"properties":{"b":{"type":"string"}}}]}}}}},"paths":{}});
        let rendered = generate(&spec, &[], &[]).unwrap();
        assert!(rendered.contains(
            "crate::open_untagged_union! {
    EntryDetails {"
        ));
        assert!(!rendered.contains("crate::untagged_union!"));
    }

    #[test]
    fn identifiers_preserve_acronyms_and_escape_keywords() {
        assert_eq!(pascal("get-user-API"), "GetUserAPI");
        assert_eq!(pascal(&spell_sign("AB+")), "ABPlus");
        assert_eq!(pascal(&spell_sign("AB-")), "ABMinus");
        assert_eq!(pascal("123-value"), "Value123Value");
        assert_eq!(field_name("camelCase"), "camel_case");
        assert_eq!(field_name("self"), "self_");
        assert_eq!(field_name("type"), "r#type");
    }
}
