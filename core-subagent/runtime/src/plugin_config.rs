//! JSON configuration validation for statically translated Schemastery declarations.
use crate::entry_yaml::{ordered_fields, snapshot};
use indexmap::IndexMap;
use serde_json::{Map, Value};
use std::sync::{LazyLock, OnceLock};

enum Kind {
    Any,
    Never,
    Boolean,
    String,
    Number,
    Const { value: Value },
    Union { choices: Vec<Node> },
    Object { fields: IndexMap<String, Node> },
    Array { inner: Box<Node> },
    Dict { inner: Box<Node> },
}

struct Node {
    kind: Kind,
    form_schema: OnceLock<Value>,
    volatile: bool,
    secret: bool,
    required: bool,
    loose: bool,
    fallback: Option<Value>,
    min: Option<f64>,
    max: Option<f64>,
    step: Option<f64>,
    pattern: Option<(&'static str, regex::Regex)>,
}

include!("plugin_config_catalog.rs");
include!("synced_config_catalog.rs");
include!("configured_host_plugins.rs");
include!("office_profile_schema.rs");

pub(crate) fn office_profile(input: &Value, home: &std::path::Path) -> Result<Value, String> {
    let node = lookup_office_profile("packages/document/office-kit/src/index.ts", "Config")
        .expect("generated Office profile");
    let mut config = node.resolve(Some(input), "$")?.ok_or("Missing Office configuration")?;
    let fields = config.as_object_mut().ok_or("Invalid Office configuration")?;
    // Config resolution uses JS numbers. All numeric options validated by this schema
    // are safe natural numbers. Convert their JSON representation for typed Rust fields.
    if let Kind::Object { fields: schema } = &node.kind {
        for (name, field) in schema {
            if matches!(field.kind, Kind::Number) {
                let n = fields[name].as_f64().ok_or("Invalid Office limit")?;
                fields.insert(name.clone(), Value::from(n as u64));
            }
        }
    }
    let absolute = |value: &Value| value.as_str()
        .is_some_and(|s| crate::session_files::absolute(&s.into()));
    if config["fontDirectories"].as_array().is_some_and(|items| items.iter().any(|v| !absolute(v))) {
        return Err("fontDirectories must contain absolute paths.".into());
    }
    if config["fontFallbacks"].as_array().into_iter().flatten().any(|group| {
        group.as_array().is_none_or(|names| names.iter().any(|name| name.as_str().is_none_or(|s|
            s.encode_utf16().all(|unit| crate::js_text::space(&unit)))))
    }) {
        return Err("Font fallback groups must contain nonblank family names.".into());
    }
    if config["maxSourceBytes"].as_u64() < config["maxInputBytes"].as_u64() {
        return Err("maxSourceBytes must be at least maxInputBytes.".into());
    }
    if config["outputDirectory"].is_null() {
        let dir = home.join("office-kit").join("outputs");
        config["outputDirectory"] = Value::String(dir.to_str().ok_or("Office output path is not Unicode")?.to_owned());
    }
    if !absolute(&config["outputDirectory"]) {
        return Err("outputDirectory must be an absolute path.".into());
    }
    for kind in ["office", "pdf"] {
        let mut seen = std::collections::HashSet::new();
        for renderer in config["renderers"][kind].as_array().ok_or("Missing renderer list")? {
            if !seen.insert(renderer.as_str().ok_or("Unknown document renderer")?) {
                return Err(format!("renderers.{kind} must not repeat a renderer."));
            }
        }
        if kind == "office" && seen.contains("poppler") {
            return Err("renderers.office must not include poppler, which renders only pdf.".into());
        }
    }
    Ok(config)
}

// Model the JSON snapshot behind a volatile reference. Only the projected fields
// cross IPC. Ordinary Config resolution retains its separate validation contract.
impl Node {
    fn structural_schema(&self) -> &Value {
        self.form_schema.get_or_init(|| {
            use serde_json::json;
            let mut schema = match &self.kind {
                Kind::Object { fields } => {
                    let dict: Map<_,_> = fields.iter().map(|(k,v)| (k.clone(),v.structural_schema().clone())).collect();
                    json!({"type":"object","dict":dict})
                }
                Kind::Union { choices } => json!({"type":"union","list":choices.iter().map(Node::structural_schema).collect::<Vec<_>>()}),
                Kind::Array { inner } => json!({"type":"array","inner":inner.structural_schema()}),
                Kind::Dict { inner } => json!({"type":"dict","inner":inner.structural_schema()}),
                Kind::Const { value } => json!({"type":"const","value":value}),
                Kind::Any => json!({"type":"any"}),
                Kind::Never => json!({"type":"never"}),
                Kind::Boolean => json!({"type":"boolean"}),
                Kind::String => json!({"type":"string"}),
                Kind::Number => json!({"type":"number"}),
            };
            let mut meta = Map::new();
            if self.secret { meta.insert("role".into(), json!("secret")); }
            if self.volatile { meta.insert("volatile".into(), json!(true)); }
            if let Some(value) = &self.fallback { meta.insert("default".into(), value.clone()); }
            if self.required { meta.insert("required".into(), json!(true)); }
            schema["meta"] = Value::Object(meta);
            schema
        })
    }
}

fn contains_expression(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.contains_key("__jsExpr") || map.values().any(contains_expression),
        Value::Array(items) => items.iter().any(contains_expression),
        _ => false,
    }
}

