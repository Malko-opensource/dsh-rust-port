//! Server configuration (packages/mcp/mcp-client/src/config.ts): the stdio
//! and Streamable HTTP schemas with their defaults, resolved with
//! Schemastery's rules and messages, and the reconnect policy
//! (`resolveReconnectPolicy`).
use serde_json::{json, Map, Value};

/// `MAX_TIMER_DELAY_MS`.
pub const MAX_TIMER_DELAY_MS: f64 = 2_147_483_647.0;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;
pub const DEFAULT_TOOL_CALL_TIMEOUT_MS: f64 = 60_000.0;
pub const DEFAULT_CLOSE_TIMEOUT_MS: f64 = 5_000.0;
pub const DEFAULT_CATALOG_DESCRIPTION_MAX_LENGTH: f64 = 160.0;
pub const DEFAULT_MAX_INSTRUCTION_BYTES: f64 = 32_768.0;
/// `SERVER_NAME_PATTERN` as Schemastery prints it.
pub const SERVER_NAME_PATTERN: &str = "/^[A-Za-z0-9_-]{1,32}$/";

pub fn server_name_ok(name: &str) -> bool {
    !name.is_empty() && name.len() <= 32 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// One resolved transport.
#[derive(Clone, Debug, PartialEq)]
pub enum TransportConfig {
    Stdio {
        command: String,
        args: Vec<String>,
        env: Vec<(String, String)>,
        cwd: String,
    },
    Http {
        url: String,
        headers: Vec<(String, String)>,
        /// The OAuth section, when present (refused by this port).
        oauth: Option<Value>,
    },
}

/// One resolved server configuration (`Config`).
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub server_name: String,
    pub transport: TransportConfig,
    pub tool_call_timeout_ms: f64,
    pub startup_timeout_ms: Option<f64>,
    pub close_timeout_ms: f64,
    pub expand_templates: bool,
    pub fail_on_startup_error: bool,
    pub max_instruction_bytes: f64,
    pub reconnect: Option<Value>,
    pub on_demand: bool,
    pub catalog_description_max_length: f64,
    /// The resolved JSON value, as the original passes it around.
    pub json: Value,
    /// The launch environment's proxy policy (set by the binding; `None`
    /// connects directly).
    pub proxy: Option<crate::plugins::mcp::wire::proxy::Policy>,
}

impl Config {
    pub fn is_stdio(&self) -> bool {
        matches!(self.transport, TransportConfig::Stdio { .. })
    }

    pub fn has_oauth(&self) -> bool {
        matches!(&self.transport, TransportConfig::Http { oauth: Some(_), .. })
    }

    /// `hasOAuthWithAuthorizationHeader`.
    pub fn oauth_with_authorization_header(&self) -> bool {
        match &self.transport {
            TransportConfig::Http { oauth: Some(_), headers, .. } => {
                headers.iter().any(|(name, _)| name.to_lowercase() == "authorization")
            }
            _ => false,
        }
    }

    /// A copy with resolved transport strings (`McpTemplateBinding.resolve`).
    pub fn with_transport(&self, transport: TransportConfig) -> Config {
        let mut json = self.json.clone();
        match &transport {
            TransportConfig::Stdio { command, args, env, cwd } => {
                json["command"] = json!(command);
                json["args"] = json!(args);
                json["env"] = Value::Object(env.iter().map(|(k, v)| (k.clone(), json!(v))).collect());
                json["cwd"] = json!(cwd);
            }
            TransportConfig::Http { url, headers, .. } => {
                json["url"] = json!(url);
                json["headers"] = Value::Object(headers.iter().map(|(k, v)| (k.clone(), json!(v))).collect());
            }
        }
        Config {
            transport,
            json,
            ..self.clone()
        }
    }
}

/// A JS `String(value)` for Schemastery messages.
pub(crate) fn text(value: Option<&Value>) -> String {
    match value {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Object(_)) => "[object Object]".into(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| if item.is_null() { String::new() } else { text(Some(item)) })
            .collect::<Vec<_>>()
            .join(","),
        Some(other) => crate::plugins::mcp::wire::js_json::stringify(other),
    }
}

fn number_text(n: f64) -> String {
    crate::plugins::mcp::wire::js_json::number_text(n)
}

/// Schemastery's path prefix (`$.a.b`, or nothing at the root).
fn at(path: &[String]) -> String {
    let mut prefix = "$".to_owned();
    for segment in path {
        prefix.push('.');
        prefix.push_str(segment);
    }
    prefix
}

