use crate::models::{Generator, register_operations};
use serde_json::Value;
use std::error::Error;

fn pascal(text: &str) -> String {
    let mut result = String::new();
    for word in text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
    {
        result.push(char::from(word.as_bytes()[0]).to_ascii_uppercase());
        result.push_str(&word[1..]);
    }
    result
}

pub fn snake(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut result = String::new();
    for (index, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let acronym_boundary = previous.is_ascii_uppercase()
                && chars.get(index + 1).is_some_and(char::is_ascii_lowercase);
            if previous.is_ascii_lowercase() || previous.is_ascii_digit() || acronym_boundary {
                result.push('_');
            }
        }
        result.push(if c == '-' {
            '_'
        } else {
            c.to_ascii_lowercase()
        });
    }
    result
}

fn ident(text: &str) -> String {
    let name = snake(text);
    if matches!(
        name.as_str(),
        "type" | "match" | "ref" | "self" | "use" | "mod" | "loop" | "where" | "from" | "in"
    ) {
        format!("r#{name}")
    } else {
        name
    }
}

fn quoted(text: &str) -> String {
    serde_json::to_string(text).expect("string serialization cannot fail")
}

fn item_params<'a>(spec: &'a Value, item: &'a Value, op: &'a Value) -> Vec<&'a Value> {
    // Keep insertion order when an operation overrides a path-item parameter.
    let mut merged: Vec<&Value> = Vec::new();
    for raw in item["parameters"]
        .as_array()
        .into_iter()
        .flatten()
        .chain(op["parameters"].as_array().into_iter().flatten())
    {
        let parameter = match raw["$ref"].as_str() {
            Some(reference) => {
                &spec["components"]["parameters"][reference.rsplit('/').next().unwrap()]
            }
            None => raw,
        };
        if let Some(index) = merged
            .iter()
            .position(|old| old["name"] == parameter["name"] && old["in"] == parameter["in"])
        {
            merged[index] = parameter;
        } else {
            merged.push(parameter);
        }
    }
    merged
}

/// Item type of a paginated operation's spec-known list, using the model generator's
/// naming. A list that is one of several array shapes gets an `{Op}Item` union (emitted into
/// `out`). `None` for generic operations.
fn item_type(
    spec: &Value,
    generator: &mut Generator<'_>,
    schema: &Value,
    response: &str,
    op_name: &str,
    out: &mut Vec<String>,
) -> Option<String> {
    let (path, arrays) = crate::meta::list_field(spec, schema)?;
    let resolve = |schema: &Value| -> Value {
        match schema["$ref"].as_str() {
            Some(reference) => {
                spec["components"]["schemas"][reference.rsplit('/').next().unwrap()].clone()
            }
            None => schema.clone(),
        }
    };
    let strip = |ty: String| -> String {
        let mut ty = ty.as_str();
        for wrapper in ["Option<", "Box<"] {
            if let Some(inner) = ty.strip_prefix(wrapper) {
                ty = inner.strip_suffix('>').unwrap_or(inner);
            }
        }
        ty.to_string()
    };
    let (parent, field) = match path.split_once('.') {
        Some((first, child)) => {
            let property = resolve(schema)["properties"][first].clone();
            let parent =
                strip(generator.type_for(&property, &format!("{response}{}", pascal(first))));
            (parent, child.to_string())
        }
        None => (response.to_string(), path.clone()),
    };
    if arrays.len() == 1 {
        return Some(strip(generator.type_for(
            &arrays[0]["items"],
            &format!("{parent}{}Item", pascal(&field)),
        )));
    }
    let name = format!("{op_name}Item");
    out.push(format!("crate::open_untagged_union! {{ {name} {{"));
    for (index, array) in arrays.iter().enumerate() {
        let ty = strip(generator.type_for(&array["items"], &format!("{name}Variant{}", index + 1)));
        out.push(format!("Variant{}({ty}),", index + 1));
    }
    out.push("} }".into());
    Some(name)
}