fn lossless_json(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.values().all(lossless_json),
        Value::Array(items) => items.iter().all(lossless_json),
        Value::Number(n) => !n.as_f64().is_some_and(|v| v == 0.0 && v.is_sign_negative()),
        _ => true,
    }
}

fn project(node: &Node, raw: Option<&Value>) -> Result<Option<Value>, String> {
    if raw.is_some_and(contains_expression) {
        return Ok(None);
    }
    let Kind::Object { fields } = &node.kind else {
        return Ok(None);
    };
    if !fields.values().any(|field| field.volatile) {
        return Ok(None);
    }
    let effective = node.resolve(raw, "$")?;
    publish_resolved(node, effective.as_ref())
}

fn publish_resolved(node: &Node, effective: Option<&Value>) -> Result<Option<Value>, String> {
    let Kind::Object { fields } = &node.kind else {
        return Ok(None);
    };
    if !fields.values().any(|field| field.volatile) {
        return Ok(None);
    }
    let mut values = Map::new();
    for (key, field) in fields.iter().filter(|(_, field)| field.volatile) {
        if let Some(mut value) = effective
            .and_then(|v| v.get(key))
            .and_then(|v| crate::settings_form::published_value(field.structural_schema(), v))
        {
            if !lossless_json(&value) {
                return Err(format!("Config field {key} is not lossless JSON"));
            }
            normalize_json_numbers(&mut value);
            values.insert(key.clone(), value);
        }
    }
    Ok(Some(Value::Object(values)))
}

/// A Cordis fiber resolves its entire Config before invoking the registration function.
/// An invalid Config leaves the fiber inactive, so it contributes no callbacks or namespaces.
pub(crate) fn active_settings(path: &str, raw: Option<&Value>) -> Result<Option<Value>, String> {
    let schema = lookup_synced(path, "Config").ok_or_else(|| format!("Missing synced schema for {path}"))?;
    if raw.is_some_and(contains_expression) {
        return Err("settings: unresolved profile expression".into());
    }
    Ok(schema.resolve(raw, "$").ok().flatten())
}

pub fn desktop_synced(path: &str, raw: Option<&Value>) -> Result<Option<Value>, String> {
    let schema =
        lookup_synced(path, "Config").ok_or_else(|| format!("Missing synced schema for {path}"))?;
    project(schema, raw)
}

/// Evaluate one source declaration. A missing input/output remains distinct from JSON null.
pub fn resolve(path: &str, owner: &str, value: Option<&Value>) -> Result<Option<Value>, String> {
    let node = lookup(path, owner)
        .ok_or_else(|| format!("Missing configuration declaration {path}::{owner}"))?;
    let mut result = node.resolve(value, "$")?;
    if let Some(value) = &mut result {
        normalize_json_numbers(value);
    }
    Ok(result)
}

// JSON from a native parser can retain exact 64-bit integers that the original
// loader already rounded to a JavaScript Number before validating the config.
fn normalize_json_numbers(value: &mut Value) {
    const SAFE: u64 = (1u64 << 53) - 1;
    match value {
        Value::Number(n)
            if n.as_u64().is_some_and(|v| v > SAFE)
                || n.as_i64().is_some_and(|v| v.unsigned_abs() > SAFE) =>
        {
            *value = Value::from(n.as_f64().expect("integer converts to binary64"));
        }
        Value::Array(a) => a.iter_mut().for_each(normalize_json_numbers),
        Value::Object(o) => o.values_mut().for_each(normalize_json_numbers),
        _ => {}
    }
}

fn message(path: &str, reason: String) -> String {
    if path == "$" {
        reason
    } else {
        format!("{path} {reason}")
    }
}