pub(crate) fn fail(path: &[String], message: impl AsRef<str>) -> String {
    let prefix = at(path);
    if prefix == "$" {
        message.as_ref().to_owned()
    } else {
        format!("{prefix} {}", message.as_ref())
    }
}

pub(crate) fn child(path: &[String], key: &str) -> Vec<String> {
    let mut next = path.to_vec();
    next.push(key.to_owned());
    next
}

pub(crate) struct NumberRule {
    pub(crate) min: Option<f64>,
    pub(crate) max: Option<f64>,
    pub(crate) step: Option<f64>,
}

fn is_multiple_of(data: f64, min: f64, step: f64) -> bool {
    let step = step.abs();
    (data - min) % step == 0.0
}

pub(crate) fn number(object: &Map<String, Value>, key: &str, path: &[String], rule: NumberRule, fallback: Option<f64>) -> Result<Option<f64>, String> {
    let here = child(path, key);
    let value = match object.get(key).filter(|value| !value.is_null()) {
        Some(value) => value,
        None => return Ok(fallback),
    };
    let Some(n) = value.as_f64() else {
        return Err(fail(&here, format!("expected number but got {}", text(Some(value)))));
    };
    if let Some(max) = rule.max.filter(|max| n > *max) {
        return Err(fail(&here, format!("expected number <= {} but got {}", number_text(max), number_text(n))));
    }
    if let Some(min) = rule.min.filter(|min| n < *min) {
        return Err(fail(&here, format!("expected number >= {} but got {}", number_text(min), number_text(n))));
    }
    if let Some(step) = rule.step {
        if !is_multiple_of(n, rule.min.unwrap_or(0.0), step) {
            return Err(fail(
                &here,
                format!("expected number multiple of {} but got {}", number_text(step), number_text(n)),
            ));
        }
    }
    Ok(Some(n))
}

pub(crate) fn boolean(object: &Map<String, Value>, key: &str, path: &[String], fallback: bool) -> Result<bool, String> {
    match object.get(key).filter(|value| !value.is_null()) {
        None => Ok(fallback),
        Some(Value::Bool(value)) => Ok(*value),
        Some(other) => Err(fail(&child(path, key), format!("expected boolean but got {}", text(Some(other))))),
    }
}

pub(crate) fn string(object: &Map<String, Value>, key: &str, path: &[String], required: bool, fallback: Option<&str>) -> Result<Option<String>, String> {
    let here = child(path, key);
    match object.get(key).filter(|value| !value.is_null()) {
        None if required => Err(fail(&here, "missing required value")),
        None => Ok(fallback.map(str::to_owned)),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(other) => Err(fail(&here, format!("expected string but got {}", text(Some(other))))),
    }
}

pub(crate) fn dict(object: &Map<String, Value>, key: &str, path: &[String]) -> Result<Vec<(String, String)>, String> {
    let here = child(path, key);
    match object.get(key).filter(|value| !value.is_null()) {
        None => Ok(Vec::new()),
        Some(Value::Object(map)) => {
            let mut out = Vec::new();
            for (name, value) in crate::entry_yaml::ordered_fields(map) {
                match value {
                    Value::String(text) if name != "__proto__" => out.push((name.clone(), text.clone())),
                    Value::String(_) => {}
                    Value::Null => {}
                    other => {
                        return Err(fail(&child(&here, name), format!("expected string but got {}", text(Some(other)))))
                    }
                }
            }
            Ok(out)
        }
        Some(other) => Err(fail(&here, format!("expected object but got {}", text(Some(other))))),
    }
}

fn reconnect(object: &Map<String, Value>, path: &[String]) -> Result<Option<Value>, String> {
    let here = child(path, "reconnect");
    let Some(value) = object.get("reconnect").filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    let Some(map) = value.as_object() else {
        return Err(fail(&here, format!("expected object but got {}", text(Some(value)))));
    };
    let delay = || NumberRule {
        min: Some(1.0),
        max: Some(MAX_TIMER_DELAY_MS),
        step: None,
    };
    let enabled = boolean(map, "enabled", &here, true)?;
    let initial = number(map, "initialDelayMs", &here, delay(), Some(500.0))?;
    let max = number(map, "maxDelayMs", &here, delay(), Some(30_000.0))?;
    let attempts = number(
        map,
        "maxAttempts",
        &here,
        NumberRule {
            min: Some(1.0),
            max: Some(MAX_SAFE_INTEGER),
            step: Some(1.0),
        },
        Some(10.0),
    )?;
    let mut out = Map::new();
    out.insert("enabled".into(), json!(enabled));
    out.insert("initialDelayMs".into(), crate::plugins::mcp::client::js_number(initial.unwrap_or(500.0)));
    out.insert("maxDelayMs".into(), crate::plugins::mcp::client::js_number(max.unwrap_or(30_000.0)));
    out.insert("maxAttempts".into(), crate::plugins::mcp::client::js_number(attempts.unwrap_or(10.0)));
    for (key, value) in map {
        if !out.contains_key(key) {
            out.insert(key.clone(), value.clone());
        }
    }
    Ok(Some(Value::Object(out)))
}