pub fn generate(spec: &Value) -> Result<String, Box<dyn Error>> {
    let mut generator = Generator::new(spec);
    let registry = register_operations(&mut generator, spec);
    let mut out: Vec<String> = [
        "//! Generated exact-path Torn API operations. Regenerate with cargo run --manifest-path tools/codegen/Cargo.toml -- generate.",
        "#![allow(missing_docs)]", "use serde::{Serialize, Deserialize};",
        "use crate::models::generated::openapi::*;", "use crate::{TornClient, HttpTransport, ExecutionOptions};",
        "use crate::wrapper::SdkError;", "use super::openapi_runtime::{decode_as, execute_json, execute_text, first_request, request_plan};",
        "use crate::pagination::{PageOptions, TypedPaginator};", "use crate::ClientError;", "use futures_core::Stream;",
        "pub struct OpenApi<'a, T: HttpTransport> { pub(crate) client: &'a TornClient<T> }",
    ].into_iter().map(String::from).collect();
    let mut methods = Vec::new();
    let mut decoders = Vec::new();
    let mut paths: Vec<_> = spec["paths"]
        .as_object()
        .ok_or("missing paths")?
        .iter()
        .collect();
    paths.sort_by_key(|(path, _)| *path);
    for (path, item) in paths {
        let op = &item["get"];
        let operation_id = op["operationId"].as_str().ok_or("missing operation ID")?;
        let op_name = pascal(operation_id);
        let mut params = Vec::new();
        for p in item_params(spec, item, op) {
            let parameter_name = p["name"].as_str().ok_or("missing parameter name")?;
            if parameter_name == "key" {
                continue;
            }
            let schema = p
                .get("schema")
                .cloned()
                .unwrap_or_else(|| serde_json::json!({}));
            let ty = generator.type_for(
                &schema,
                &format!("{op_name}{}Parameter", pascal(parameter_name)),
            );
            params.push((p, ty, p["required"].as_bool().unwrap_or(false)));
        }
        let name = format!("{op_name}Params");
        let has_required = params.iter().any(|(_, _, required)| *required);
        out.push(
            if has_required {
                "#[derive(Debug, Clone, Serialize, Deserialize)]"
            } else {
                "#[derive(Debug, Clone, Default, Serialize, Deserialize)]"
            }
            .into(),
        );
        out.push(format!("pub struct {name} {{"));
        for (p, ty, required) in &params {
            let parameter_name = p["name"].as_str().unwrap();
            let rename = quoted(parameter_name);
            out.push(if *required { format!("#[serde(rename = {rename})]") } else { format!("#[serde(default, skip_serializing_if = \"Option::is_none\", rename = {rename})]") });
            let field_type = if *required {
                ty.clone()
            } else {
                format!("Option<{ty}>")
            };
            out.push(format!("pub {}: {field_type},", ident(parameter_name)));
        }
        out.push("}".into());
        if has_required {
            let args = params
                .iter()
                .filter(|(_, _, required)| *required)
                .map(|(p, ty, _)| format!("{}: {ty}", ident(p["name"].as_str().unwrap())))
                .collect::<Vec<_>>()
                .join(", ");
            let fields = params
                .iter()
                .map(|(p, _, required)| {
                    format!(
                        "{}{}",
                        ident(p["name"].as_str().unwrap()),
                        if *required { "" } else { ": None" }
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            out.extend([
                format!("impl {name} {{"),
                format!("pub fn new({args}) -> Self {{ Self {{ {fields} }} }}"),
                "}".into(),
            ]);
        }
        let content = op["responses"]["200"]["content"]
            .as_object()
            .ok_or("missing response content")?;
        let text = content.contains_key("text/csv");
        let response = if text {
            "String"
        } else {
            registry
                .get(&format!("{op_name}Response"))
                .ok_or("missing registered response")?
        };
        let keys = params
            .iter()
            .filter(|(p, _, _)| p["in"] == "path")
            .map(|(p, _, _)| quoted(p["name"].as_str().unwrap()))
            .collect::<Vec<_>>()
            .join(",");
        let summary = format!(
            "{} (`GET {path}`).\n\n{}\n\nUpstream stability: {}.",
            op["summary"].as_str().unwrap_or(""),
            op["description"].as_str().unwrap_or(""),
            op["x-stability"].as_str().unwrap_or("unspecified")
        );
        methods.extend([
            format!("#[doc = {}]", quoted(&summary)),
            format!("pub async fn {}(&self, params: {name}, options: ExecutionOptions) -> Result<{response}, SdkError> {{", snake(operation_id)),
            format!("let plan = request_plan({}, &[{keys}], &params)?;", quoted(path)),
            format!("{}(self.client, plan, options).await", if text { "execute_text" } else { "execute_json" }),
            "}".into(),
        ]);
        if !text {
            decoders.push(format!(
                "{} => decode_as::<{response}>(json, mode),",
                quoted(operation_id)
            ));
            let schema = &content["application/json"]["schema"];
            if crate::meta::has_links(spec, schema) {
                methods.extend([
                    format!(
                        "#[doc = {}]",
                        quoted(&format!(
                            "Pager over `GET {path}` following `_metadata.links`; each page decodes into [`{response}`]."
                        ))
                    ),
                    format!("pub fn {}_pages(&self, params: {name}, options: PageOptions) -> Result<TypedPaginator<'a, T, {response}>, SdkError> {{", snake(operation_id)),
                    format!("let plan = request_plan({}, &[{keys}], &params)?;", quoted(path)),
                    "Ok(self.client.paginate_request(first_request(plan)?, options).typed())".into(),
                    "}".into(),
                ]);
                // Non-generic pagers also stream the list's typed items.
                if let Some(item) =
                    item_type(spec, &mut generator, schema, response, &op_name, &mut out)
                {
                    methods.extend([
                        format!(
                            "#[doc = {}]",
                            quoted(&format!(
                                "Typed item stream over `GET {path}` pages: yields every [`{item}`] of the spec-known list, honoring `PageOptions::limit`/`max_pages`."
                            ))
                        ),
                        format!("pub fn {}_items(&self, params: {name}, options: PageOptions) -> Result<impl Stream<Item = Result<{item}, ClientError>> + 'a, SdkError> {{", snake(operation_id)),
                        format!("let plan = request_plan({}, &[{keys}], &params)?;", quoted(path)),
                        "Ok(self.client.paginate_request(first_request(plan)?, options).typed_items::<{item}>())".replace("{item}", &item),
                        "}".into(),
                    ]);
                }
            }
        }
    }
    out.push("impl<'a, T: HttpTransport> OpenApi<'a, T> {".into());
    out.extend(methods);
    out.push("}".into());
    out.extend([
        "/// Decodes `json` into the generated response type of `operation_id` (tolerant or strict).".to_string(),
        "///".into(),
        "/// Returns `None` for unknown operations and CSV endpoints. Used by the live sweep.".into(),
        "pub fn decode_operation_response(operation_id: &str, json: &serde_json::Value, mode: crate::decode::DecodeMode) -> Option<Result<crate::models::support::DecodeObservations, crate::decode::DecodeError>> {".into(),
        "Some(match operation_id {".into(),
    ]);
    out.extend(decoders);
    out.extend(["_ => return None,".to_string(), "})".into(), "}".into()]);
    Ok(out.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn spec() -> Value {
        serde_json::from_str(include_str!("../../../spec/torn-openapi-current.json")).unwrap()
    }
    #[test]
    fn every_live_operation_has_one_typed_method() {
        let spec = spec();
        let source = generate(&spec).unwrap();
        let paths = spec["paths"].as_object().unwrap();
        for (path, item) in paths {
            let method = snake(item["get"]["operationId"].as_str().unwrap());
            assert_eq!(
                source.matches(&format!("pub async fn {method}(")).count(),
                1,
                "{path}"
            );
        }
        assert_eq!(source.matches("pub async fn ").count(), paths.len());
        assert!(!source.contains("pub key:"));
        assert!(!source.contains(": serde_json::Value,"));
        assert!(!source.contains("<serde_json::Value>"));
        assert!(source.contains("pub fn get_my_attacks_pages("));
        assert!(source.contains("\"getMyAttacks\" => decode_as::<AttacksResponse>(json, mode),"));
        assert!(source.contains("pub fn new(id: UserDiscordPathId)"));
        assert!(source.contains("pub fn new(ids: Vec<ItemUid>)"));
        assert!(source.contains("pub async fn get_torn_item_details"));
        assert_eq!(
            source
                .matches("execute_text(self.client, plan, options).await")
                .count(),
            3
        );
        assert!(source.contains("GetUserGenericResponse"));
    }
    #[test]
    fn path_parameters_are_overridden_without_reordering() {
        let spec = serde_json::json!({"components":{"parameters":{"shared":{"name":"id","in":"path","required":true}}}});
        let item = serde_json::json!({"parameters":[{"$ref":"#/components/parameters/shared"},{"name":"limit","in":"query"}]});
        let op = serde_json::json!({"parameters":[{"name":"id","in":"path","required":false}]});
        let params = item_params(&spec, &item, &op);
        assert_eq!(params.len(), 2);
        assert_eq!(params[0]["required"], false);
        assert_eq!(params[1]["name"], "limit");
    }
    #[test]
    fn method_names_preserve_acronym_boundaries() {
        assert_eq!(snake("getHTTPResponse"), "get_http_response");
        assert_eq!(snake("get-user2Stats"), "get_user2_stats");
    }
}
