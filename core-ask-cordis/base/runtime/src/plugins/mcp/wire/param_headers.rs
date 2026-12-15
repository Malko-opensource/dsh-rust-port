//! SEP-2243 `x-mcp-header` declarations (mcpParamHeaders.ts of the SDK):
//! the declaration scan of a tool's input schema, and the `Mcp-Param-*`
//! headers a modern `tools/call` mirrors from its arguments.
use serde_json::Value;

pub const MCP_PARAM_HEADER_PREFIX: &str = "Mcp-Param-";
const X_MCP_HEADER_KEY: &str = "x-mcp-header";
const PERMITTED_TYPES: &[&str] = &["string", "integer", "boolean", "number"];
const NON_REACHABLE_SUBSCHEMA_KEYWORDS: &[&str] = &[
    "items",
    "prefixItems",
    "contains",
    "additionalProperties",
    "unevaluatedProperties",
    "unevaluatedItems",
    "propertyNames",
    "patternProperties",
    "dependentSchemas",
    "oneOf",
    "anyOf",
    "allOf",
    "not",
    "if",
    "then",
    "else",
    "$defs",
    "definitions",
];
const OBJECT_VALUED_SUBSCHEMA_KEYWORDS: &[&str] = &["patternProperties", "dependentSchemas", "$defs", "definitions"];

/// One valid declaration: the argument path and its header name.
#[derive(Clone, Debug, PartialEq)]
pub struct Declaration {
    pub path: Vec<String>,
    pub header_name: String,
}

fn path_name(path: &[String]) -> String {
    if path.is_empty() {
        "<root>".into()
    } else {
        path.join(".")
    }
}

fn rfc9110_token(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c))
}

/// `scanXMcpHeaderDeclarations(inputSchema)`: the declarations, or the
/// first fault (the SDK's reason text).
pub fn scan(input_schema: &Value) -> Result<Vec<Declaration>, String> {
    let mut declarations = Vec::new();
    let mut seen_lower: Vec<(String, String)> = Vec::new();
    visit(input_schema, &[], true, &mut declarations, &mut seen_lower)?;
    Ok(declarations)
}

fn visit(
    node: &Value,
    path: &[String],
    reachable: bool,
    declarations: &mut Vec<Declaration>,
    seen_lower: &mut Vec<(String, String)>,
) -> Result<(), String> {
    let Some(schema) = node.as_object() else { return Ok(()) };
    if let Some(raw) = schema.get(X_MCP_HEADER_KEY) {
        if !reachable || path.is_empty() {
            return Err(format!(
                "{}: x-mcp-header is only permitted on properties statically reachable via a chain of 'properties' keys (not under items, additionalProperties, oneOf/anyOf/allOf/not, if/then/else, or $ref)",
                path_name(path)
            ));
        }
        let Some(raw) = raw.as_str().filter(|raw| !raw.is_empty()) else {
            return Err(format!("{}: x-mcp-header MUST be a non-empty string", path_name(path)));
        };
        if !rfc9110_token(raw) {
            return Err(format!(
                "{}: x-mcp-header '{raw}' is not a valid RFC 9110 token (no spaces, control characters or HTTP delimiters)",
                path_name(path)
            ));
        }
        let kind = schema.get("type").and_then(Value::as_str);
        if !kind.is_some_and(|kind| PERMITTED_TYPES.contains(&kind)) {
            return Err(format!(
                "{}: x-mcp-header is only permitted on primitive-typed properties (string, integer, boolean); got {}",
                path_name(path),
                kind.unwrap_or("<none>")
            ));
        }
        let lower = raw.to_lowercase();
        if let Some((_, prior)) = seen_lower.iter().find(|(seen, _)| *seen == lower) {
            return Err(format!("x-mcp-header '{raw}' is not case-insensitively unique (also declared as '{prior}')"));
        }
        seen_lower.push((lower, raw.to_owned()));
        declarations.push(Declaration { path: path.to_vec(), header_name: raw.to_owned() });
    }
    if let Some(Value::Object(properties)) = schema.get("properties") {
        for (key, child) in properties {
            let mut next = path.to_vec();
            next.push(key.clone());
            visit(child, &next, reachable, declarations, seen_lower)?;
        }
    }
    for keyword in NON_REACHABLE_SUBSCHEMA_KEYWORDS {
        let Some(sub) = schema.get(*keyword) else { continue };
        let branches: Vec<&Value> = match sub {
            Value::Array(items) => items.iter().collect(),
            Value::Object(map) if OBJECT_VALUED_SUBSCHEMA_KEYWORDS.contains(keyword) => map.values().collect(),
            other => vec![other],
        };
        let mut next = path.to_vec();
        next.push(format!("<{keyword}>"));
        for branch in branches {
            visit(branch, &next, false, declarations, seen_lower)?;
        }
    }
    Ok(())
}

/// `mcpParamPrimitiveToString(value)`.
fn primitive_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Bool(flag) => Some(if *flag { "true" } else { "false" }.into()),
        Value::Number(number) => {
            let n = number.as_f64()?;
            if !n.is_finite() || (n.fract() == 0.0 && n.abs() > 9_007_199_254_740_991.0) {
                return None;
            }
            Some(crate::scalar_ops::number_text(n))
        }
        _ => None,
    }
}

/// `buildMcpParamHeaders(declarations, args)`.
pub fn build_headers(declarations: &[Declaration], arguments: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for declaration in declarations {
        let mut node = Some(arguments);
        for key in &declaration.path {
            node = node.and_then(|node| node.as_object()).and_then(|map| map.get(key));
        }
        let Some(raw) = node.filter(|raw| !raw.is_null()) else { continue };
        let Some(text) = primitive_text(raw) else { continue };
        out.push((
            format!("{MCP_PARAM_HEADER_PREFIX}{}", declaration.header_name),
            super::http::encode_param_value(&text),
        ));
    }
    out
}