/// Resolve one configuration through its transport's schema (`StdioSchema`
/// or `StreamableHttpSchema`); `path` prefixes every failure.
pub fn resolve(input: &Value, path: &[String]) -> Result<Config, String> {
    let Some(object) = input.as_object() else {
        return Err(fail(path, format!("expected object but got {}", text(Some(input)))));
    };
    let transport_kind = object.get("transport").and_then(Value::as_str).unwrap_or_default();
    let stdio = match transport_kind {
        "stdio" => true,
        "streamable-http" => false,
        _ => {
            return Err(fail(
                &child(path, "transport"),
                format!("expected stdio but got {}", text(object.get("transport"))),
            ))
        }
    };
    let mut json = Map::new();
    json.insert("transport".into(), json!(transport_kind));
    let oauth = if stdio {
        None
    } else {
        let value = object.get("oauth").filter(|value| !value.is_null()).cloned();
        if let Some(value) = &value {
            json.insert("oauth".into(), value.clone());
        }
        value
    };
    let server_name = string(object, "serverName", path, true, None)?.unwrap_or_default();
    if !server_name_ok(&server_name) {
        return Err(fail(
            &child(path, "serverName"),
            format!("expect string to match regexp {SERVER_NAME_PATTERN}"),
        ));
    }
    json.insert("serverName".into(), json!(server_name));
    let transport = if stdio {
        let command = string(object, "command", path, true, None)?.unwrap_or_default();
        let args = match object.get("args").filter(|value| !value.is_null()) {
            None => Vec::new(),
            Some(Value::Array(items)) => {
                let mut out = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    match item {
                        Value::String(text) => out.push(text.clone()),
                        other => {
                            let mut here = at(&child(path, "args"));
                            here.push_str(&format!("[{index}]"));
                            return Err(format!("{here} expected string but got {}", text(Some(other))));
                        }
                    }
                }
                out
            }
            Some(other) => {
                return Err(fail(&child(path, "args"), format!("expected array but got {}", text(Some(other)))))
            }
        };
        let env = dict(object, "env", path)?;
        let cwd = string(object, "cwd", path, false, Some(""))?.unwrap_or_default();
        json.insert("command".into(), json!(command));
        json.insert("args".into(), json!(args));
        json.insert(
            "env".into(),
            Value::Object(env.iter().map(|(k, v)| (k.clone(), json!(v))).collect()),
        );
        json.insert("cwd".into(), json!(cwd));
        TransportConfig::Stdio { command, args, env, cwd }
    } else {
        let url = string(object, "url", path, true, None)?.unwrap_or_default();
        let headers = dict(object, "headers", path)?;
        json.insert("url".into(), json!(url));
        json.insert(
            "headers".into(),
            Value::Object(headers.iter().map(|(k, v)| (k.clone(), json!(v))).collect()),
        );
        TransportConfig::Http { url, headers, oauth }
    };
    let timer = || NumberRule {
        min: Some(1.0),
        max: Some(MAX_TIMER_DELAY_MS),
        step: None,
    };
    let none = || NumberRule {
        min: None,
        max: None,
        step: None,
    };
    let tool_call_timeout_ms = number(object, "toolCallTimeoutMs", path, none(), Some(DEFAULT_TOOL_CALL_TIMEOUT_MS))?
        .unwrap_or(DEFAULT_TOOL_CALL_TIMEOUT_MS);
    let startup_timeout_ms = number(object, "startupTimeoutMs", path, timer(), None)?;
    let close_timeout_ms =
        number(object, "closeTimeoutMs", path, timer(), Some(DEFAULT_CLOSE_TIMEOUT_MS))?.unwrap_or(DEFAULT_CLOSE_TIMEOUT_MS);
    let expand_templates = boolean(object, "expandTemplates", path, false)?;
    let fail_on_startup_error = boolean(object, "failOnStartupError", path, false)?;
    let max_instruction_bytes = number(
        object,
        "maxInstructionBytes",
        path,
        NumberRule {
            min: Some(1.0),
            max: None,
            step: Some(1.0),
        },
        Some(DEFAULT_MAX_INSTRUCTION_BYTES),
    )?
    .unwrap_or(DEFAULT_MAX_INSTRUCTION_BYTES);
    let reconnect = reconnect(object, path)?;
    let on_demand = match object.get("toolLoading").filter(|value| !value.is_null()) {
        None => false,
        Some(Value::String(mode)) if mode == "eager" => false,
        Some(Value::String(mode)) if mode == "on-demand" => true,
        Some(other) => {
            return Err(fail(
                &child(path, "toolLoading"),
                format!("expected eager | on-demand but got {}", text(Some(other))),
            ))
        }
    };
    let catalog_description_max_length = number(
        object,
        "catalogDescriptionMaxLength",
        path,
        NumberRule {
            min: Some(4.0),
            max: None,
            step: Some(1.0),
        },
        Some(DEFAULT_CATALOG_DESCRIPTION_MAX_LENGTH),
    )?
    .unwrap_or(DEFAULT_CATALOG_DESCRIPTION_MAX_LENGTH);
    use crate::plugins::mcp::client::js_number;
    json.insert("toolCallTimeoutMs".into(), js_number(tool_call_timeout_ms));
    if let Some(startup) = startup_timeout_ms {
        json.insert("startupTimeoutMs".into(), js_number(startup));
    }
    json.insert("closeTimeoutMs".into(), js_number(close_timeout_ms));
    json.insert("expandTemplates".into(), json!(expand_templates));
    json.insert("failOnStartupError".into(), json!(fail_on_startup_error));
    json.insert("maxInstructionBytes".into(), js_number(max_instruction_bytes));
    if let Some(reconnect) = &reconnect {
        json.insert("reconnect".into(), reconnect.clone());
    }
    json.insert("toolLoading".into(), json!(if on_demand { "on-demand" } else { "eager" }));
    json.insert("catalogDescriptionMaxLength".into(), js_number(catalog_description_max_length));
    for (key, value) in object {
        if !json.contains_key(key) && !value.is_null() && key != "oauth" {
            json.insert(key.clone(), value.clone());
        }
    }
    Ok(Config {
        server_name,
        transport,
        tool_call_timeout_ms,
        startup_timeout_ms,
        close_timeout_ms,
        expand_templates,
        fail_on_startup_error,
        max_instruction_bytes,
        reconnect,
        on_demand,
        catalog_description_max_length,
        json: Value::Object(json),
        proxy: None,
    })
}

