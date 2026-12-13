//! The method-specific result shapes the SDK's Zod schemas check
//! (`InitializeResultSchema`, `DiscoverResultSchema`, `ToolSchema`,
//! `ResourceSchema`, resource contents, content blocks, `CallToolResult`)
//! for both wire eras. Required fields, field types, literals and enums
//! follow the pinned schemas; an issue names the failing path, and Zod's
//! own issue text is approximated (`<path>: Invalid input`).
use serde_json::{Map, Value};

pub type Issue = String;

fn at(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_owned()
    } else {
        format!("{path}.{key}")
    }
}

fn issue(path: &str) -> Issue {
    if path.is_empty() {
        "Invalid input".to_owned()
    } else {
        format!("{path}: Invalid input")
    }
}

fn object<'a>(value: &'a Value, path: &str) -> Result<&'a Map<String, Value>, Issue> {
    value.as_object().ok_or_else(|| issue(path))
}

/// An optional field of one primitive check.
fn optional(map: &Map<String, Value>, path: &str, key: &str, ok: impl Fn(&Value) -> bool) -> Result<(), Issue> {
    match map.get(key) {
        None => Ok(()),
        Some(value) if ok(value) => Ok(()),
        Some(_) => Err(issue(&at(path, key))),
    }
}

fn required(map: &Map<String, Value>, path: &str, key: &str, ok: impl Fn(&Value) -> bool) -> Result<(), Issue> {
    match map.get(key) {
        Some(value) if ok(value) => Ok(()),
        _ => Err(issue(&at(path, key))),
    }
}

fn nested(map: &Map<String, Value>, path: &str, key: &str, check: impl Fn(&Value, &str) -> Result<(), Issue>) -> Result<(), Issue> {
    match map.get(key) {
        None => Ok(()),
        Some(value) => check(value, &at(path, key)),
    }
}

fn each(value: &Value, path: &str, check: impl Fn(&Value, &str) -> Result<(), Issue>) -> Result<(), Issue> {
    let items = value.as_array().ok_or_else(|| issue(path))?;
    for (index, item) in items.iter().enumerate() {
        check(item, &at(path, &index.to_string()))?;
    }
    Ok(())
}

fn is_str(value: &Value) -> bool {
    value.is_string()
}

fn is_bool(value: &Value) -> bool {
    value.is_boolean()
}

fn is_obj(value: &Value) -> bool {
    value.is_object()
}

fn is_str_array(value: &Value) -> bool {
    value.as_array().is_some_and(|items| items.iter().all(Value::is_string))
}

fn is_int_min0(value: &Value) -> bool {
    value.as_f64().is_some_and(|n| n.fract() == 0.0 && n >= 0.0)
}

fn is_cache_scope(value: &Value) -> bool {
    matches!(value.as_str(), Some("public" | "private"))
}

/// `Base64Schema`: what `atob` accepts (forgiving-base64 decode: ASCII
/// white space removed, one or two `=` dropped only from a length that is a
/// multiple of four, then a length of 4n+1 or a non-alphabet character
/// fails). Recorded with Node: "YQ==", "YQ", " Y Q = = " pass; "YQ=",
/// "YQ===", "Y", "YQ=a" fail.
fn is_base64(value: &Value) -> bool {
    let Some(text) = value.as_str() else { return false };
    let mut compact: String = text.chars().filter(|c| !matches!(c, '\t' | '\n' | '\u{c}' | '\r' | ' ')).collect();
    if compact.len() % 4 == 0 {
        if compact.ends_with("==") {
            compact.truncate(compact.len() - 2);
        } else if compact.ends_with('=') {
            compact.truncate(compact.len() - 1);
        }
    }
    compact.len() % 4 != 1 && compact.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/')
}

/// `z.iso.datetime({ offset: true })` (zod 4.6.6's pattern).
fn is_iso_datetime(value: &Value) -> bool {
    static PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^(?:(?:\d\d[2468][048]|\d\d[13579][26]|\d\d0[48]|[02468][048]00|[13579][26]00)-02-29|\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\d|30)|(?:02)-(?:0[1-9]|1\d|2[0-8])))T(?:(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d+)?(?:Z|([+-](?:[01]\d|2[0-3]):[0-5]\d)))$").unwrap()
    });
    value.as_str().is_some_and(|text| PATTERN.is_match(text))
}

/// `AnnotationsSchema` (content blocks and resources).
fn annotations(map: &Map<String, Value>, path: &str) -> Result<(), Issue> {
    nested(map, path, "annotations", |value, path| {
        let inner = object(value, path)?;
        optional(inner, path, "audience", |v| {
            v.as_array().is_some_and(|items| items.iter().all(|role| matches!(role.as_str(), Some("user" | "assistant"))))
        })?;
        optional(inner, path, "priority", |v| v.as_f64().is_some_and(|n| (0.0..=1.0).contains(&n)))?;
        optional(inner, path, "lastModified", is_iso_datetime)
    })
}