fn text(value: &Value) -> Result<String, String> {
    match value {
        Value::Object(map) if map.contains_key("toString") => {
            Err("Cannot convert object to primitive value".into())
        }
        Value::Object(_) => Ok("[object Object]".into()),
        Value::Array(items) => items
            .iter()
            .map(|v| {
                if v.is_null() {
                    Ok(String::new())
                } else {
                    text(v)
                }
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|parts| parts.join(",")),
        Value::String(s) => Ok(s.clone()),
        _ => Ok(snapshot(value)),
    }
}

pub(crate) fn inherits(key: &str) -> bool {
    matches!(
        key,
        "__proto__"
            | "constructor"
            | "toString"
            | "toLocaleString"
            | "valueOf"
            | "isPrototypeOf"
            | "hasOwnProperty"
            | "propertyIsEnumerable"
            | "__defineGetter__"
            | "__defineSetter__"
            | "__lookupGetter__"
            | "__lookupSetter__"
    )
}

impl Node {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            form_schema: OnceLock::new(),
            volatile: false,
            secret: false,
            required: false,
            loose: false,
            fallback: None,
            min: None,
            max: None,
            step: None,
            pattern: None,
        }
    }

    fn resolve(&self, input: Option<&Value>, path: &str) -> Result<Option<Value>, String> {
        let value = match input.filter(|v| !v.is_null()) {
            Some(value) => value,
            None if self.required => return Err(message(path, "missing required value".into())),
            None => match self.fallback.as_ref().filter(|v| !v.is_null()) {
                Some(value) => value,
                None => return Ok(input.cloned()),
            },
        };
        match self.validate(value, path) {
            Err(_) if self.loose => Ok(self.fallback.clone()),
            other => other,
        }
    }

    fn range(&self, n: f64, label: &str, path: &str, skip_min: bool) -> Result<(), String> {
        for (bound, op, failed) in [
            (self.max, "<=", self.max.is_some_and(|max| n > max)),
            (
                self.min,
                ">=",
                !skip_min && self.min.is_some_and(|min| n < min),
            ),
        ] {
            if let Some(bound) = bound.filter(|_| failed) {
                return Err(message(
                    path,
                    format!(
                        "expected {label} {op} {} but got {}",
                        snapshot(&Value::from(bound)),
                        snapshot(&Value::from(n))
                    ),
                ));
            }
        }
        Ok(())
    }

    fn label(&self, inline: bool) -> String {
        match &self.kind {
            Kind::Number => "number".into(),
            Kind::Boolean => "boolean".into(),
            Kind::String => "string".into(),
            Kind::Any => "any".into(),
            Kind::Never => "never".into(),
            Kind::Const { value } => snapshot(value),
            Kind::Union { choices } => {
                let list = choices
                    .iter()
                    .map(|n| n.label(false))
                    .collect::<Vec<_>>()
                    .join(" | ");
                if inline {
                    format!("({list})")
                } else {
                    list
                }
            }
            Kind::Array { inner } => format!("{}[]", inner.label(true)),
            Kind::Dict { inner } => format!("{{ [key: string]: {} }}", inner.label(false)),
            Kind::Object { fields } if fields.is_empty() => "{}".into(),
            Kind::Object { fields } => format!(
                "{{ {} }}",
                fields
                    .iter()
                    .map(|(k, n)| format!(
                        "{k}{}: {}",
                        if n.required { "" } else { "?" },
                        n.label(false)
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }

    fn validate(&self, value: &Value, path: &str) -> Result<Option<Value>, String> {
        let expected = |what: &str| -> Result<Option<Value>, String> {
            Err(message(
                path,
                format!("expected {what} but got {}", text(value)?),
            ))
        };
        match &self.kind {
            Kind::Any => {}
            Kind::Never => return expected("nullable"),
            Kind::Boolean if !value.is_boolean() => return expected("boolean"),
            Kind::Boolean => {}
            Kind::String => {
                let Some(s) = value.as_str() else {
                    return expected("string");
                };
                if let Some((literal, pattern)) = &self.pattern {
                    if !pattern.is_match(s) {
                        return Err(message(path, format!("expect string to match regexp {literal}")));
                    }
                }
                self.range(
                    s.encode_utf16().count() as f64,
                    "string length",
                    path,
                    false,
                )?;
            }
            Kind::Number => {
                let Some(n) = value.as_f64() else {
                    return expected("number");
                };
                self.range(n, "number", path, false)?;
                if let Some(step) = self.step.filter(|s| *s != 0.0) {
                    if (n - self.min.unwrap_or(0.0)) % step.abs() != 0.0 {
                        return Err(message(
                            path,
                            format!(
                                "expected number multiple of {} but got {}",
                                snapshot(&Value::from(step)),
                                snapshot(value)
                            ),
                        ));
                    }
                }
            }
            Kind::Const { value: lit } => {
                if value != lit && !(lit.is_number() && value.as_f64() == lit.as_f64()) {
                    return expected(&text(lit)?);
                }
                return Ok(Some(lit.clone()));
            }
            Kind::Union { choices } => {
                for item in choices {
                    if let Ok(result) = item.resolve(Some(value), path) {
                        return Ok(result);
                    }
                }
                return Err(message(
                    path,
                    format!("expected {} but got {}", self.label(false), snapshot(value)),
                ));
            }
            Kind::Array { inner } => {
                let Some(items) = value.as_array() else {
                    return expected("array");
                };
                self.range(
                    items.len() as f64,
                    "array length",
                    path,
                    inner.fallback.as_ref().is_some_and(|v| !v.is_null()),
                )?;
                let mut out = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    out.push(
                        inner
                            .resolve(Some(item), &format!("{path}[{i}]"))?
                            .unwrap_or(Value::Null),
                    );
                }
                return Ok(Some(Value::Array(out)));
            }
            Kind::Dict { inner } => {
                let Some(data) = value.as_object() else {
                    return expected("object");
                };
                let mut out = Map::new();
                for (k, v) in ordered_fields(data) {
                    let result = inner.resolve(Some(v), &format!("{path}.{k}"))?;
                    if let Some(v) = result.filter(|_| k != "__proto__") {
                        out.insert(k.clone(), v);
                    }
                }
                return Ok(Some(Value::Object(out)));
            }
            Kind::Object { fields } => {
                let Some(data) = value.as_object() else {
                    return expected("object");
                };
                let mut out = Map::new();
                for (k, node) in fields {
                    if let Some(v) = node.resolve(data.get(k), &format!("{path}.{k}"))? {
                        if !v.is_null() || data.contains_key(k) {
                            out.insert(k.clone(), v);
                        }
                    }
                }
                for (k, v) in ordered_fields(data) {
                    if !fields.contains_key(k) && !inherits(k) {
                        out.insert(k.clone(), v.clone());
                    }
                }
                return Ok(Some(Value::Object(out)));
            }
        }
        Ok(Some(value.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_removes_nested_secrets_from_every_union_branch() {
        let secret = || Node {
            secret: true,
            ..Node::new(Kind::Any)
        };
        let object = |pairs: Vec<(&str, Node)>| {
            Node::new(Kind::Object {
                fields: pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect(),
            })
        };
        let both = Node {
            volatile: true,
            ..Node::new(Kind::Union {
                choices: vec![
                    object(vec![("token", secret())]),
                    object(vec![
                        (
                            "list",
                            Node::new(Kind::Array {
                                inner: Box::new(secret()),
                            }),
                        ),
                        (
                            "accounts",
                            Node::new(Kind::Dict {
                                inner: Box::new(object(vec![("key", secret())])),
                            }),
                        ),
                    ]),
                ],
            })
        };
        let schema = object(vec![
            ("published", both),
            ("omitted", Node::new(Kind::String)),
        ]);
        let input = serde_json::json!({"published":{"token":"hidden","list":[1,2],"accounts":{"a":{"key":7,"label":"yes"}},"kept":0},"omitted":"host-only"});
        assert_eq!(
            project(&schema, Some(&input)).unwrap(),
            Some(
                serde_json::json!({"published":{"list":[],"accounts":{"a":{"label":"yes"}},"kept":0}})
            )
        );
        assert_eq!(project(&schema, None).unwrap(), Some(serde_json::json!({})));
        assert_eq!(
            project(
                &schema,
                Some(&serde_json::json!({"published":{"__jsExpr":"ctx.flag"}}))
            )
            .unwrap(),
            None
        );
    }

    #[test]
    fn extra_json_values_use_javascript_number_precision() {
        let input: Value =
            serde_json::from_str(r#"{"root":"data","extra":[9007199254740993,-9007199254740993]}"#)
                .unwrap();
        let output = resolve(
            "packages/storage/storage-json/src/index.ts",
            "Config",
            Some(&input),
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            snapshot(&output["extra"]),
            "[9007199254740992,-9007199254740992]"
        );
        assert!(output["extra"][0].is_f64());
        assert_eq!(input["extra"][0].as_u64(), Some(9_007_199_254_740_993));
    }
}

#[cfg(test)]
mod office_profile_tests {
    use super::office_profile;
    use serde_json::json;

    #[test]
    fn office_defaults_and_source_constructor_checks() {
        let home = std::env::temp_dir();
        let config = office_profile(&json!({"timeoutMs": 400.0}), &home).unwrap();
        assert_eq!(config["timeoutMs"].as_u64(), Some(400));
        assert_eq!(config["maxConcurrentConversions"], 2);
        assert_eq!(config["outputDirectory"].as_str(), home.join("office-kit").join("outputs").to_str());
        assert!(config.get("fontDirectories").is_none());
        for invalid in [
            json!({"fontDirectories":["relative"]}),
            json!({"fontFallbacks":[["A"," "]]}),
            json!({"maxSourceBytes":1}),
            json!({"outputDirectory":"relative"}),
            json!({"timeoutMs":0}),
            json!({"renderers":{"office":["poppler"]}}),
            json!({"renderers":{"pdf":["poppler","poppler"]}}),
        ] {
            assert!(office_profile(&invalid, &home).is_err(), "{invalid}");
        }
    }
}