/// `ResolvedReconnectPolicy`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReconnectPolicy {
    pub enabled: bool,
    pub initial_delay_ms: f64,
    pub max_delay_ms: f64,
    pub max_attempts: f64,
}

/// `resolveReconnectPolicy(config, path)`.
pub fn resolve_reconnect_policy(config: Option<&Value>, path: &str) -> Result<ReconnectPolicy, String> {
    const KEYS: &[&str] = &["enabled", "initialDelayMs", "maxDelayMs", "maxAttempts"];
    let map = config.and_then(Value::as_object);
    if let Some(map) = map {
        for key in map.keys() {
            if !KEYS.contains(&key.as_str()) {
                return Err(format!("{path}.{key} is not a reconnect option"));
            }
        }
    }
    let get = |key: &str| map.and_then(|map| map.get(key)).filter(|value| !value.is_null());
    let enabled = get("enabled").and_then(Value::as_bool).unwrap_or(true);
    let initial = get("initialDelayMs").and_then(Value::as_f64).unwrap_or(500.0);
    let max = get("maxDelayMs").and_then(Value::as_f64).unwrap_or(30_000.0);
    let attempts = get("maxAttempts").and_then(Value::as_f64).unwrap_or(10.0);
    let max_text = number_text(MAX_TIMER_DELAY_MS);
    if !initial.is_finite() || initial <= 0.0 || initial > MAX_TIMER_DELAY_MS {
        return Err(format!(
            "{path}.initialDelayMs must be a positive finite number no greater than {max_text}"
        ));
    }
    if !max.is_finite() || max <= 0.0 || max > MAX_TIMER_DELAY_MS {
        return Err(format!("{path}.maxDelayMs must be a positive finite number no greater than {max_text}"));
    }
    if initial > max {
        return Err(format!("{path}.initialDelayMs must be less than or equal to maxDelayMs"));
    }
    if attempts.fract() != 0.0 || !attempts.is_finite() || attempts < 1.0 {
        return Err(format!("{path}.maxAttempts must be a positive integer"));
    }
    Ok(ReconnectPolicy {
        enabled,
        initial_delay_ms: initial,
        max_delay_ms: max,
        max_attempts: attempts,
    })
}
