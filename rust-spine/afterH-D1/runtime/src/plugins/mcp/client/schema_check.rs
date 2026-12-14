//! The structured-output check of the tool bridge: a subset of Ajv 8
//! (`allErrors`, `strict: false`, formats on) that the SDK's
//! `AjvJsonSchemaValidator` compiles each advertised output schema with.
//! Messages and `errorsText` follow Ajv; keyword coverage is the common
//! JSON Schema vocabulary (types, enum/const, numeric, string, array and
//! object keywords, the combinators, and local `$ref`s).
use crate::experimental::hook_protocol::js_regexp::JsRegExp;
use regex::Regex;
use serde_json::{Map, Value};

pub struct Compiled {
    root: Value,
}

/// `getValidator(schema)`: fails for a schema this subset cannot compile
/// (an invalid `pattern`, an unresolvable `$ref`), for an unsupported
/// `$schema` dialect (the SDK's own message), and, as an explicit refusal
/// instead of a silent pass, for a keyword or nesting depth outside the
/// subset.
pub fn compile(schema: &Value) -> Result<Compiled, String> {
    let root = schema.clone();
    if let Some(Value::String(declared)) = root.get("$schema") {
        let bare = declared.strip_suffix('#').unwrap_or(declared);
        let known = [
            "https://json-schema.org/draft/2020-12/schema",
            "http://json-schema.org/draft/2020-12/schema",
            "https://json-schema.org/draft/2019-09/schema",
            "http://json-schema.org/draft/2019-09/schema",
            "https://json-schema.org/draft-07/schema",
            "http://json-schema.org/draft-07/schema",
            "https://json-schema.org/draft-06/schema",
            "http://json-schema.org/draft-06/schema",
        ];
        if !known.contains(&bare) {
            let shown = String::from_utf16_lossy(&declared.encode_utf16().take(200).collect::<Vec<u16>>());
            return Err(format!(
                "JSON Schema declares an unsupported dialect (\"$schema\": \"{shown}\"). The default validator supports JSON Schema 2020-12, 2019-09, draft-07, and draft-06; pass a pre-configured Ajv instance to AjvJsonSchemaValidator(ajv) to validate other dialects."
            ));
        }
    }
    check_compilable(&root, &root, 0)?;
    Ok(Compiled { root })
}

/// The deepest schema nesting this subset compiles.
const MAX_SCHEMA_DEPTH: usize = 64;

/// Validation keywords Ajv enforces that this subset does not implement:
/// a schema using one is refused rather than passed unchecked.
const UNSUPPORTED_KEYWORDS: &[&str] = &[
    "unevaluatedProperties",
    "unevaluatedItems",
    "dependentRequired",
    "dependentSchemas",
    "dependencies",
    "propertyNames",
    "if",
    "then",
    "else",
    "$dynamicRef",
    "$recursiveRef",
    "minContains",
    "maxContains",
    "additionalItems",
];