fn icons(map: &Map<String, Value>, path: &str) -> Result<(), Issue> {
    nested(map, path, "icons", |value, path| {
        each(value, path, |icon, path| {
            let icon = object(icon, path)?;
            required(icon, path, "src", is_str)?;
            optional(icon, path, "mimeType", is_str)?;
            optional(icon, path, "sizes", is_str_array)?;
            optional(icon, path, "theme", |v| matches!(v.as_str(), Some("light" | "dark")))
        })
    })
}

/// `ImplementationSchema`.
pub fn implementation(value: &Value, path: &str) -> Result<(), Issue> {
    let map = object(value, path)?;
    required(map, path, "name", is_str)?;
    optional(map, path, "title", is_str)?;
    icons(map, path)?;
    required(map, path, "version", is_str)?;
    optional(map, path, "websiteUrl", is_str)?;
    optional(map, path, "description", is_str)
}

/// `ServerCapabilitiesSchema` (the flags the harness reads are typed).
pub fn capabilities(value: &Value, path: &str) -> Result<(), Issue> {
    let map = object(value, path)?;
    for key in ["logging", "completions", "experimental", "extensions", "tasks"] {
        optional(map, path, key, is_obj)?;
    }
    for (key, flags) in [("prompts", &["listChanged"][..]), ("resources", &["subscribe", "listChanged"][..]), ("tools", &["listChanged"][..])] {
        nested(map, path, key, |value, path| {
            let inner = object(value, path)?;
            for flag in flags {
                optional(inner, path, flag, is_bool)?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// `InitializeResultSchema` (legacy handshake).
pub fn initialize_result(value: &Value) -> Result<(), Issue> {
    let map = object(value, "")?;
    optional(map, "", "_meta", is_obj)?;
    required(map, "", "protocolVersion", is_str)?;
    match map.get("capabilities") {
        Some(caps) => capabilities(caps, "capabilities")?,
        None => return Err(issue("capabilities")),
    }
    match map.get("serverInfo") {
        Some(info) => implementation(info, "serverInfo")?,
        None => return Err(issue("serverInfo")),
    }
    optional(map, "", "instructions", is_str)
}

/// `DiscoverResultSchema` (`ttlMs` and `cacheScope` fall back via `catch`).
pub fn discover_result(value: &Value) -> Result<(), Issue> {
    let map = object(value, "")?;
    optional(map, "", "_meta", is_obj)?;
    required(map, "", "supportedVersions", is_str_array)?;
    match map.get("capabilities") {
        Some(caps) => capabilities(caps, "capabilities")?,
        None => return Err(issue("capabilities")),
    }
    optional(map, "", "instructions", is_str)
}

fn schema_object(value: &Value, path: &str, modern: bool, type_required: bool) -> Result<(), Issue> {
    let map = object(value, path)?;
    if type_required {
        required(map, path, "type", |v| v == "object")?;
    } else if !modern {
        required(map, path, "type", |v| v == "object")?;
    }
    if modern {
        optional(map, path, "$schema", is_str)
    } else {
        optional(map, path, "properties", is_obj)?;
        optional(map, path, "required", is_str_array)
    }
}

fn annotations_tool(map: &Map<String, Value>, path: &str) -> Result<(), Issue> {
    nested(map, path, "annotations", |value, path| {
        let inner = object(value, path)?;
        optional(inner, path, "title", is_str)?;
        for hint in ["readOnlyHint", "destructiveHint", "idempotentHint", "openWorldHint"] {
            optional(inner, path, hint, is_bool)?;
        }
        Ok(())
    })
}

/// `ToolSchema` of the era.
pub fn tool(value: &Value, path: &str, modern: bool) -> Result<(), Issue> {
    let map = object(value, path)?;
    required(map, path, "name", is_str)?;
    optional(map, path, "title", is_str)?;
    icons(map, path)?;
    optional(map, path, "description", is_str)?;
    match map.get("inputSchema") {
        Some(schema) => schema_object(schema, &at(path, "inputSchema"), modern, true)?,
        None => return Err(issue(&at(path, "inputSchema"))),
    }
    nested(map, path, "outputSchema", |schema, path| schema_object(schema, path, modern, false))?;
    annotations_tool(map, path)?;
    if !modern {
        nested(map, path, "execution", |value, path| {
            let inner = object(value, path)?;
            optional(inner, path, "taskSupport", |v| matches!(v.as_str(), Some("required" | "optional" | "forbidden")))
        })?;
    }
    optional(map, path, "_meta", is_obj)
}

fn resource_like(map: &Map<String, Value>, path: &str, uri_key: &str) -> Result<(), Issue> {
    required(map, path, "name", is_str)?;
    optional(map, path, "title", is_str)?;
    icons(map, path)?;
    required(map, path, uri_key, is_str)?;
    optional(map, path, "description", is_str)?;
    optional(map, path, "mimeType", is_str)?;
    annotations(map, path)?;
    optional(map, path, "_meta", is_obj)
}

/// `ResourceSchema`.
pub fn resource(value: &Value, path: &str) -> Result<(), Issue> {
    let map = object(value, path)?;
    resource_like(map, path, "uri")?;
    optional(map, path, "size", Value::is_number)
}

/// `ResourceTemplateSchema`.
pub fn resource_template(value: &Value, path: &str) -> Result<(), Issue> {
    resource_like(object(value, path)?, path, "uriTemplate")
}

/// `TextResourceContentsSchema | BlobResourceContentsSchema`.
pub fn resource_contents(value: &Value, path: &str) -> Result<(), Issue> {
    let map = object(value, path)?;
    required(map, path, "uri", is_str)?;
    optional(map, path, "mimeType", is_str)?;
    optional(map, path, "_meta", is_obj)?;
    let text = map.get("text").is_some_and(is_str);
    let blob = map.get("blob").is_some_and(is_base64);
    if text || blob {
        Ok(())
    } else {
        Err(issue(path))
    }
}

/// `ContentBlockSchema`.
pub fn content_block(value: &Value, path: &str) -> Result<(), Issue> {
    let map = object(value, path)?;
    optional(map, path, "_meta", is_obj)?;
    match map.get("type").and_then(Value::as_str) {
        Some("text") => {
            required(map, path, "text", is_str)?;
            annotations(map, path)
        }
        Some("image" | "audio") => {
            required(map, path, "data", is_base64)?;
            required(map, path, "mimeType", is_str)?;
            annotations(map, path)
        }
        Some("resource_link") => resource(value, path),
        Some("resource") => {
            match map.get("resource") {
                Some(inner) => resource_contents(inner, &at(path, "resource"))?,
                None => return Err(issue(&at(path, "resource"))),
            }
            annotations(map, path)
        }
        _ => Err(issue(&at(path, "type"))),
    }
}

/// `CallToolResultSchema` of the era (legacy: a record `structuredContent`).
pub fn call_tool_result(map: &Map<String, Value>, modern: bool) -> Result<(), Issue> {
    if let Some(content) = map.get("content") {
        each(content, "content", content_block)?;
    }
    if !modern {
        optional(map, "", "structuredContent", is_obj)?;
    }
    optional(map, "", "isError", is_bool)
}

/// The modern list fields (`ttlMs`, `cacheScope`).
pub fn cacheable(map: &Map<String, Value>) -> Result<(), Issue> {
    required(map, "", "ttlMs", is_int_min0)?;
    required(map, "", "cacheScope", is_cache_scope)
}

fn reorder(value: &mut Value, keys: &[&str]) {
    let Some(map) = value.as_object_mut() else { return };
    let mut ordered = Map::new();
    for key in keys {
        if let Some(item) = map.shift_remove(*key) {
            ordered.insert((*key).to_owned(), item);
        }
    }
    ordered.extend(std::mem::take(map));
    *map = ordered;
}

/// Zod's output order for a modern resource result: the schema's shape
/// keys first (`_meta`, `ttlMs`, `cacheScope`, then the method's own),
/// loose extra keys after, the same for each item (recorded with Node: the
/// client hands back `{"_meta":…,"ttlMs":0,"cacheScope":"private",
/// "resources":[{"name":"note","uri":"mem://note"}]}` for a server that sent
/// `resources` first and `uri` before `name`).
pub fn modern_resource_order(method: &str, result: &mut Value) {
    let (list, item): (&str, &[&str]) = match method {
        "resources/list" => ("resources", &["name", "title", "icons", "uri", "description", "mimeType", "size", "annotations", "_meta"]),
        "resources/templates/list" => ("resourceTemplates", &["name", "title", "icons", "uriTemplate", "description", "mimeType", "annotations", "_meta"]),
        "resources/read" => ("contents", &["uri", "mimeType", "_meta", "text", "blob"]),
        _ => return,
    };
    reorder(result, &["_meta", "ttlMs", "cacheScope", list, "nextCursor"]);
    if let Some(items) = result.get_mut(list).and_then(Value::as_array_mut) {
        for entry in items {
            reorder(entry, item);
        }
    }
}

/// Zod's output order for a `tools/call` result: `_meta`, `content`,
/// `structuredContent`, `isError`, then loose extra keys (recorded with
/// Node: a legacy `{"toolResult":"x"}` comes back as
/// `{"content":[],"toolResult":"x"}`).
pub fn call_tool_result_order(result: &mut Value) {
    reorder(result, &["_meta", "content", "structuredContent", "isError"]);
}