fn check_compilable(node: &Value, root: &Value, depth: usize) -> Result<(), String> {
    if depth > MAX_SCHEMA_DEPTH {
        return Err(format!("schema nesting exceeds the supported depth of {MAX_SCHEMA_DEPTH}"));
    }
    let Some(object) = node.as_object() else { return Ok(()) };
    if let Some(keyword) = UNSUPPORTED_KEYWORDS.iter().find(|keyword| object.contains_key(**keyword)) {
        return Err(format!("keyword \"{keyword}\" is not supported by this runtime's validator"));
    }
    if matches!(object.get("items"), Some(Value::Array(_))) {
        return Err("keyword \"items\" with an array value is not supported by this runtime's validator".into());
    }
    if let Some(Value::String(pattern)) = object.get("pattern") {
        js_regex(pattern).map_err(|_| format!("Invalid regular expression: /{pattern}/u: Invalid escape"))?;
    }
    // A patternProperties key that cannot compile refuses the schema, as
    // Ajv's compile does (never a silently dropped pattern).
    if let Some(Value::Object(patterns)) = object.get("patternProperties") {
        for pattern in patterns.keys() {
            js_regex(pattern).map_err(|_| format!("Invalid regular expression: /{pattern}/u: Invalid escape"))?;
        }
    }
    if let Some(Value::String(reference)) = object.get("$ref") {
        if resolve_ref(root, reference).is_none() {
            return Err(format!("can't resolve reference {reference} from id #"));
        }
    }
    // Subschema positions only (a property named "if" is not a keyword).
    for key in ["additionalProperties", "not", "contains", "items"] {
        if let Some(sub) = object.get(key) {
            check_compilable(sub, root, depth + 1)?;
        }
    }
    for key in ["allOf", "anyOf", "oneOf", "prefixItems"] {
        if let Some(Value::Array(items)) = object.get(key) {
            for item in items {
                check_compilable(item, root, depth + 1)?;
            }
        }
    }
    for key in ["properties", "patternProperties", "$defs", "definitions"] {
        if let Some(Value::Object(map)) = object.get(key) {
            for sub in map.values() {
                check_compilable(sub, root, depth + 1)?;
            }
        }
    }
    Ok(())
}

/// A `pattern` as Ajv compiles it (`new RegExp(pattern, "u")`), through
/// the runtime's ECMAScript RegExp port (lookaround, backreferences).
/// Known difference: the port parses the non-Unicode grammar, so a pattern
/// valid only without the `u` flag is accepted where Ajv refuses it.
fn js_regex(pattern: &str) -> Result<JsRegExp, String> {
    JsRegExp::new(pattern)
}

fn resolve_ref<'a>(root: &'a Value, reference: &str) -> Option<&'a Value> {
    let pointer = reference.strip_prefix('#')?;
    if pointer.is_empty() {
        return Some(root);
    }
    root.pointer(pointer)
}

struct Failure {
    path: String,
    message: String,
}

fn json_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn is_integer(value: &Value) -> bool {
    value.as_f64().is_some_and(|n| n.fract() == 0.0 && n.is_finite())
}

fn type_matches(name: &str, value: &Value) -> bool {
    match name {
        "integer" => is_integer(value),
        "number" => value.is_number(),
        other => json_type_name(value) == other,
    }
}

fn number_text(n: f64) -> String {
    crate::plugins::mcp::wire::js_json::number_text(n)
}

/// Deep equality as Ajv's `fast-deep-equal` (numbers by value).
fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| equal(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| equal(v, w)))
        }
        _ => a == b,
    }
}

fn pointer_segment(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

/// One ajv-formats pattern; JavaScript's `\\d` is ASCII-only.
macro_rules! pattern {
    ($name:ident, $source:expr) => {
        static $name: std::sync::LazyLock<Regex> =
            std::sync::LazyLock::new(|| Regex::new(&$source.replace(r"\d", "[0-9]")).unwrap());
    };
}

/// `ajv-formats` `date`: the shape, then the month's real day count.
fn date_ok(text: &str) -> bool {
    pattern!(DATE, r"^(\d\d\d\d)-(\d\d)-(\d\d)$");
    let Some(parts) = DATE.captures(text) else { return false };
    let number = |index: usize| parts[index].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (number(1), number(2), number(3));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    const DAYS: [u32; 13] = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    (1..=12).contains(&month) && day >= 1 && day <= if month == 2 && leap { 29 } else { DAYS[month as usize] }
}

/// `ajv-formats` `getTime(strictTimeZone)`, leap seconds included.
fn time_ok(text: &str, strict: bool) -> bool {
    pattern!(TIME, r"(?i)^(\d\d):(\d\d):(\d\d(?:\.\d+)?)(z|([+-])(\d\d)(?::?(\d\d))?)?$");
    let Some(parts) = TIME.captures(text) else { return false };
    let number = |index: usize| parts.get(index).map_or(0.0, |m| m.as_str().parse::<f64>().unwrap_or(0.0));
    let (hr, min, sec) = (number(1), number(2), number(3));
    let tz = parts.get(4).is_some();
    let sign = if parts.get(5).map(|m| m.as_str()) == Some("-") { -1.0 } else { 1.0 };
    let (tz_h, tz_m) = (number(6), number(7));
    if tz_h > 23.0 || tz_m > 59.0 || (strict && !tz) {
        return false;
    }
    if hr <= 23.0 && min <= 59.0 && sec < 60.0 {
        return true;
    }
    let utc_min = min - tz_m * sign;
    let utc_hr = hr - tz_h * sign - if utc_min < 0.0 { 1.0 } else { 0.0 };
    (utc_hr == 23.0 || utc_hr == -1.0) && (utc_min == 59.0 || utc_min == -1.0) && sec < 61.0
}

/// `ajv-formats` `getDateTime`: exactly one `t`/white-space separator.
fn date_time_ok(text: &str, strict: bool) -> bool {
    let parts: Vec<&str> = text.split(|c: char| c == 't' || c == 'T' || crate::plugins::mcp::wire::js_trim(&c.to_string()).is_empty()).collect();
    parts.len() == 2 && date_ok(parts[0]) && time_ok(parts[1], strict)
}

/// `ajv-formats` `hostname`: at most 253 characters (one more for a final
/// dot), then the label pattern.
fn hostname_ok(text: &str) -> bool {
    pattern!(HOSTNAME, r"(?i)^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?(?:\.[a-z0-9](?:[-0-9a-z]{0,61}[0-9a-z])?)*\.?$");
    let length = text.encode_utf16().count();
    let body = text.strip_suffix('.').map_or(length, |_| length - 1);
    (1..=253).contains(&body) && !text.contains(['\n', '\r', '\u{2028}', '\u{2029}']) && HOSTNAME.is_match(text)
}

/// `ajv-formats` `url`, the private-network exclusions as separate checks
/// (the source pattern's negative lookaheads).
fn url_ok(text: &str) -> bool {
    pattern!(URL, r"(?iu)^(?:https?|ftp)://(?:\S+(?::\S*)?@)?(?:(?P<ip>(?:[1-9]\d?|1\d\d|2[01]\d|22[0-3])(?:\.(?:1?\d{1,2}|2[0-4]\d|25[0-5])){2}(?:\.(?:[1-9]\d?|1\d\d|2[0-4]\d|25[0-4])))|(?:(?:[a-z0-9\u{00a1}-\u{ffff}]+-)*[a-z0-9\u{00a1}-\u{ffff}]+)(?:\.(?:[a-z0-9\u{00a1}-\u{ffff}]+-)*[a-z0-9\u{00a1}-\u{ffff}]+)*(?:\.(?:[a-z\u{00a1}-\u{ffff}]{2,})))(?::\d{2,5})?(?:/[^\s]*)?$");
    pattern!(PRIVATE, r"^(?:(?:10|127)(?:\.\d{1,3}){3}|(?:169\.254|192\.168)(?:\.\d{1,3}){2}|172\.(?:1[6-9]|2\d|3[0-1])(?:\.\d{1,3}){2})");
    match URL.captures(text) {
        None => false,
        Some(parts) => match parts.name("ip") {
            Some(ip) => !PRIVATE.is_match(&text[ip.start()..]),
            None => true,
        },
    }
}

/// `format` on a string, as `addFormats(ajv)` (full mode) checks it; an
/// unknown format passes (`strict: false`).
fn format_ok(format: &str, text: &str) -> bool {
    pattern!(EMAIL, r"(?i)^[a-z0-9!#$%&'*+/=?^_`{|}~-]+(?:\.[a-z0-9!#$%&'*+/=?^_`{|}~-]+)*@(?:[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\.)+[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$");
    pattern!(UUID, r"(?i)^(?:urn:uuid:)?[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$");
    pattern!(DURATION, r"^P((\d+Y)?(\d+M)?(\d+D)?(T(\d+H)?(\d+M)?(\d+S)?)?|(\d+W)?)$");
    pattern!(URI, r"(?i)^(?:[a-z][a-z0-9+\-.]*:)(?:/?/(?:(?:[a-z0-9\-._~!$&'()*+,;=:]|%[0-9a-f]{2})*@)?(?:\[(?:(?:(?:(?:[0-9a-f]{1,4}:){6}|::(?:[0-9a-f]{1,4}:){5}|(?:[0-9a-f]{1,4})?::(?:[0-9a-f]{1,4}:){4}|(?:(?:[0-9a-f]{1,4}:){0,1}[0-9a-f]{1,4})?::(?:[0-9a-f]{1,4}:){3}|(?:(?:[0-9a-f]{1,4}:){0,2}[0-9a-f]{1,4})?::(?:[0-9a-f]{1,4}:){2}|(?:(?:[0-9a-f]{1,4}:){0,3}[0-9a-f]{1,4})?::[0-9a-f]{1,4}:|(?:(?:[0-9a-f]{1,4}:){0,4}[0-9a-f]{1,4})?::)(?:[0-9a-f]{1,4}:[0-9a-f]{1,4}|(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?))|(?:(?:[0-9a-f]{1,4}:){0,5}[0-9a-f]{1,4})?::[0-9a-f]{1,4}|(?:(?:[0-9a-f]{1,4}:){0,6}[0-9a-f]{1,4})?::)|[Vv][0-9a-f]+\.[a-z0-9\-._~!$&'()*+,;=:]+)\]|(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)|(?:[a-z0-9\-._~!$&'()*+,;=]|%[0-9a-f]{2})*)(?::\d*)?(?:/(?:[a-z0-9\-._~!$&'()*+,;=:@]|%[0-9a-f]{2})*)*|/(?:(?:[a-z0-9\-._~!$&'()*+,;=:@]|%[0-9a-f]{2})+(?:/(?:[a-z0-9\-._~!$&'()*+,;=:@]|%[0-9a-f]{2})*)*)?|(?:[a-z0-9\-._~!$&'()*+,;=:@]|%[0-9a-f]{2})+(?:/(?:[a-z0-9\-._~!$&'()*+,;=:@]|%[0-9a-f]{2})*)*)(?:\?(?:[a-z0-9\-._~!$&'()*+,;=:@/?]|%[0-9a-f]{2})*)?(?:#(?:[a-z0-9\-._~!$&'()*+,;=:@/?]|%[0-9a-f]{2})*)?$");
    pattern!(URI_REFERENCE, r#"(?i)^(?:[a-z][a-z0-9+\-.]*:)?(?:/?/(?:(?:[a-z0-9\-._~!$&'()*+,;=:]|%[0-9a-f]{2})*@)?(?:\[(?:(?:(?:(?:[0-9a-f]{1,4}:){6}|::(?:[0-9a-f]{1,4}:){5}|(?:[0-9a-f]{1,4})?::(?:[0-9a-f]{1,4}:){4}|(?:(?:[0-9a-f]{1,4}:){0,1}[0-9a-f]{1,4})?::(?:[0-9a-f]{1,4}:){3}|(?:(?:[0-9a-f]{1,4}:){0,2}[0-9a-f]{1,4})?::(?:[0-9a-f]{1,4}:){2}|(?:(?:[0-9a-f]{1,4}:){0,3}[0-9a-f]{1,4})?::[0-9a-f]{1,4}:|(?:(?:[0-9a-f]{1,4}:){0,4}[0-9a-f]{1,4})?::)(?:[0-9a-f]{1,4}:[0-9a-f]{1,4}|(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?))|(?:(?:[0-9a-f]{1,4}:){0,5}[0-9a-f]{1,4})?::[0-9a-f]{1,4}|(?:(?:[0-9a-f]{1,4}:){0,6}[0-9a-f]{1,4})?::)|[Vv][0-9a-f]+\.[a-z0-9\-._~!$&'()*+,;=:]+)\]|(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)|(?:[a-z0-9\-._~!$&'"()*+,;=]|%[0-9a-f]{2})*)(?::\d*)?(?:/(?:[a-z0-9\-._~!$&'"()*+,;=:@]|%[0-9a-f]{2})*)*|/(?:(?:[a-z0-9\-._~!$&'"()*+,;=:@]|%[0-9a-f]{2})+(?:/(?:[a-z0-9\-._~!$&'"()*+,;=:@]|%[0-9a-f]{2})*)*)?|(?:[a-z0-9\-._~!$&'"()*+,;=:@]|%[0-9a-f]{2})+(?:/(?:[a-z0-9\-._~!$&'"()*+,;=:@]|%[0-9a-f]{2})*)*)?(?:\?(?:[a-z0-9\-._~!$&'"()*+,;=:@/?]|%[0-9a-f]{2})*)?(?:#(?:[a-z0-9\-._~!$&'"()*+,;=:@/?]|%[0-9a-f]{2})*)?$"#);
    pattern!(URI_TEMPLATE, r#"(?i)^(?:(?:[^\x00-\x20"'<>%\\^`{|}]|%[0-9a-f]{2})|\{[+#./;?&=,!@|]?(?:[a-z0-9_]|%[0-9a-f]{2})+(?::[1-9][0-9]{0,3}|\*)?(?:,(?:[a-z0-9_]|%[0-9a-f]{2})+(?::[1-9][0-9]{0,3}|\*)?)*\})*$"#);
    pattern!(IPV4, r"^(?:(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.){3}(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)$");
    pattern!(IPV6, r"(?i)^((([0-9a-f]{1,4}:){7}([0-9a-f]{1,4}|:))|(([0-9a-f]{1,4}:){6}(:[0-9a-f]{1,4}|((25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)(\.(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)){3})|:))|(([0-9a-f]{1,4}:){5}(((:[0-9a-f]{1,4}){1,2})|:((25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)(\.(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)){3})|:))|(([0-9a-f]{1,4}:){4}(((:[0-9a-f]{1,4}){1,3})|((:[0-9a-f]{1,4})?:((25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)(\.(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)){3}))|:))|(([0-9a-f]{1,4}:){3}(((:[0-9a-f]{1,4}){1,4})|((:[0-9a-f]{1,4}){0,2}:((25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)(\.(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)){3}))|:))|(([0-9a-f]{1,4}:){2}(((:[0-9a-f]{1,4}){1,5})|((:[0-9a-f]{1,4}){0,3}:((25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)(\.(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)){3}))|:))|(([0-9a-f]{1,4}:){1}(((:[0-9a-f]{1,4}){1,6})|((:[0-9a-f]{1,4}){0,4}:((25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)(\.(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)){3}))|:))|(:(((:[0-9a-f]{1,4}){1,7})|((:[0-9a-f]{1,4}){0,5}:((25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)(\.(25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)){3}))|:)))$");
    pattern!(JSON_POINTER, r"^(?:/(?:[^~/]|~0|~1)*)*$");
    pattern!(JSON_POINTER_FRAGMENT, r"(?i)^#(?:/(?:[a-z0-9_\-.!$&'()*+,;:=@]|%[0-9a-f]{2}|~0|~1)*)*$");
    pattern!(RELATIVE_JSON_POINTER, r"^(?:0|[1-9][0-9]*)(?:#|(?:/(?:[^~/]|~0|~1)*)*)$");
    pattern!(BYTE, r"(?m)^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$");
    pattern!(Z_ANCHOR, r"[^\\]\\Z");
    match format {
        "date" => date_ok(text),
        "time" => time_ok(text, true),
        "iso-time" => time_ok(text, false),
        "date-time" => date_time_ok(text, true),
        "iso-date-time" => date_time_ok(text, false),
        "duration" => text != "P" && DURATION.is_match(text) && text.find('T').is_none_or(|t| text[t + 1..].starts_with(|c: char| c.is_ascii_digit())),
        "uri" => text.contains(['/', ':']) && URI.is_match(text),
        "uri-reference" => URI_REFERENCE.is_match(text),
        "uri-template" => URI_TEMPLATE.is_match(text),
        "url" => url_ok(text),
        "email" => EMAIL.is_match(text),
        "hostname" => hostname_ok(text),
        "ipv4" => IPV4.is_match(text),
        "ipv6" => IPV6.is_match(text),
        "regex" => !Z_ANCHOR.is_match(text) && js_regex(text).is_ok(),
        "uuid" => UUID.is_match(text),
        "json-pointer" => JSON_POINTER.is_match(text),
        "json-pointer-uri-fragment" => JSON_POINTER_FRAGMENT.is_match(text),
        "relative-json-pointer" => RELATIVE_JSON_POINTER.is_match(text),
        "byte" => BYTE.is_match(text),
        _ => true,
    }
}

/// `format` on a number (`int32`, `int64`; `float`/`double` always pass).
fn number_format_ok(format: &str, n: f64) -> bool {
    match format {
        "int32" => n.fract() == 0.0 && n.is_finite() && (-2_147_483_648.0..=2_147_483_647.0).contains(&n),
        "int64" => n.fract() == 0.0 && n.is_finite(),
        _ => true,
    }
}

impl Compiled {
    /// `validate(value)`: `None` when valid, else Ajv's `errorsText`.
    pub fn check(&self, value: &Value) -> Option<String> {
        let mut failures = Vec::new();
        self.validate(&self.root, value, "", &mut failures, 0);
        if failures.is_empty() {
            return None;
        }
        Some(
            failures
                .iter()
                .map(|failure| format!("data{} {}", failure.path, failure.message))
                .collect::<Vec<_>>()
                .join(", "),
        )
    }

    fn validate(&self, schema: &Value, value: &Value, path: &str, out: &mut Vec<Failure>, depth: usize) {
        if depth > 128 {
            // A `$ref` cycle deeper than the subset follows fails the value
            // instead of passing it unchecked.
            out.push(Failure {
                path: path.into(),
                message: "exceeds the validation depth this runtime supports".into(),
            });
            return;
        }
        let schema = match schema {
            Value::Bool(true) => return,
            Value::Bool(false) => {
                out.push(Failure {
                    path: path.into(),
                    message: "boolean schema is false".into(),
                });
                return;
            }
            Value::Object(object) => object,
            _ => return,
        };
        let fail = |out: &mut Vec<Failure>, message: String| out.push(Failure { path: path.into(), message });
        if let Some(Value::String(reference)) = schema.get("$ref") {
            if let Some(target) = resolve_ref(&self.root, reference) {
                self.validate(target, value, path, out, depth + 1);
            }
        }
        // type
        if let Some(kind) = schema.get("type") {
            let names: Vec<&str> = match kind {
                Value::String(name) => vec![name.as_str()],
                Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
                _ => Vec::new(),
            };
            if !names.is_empty() && !names.iter().any(|name| type_matches(name, value)) {
                fail(out, format!("must be {}", names.join(",")));
                return;
            }
        }
        if let Some(constant) = schema.get("const") {
            if !equal(constant, value) {
                fail(out, "must be equal to constant".into());
            }
        }
        if let Some(Value::Array(options)) = schema.get("enum") {
            if !options.iter().any(|option| equal(option, value)) {
                fail(out, "must be equal to one of the allowed values".into());
            }
        }
        match value {
            Value::Number(number) => self.numeric(schema, number.as_f64().unwrap_or(f64::NAN), path, out),
            Value::String(text) => self.string(schema, text, path, out),
            Value::Array(items) => self.array(schema, items, path, out, depth),
            Value::Object(object) => self.object(schema, object, path, out, depth),
            _ => {}
        }
        if let Some(Value::Array(branches)) = schema.get("allOf") {
            for branch in branches {
                self.validate(branch, value, path, out, depth + 1);
            }
        }
        if let Some(Value::Array(branches)) = schema.get("anyOf") {
            let mut collected = Vec::new();
            let mut matched = false;
            for branch in branches {
                let mut inner = Vec::new();
                self.validate(branch, value, path, &mut inner, depth + 1);
                if inner.is_empty() {
                    matched = true;
                    break;
                }
                collected.extend(inner);
            }
            if !matched {
                out.extend(collected);
                fail(out, "must match a schema in anyOf".into());
            }
        }
        if let Some(Value::Array(branches)) = schema.get("oneOf") {
            let mut collected = Vec::new();
            let mut passing = 0;
            for branch in branches {
                let mut inner = Vec::new();
                self.validate(branch, value, path, &mut inner, depth + 1);
                if inner.is_empty() {
                    passing += 1;
                } else {
                    collected.extend(inner);
                }
            }
            if passing == 0 {
                out.extend(collected);
                fail(out, "must match exactly one schema in oneOf".into());
            } else if passing > 1 {
                fail(out, "must match exactly one schema in oneOf".into());
            }
        }
        if let Some(negated) = schema.get("not") {
            let mut inner = Vec::new();
            self.validate(negated, value, path, &mut inner, depth + 1);
            if inner.is_empty() {
                fail(out, "must NOT be valid".into());
            }
        }
    }

    fn numeric(&self, schema: &Map<String, Value>, n: f64, path: &str, out: &mut Vec<Failure>) {
        let mut fail = |message: String| out.push(Failure { path: path.into(), message });
        let get = |key: &str| schema.get(key).and_then(Value::as_f64);
        if let Some(max) = get("maximum").filter(|max| n > *max) {
            fail(format!("must be <= {}", number_text(max)));
        }
        if let Some(min) = get("minimum").filter(|min| n < *min) {
            fail(format!("must be >= {}", number_text(min)));
        }
        if let Some(max) = get("exclusiveMaximum").filter(|max| n >= *max) {
            fail(format!("must be < {}", number_text(max)));
        }
        if let Some(min) = get("exclusiveMinimum").filter(|min| n <= *min) {
            fail(format!("must be > {}", number_text(min)));
        }
        if let Some(Value::String(format)) = schema.get("format") {
            if !number_format_ok(format, n) {
                fail(format!("must match format \"{format}\""));
            }
        }
        if let Some(step) = get("multipleOf").filter(|step| *step != 0.0) {
            let ratio = n / step;
            if (ratio - ratio.round()).abs() > f64::EPSILON * ratio.abs().max(1.0) {
                fail(format!("must be multiple of {}", number_text(step)));
            }
        }
    }

    fn string(&self, schema: &Map<String, Value>, text: &str, path: &str, out: &mut Vec<Failure>) {
        let mut fail = |message: String| out.push(Failure { path: path.into(), message });
        let length = text.chars().count() as f64;
        if let Some(max) = schema.get("maxLength").and_then(Value::as_f64).filter(|max| length > *max) {
            fail(format!("must NOT have more than {} characters", number_text(max)));
        }
        if let Some(min) = schema.get("minLength").and_then(Value::as_f64).filter(|min| length < *min) {
            fail(format!("must NOT have fewer than {} characters", number_text(min)));
        }
        if let Some(Value::String(pattern)) = schema.get("pattern") {
            if js_regex(pattern).is_ok_and(|regex| !regex.test(text)) {
                fail(format!("must match pattern \"{pattern}\""));
            }
        }
        if let Some(Value::String(format)) = schema.get("format") {
            if !format_ok(format, text) {
                fail(format!("must match format \"{format}\""));
            }
        }
    }

    fn array(&self, schema: &Map<String, Value>, items: &[Value], path: &str, out: &mut Vec<Failure>, depth: usize) {
        let count = items.len() as f64;
        if let Some(max) = schema.get("maxItems").and_then(Value::as_f64).filter(|max| count > *max) {
            out.push(Failure {
                path: path.into(),
                message: format!("must NOT have more than {} items", number_text(max)),
            });
        }
        if let Some(min) = schema.get("minItems").and_then(Value::as_f64).filter(|min| count < *min) {
            out.push(Failure {
                path: path.into(),
                message: format!("must NOT have fewer than {} items", number_text(min)),
            });
        }
        if schema.get("uniqueItems") == Some(&Value::Bool(true)) {
            'outer: for j in (0..items.len()).rev() {
                for i in (0..j).rev() {
                    if equal(&items[i], &items[j]) {
                        out.push(Failure {
                            path: path.into(),
                            message: format!("must NOT have duplicate items (items ## {i} and {j} are identical)"),
                        });
                        break 'outer;
                    }
                }
            }
        }
        let prefix = schema.get("prefixItems").and_then(Value::as_array);
        let skip = prefix.map_or(0, Vec::len);
        if let Some(prefix) = prefix {
            for (index, (item, item_schema)) in items.iter().zip(prefix).enumerate() {
                self.validate(item_schema, item, &format!("{path}/{index}"), out, depth + 1);
            }
        }
        if let Some(item_schema) = schema.get("items") {
            for (index, item) in items.iter().enumerate().skip(skip) {
                self.validate(item_schema, item, &format!("{path}/{index}"), out, depth + 1);
            }
        }
        if let Some(contains) = schema.get("contains") {
            let any = items.iter().any(|item| {
                let mut inner = Vec::new();
                self.validate(contains, item, path, &mut inner, depth + 1);
                inner.is_empty()
            });
            if !any {
                out.push(Failure {
                    path: path.into(),
                    message: "must contain at least 1 valid item(s)".into(),
                });
            }
        }
    }

    fn object(&self, schema: &Map<String, Value>, object: &Map<String, Value>, path: &str, out: &mut Vec<Failure>, depth: usize) {
        let count = object.len() as f64;
        if let Some(max) = schema.get("maxProperties").and_then(Value::as_f64).filter(|max| count > *max) {
            out.push(Failure {
                path: path.into(),
                message: format!("must NOT have more than {} properties", number_text(max)),
            });
        }
        if let Some(min) = schema.get("minProperties").and_then(Value::as_f64).filter(|min| count < *min) {
            out.push(Failure {
                path: path.into(),
                message: format!("must NOT have fewer than {} properties", number_text(min)),
            });
        }
        if let Some(Value::Array(required)) = schema.get("required") {
            for key in required.iter().filter_map(Value::as_str) {
                if !object.contains_key(key) {
                    out.push(Failure {
                        path: path.into(),
                        message: format!("must have required property '{key}'"),
                    });
                }
            }
        }
        let empty = Map::new();
        let properties = schema.get("properties").and_then(Value::as_object).unwrap_or(&empty);
        let patterns: Vec<(JsRegExp, &Value)> = schema
            .get("patternProperties")
            .and_then(Value::as_object)
            .map(|patterns| {
                patterns
                    .iter()
                    .filter_map(|(pattern, sub)| js_regex(pattern).ok().map(|regex| (regex, sub)))
                    .collect()
            })
            .unwrap_or_default();
        if let Some(additional) = schema.get("additionalProperties") {
            for (key, entry) in object {
                if properties.contains_key(key) || patterns.iter().any(|(regex, _)| regex.test(key)) {
                    continue;
                }
                match additional {
                    Value::Bool(false) => out.push(Failure {
                        path: path.into(),
                        message: "must NOT have additional properties".into(),
                    }),
                    Value::Object(_) => {
                        self.validate(additional, entry, &format!("{path}/{}", pointer_segment(key)), out, depth + 1)
                    }
                    _ => {}
                }
            }
        }
        for (key, sub) in properties {
            if let Some(entry) = object.get(key) {
                self.validate(sub, entry, &format!("{path}/{}", pointer_segment(key)), out, depth + 1);
            }
        }
        for (regex, sub) in &patterns {
            for (key, entry) in object {
                if regex.test(key) {
                    self.validate(sub, entry, &format!("{path}/{}", pointer_segment(key)), out, depth + 1);
                }
            }
        }
    }
}
