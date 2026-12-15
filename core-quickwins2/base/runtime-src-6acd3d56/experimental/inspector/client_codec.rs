//! The Client extension frames carried on `/ingest`: `shared/bridge/messages/runtime/`
//! (`frames.ts`, `console-frames.ts`, `command-codec.ts`, `value-codec.ts`),
//! `shared/bridge/messages/sources/` (`frames.ts`, `codec.ts`) and
//! `shared/cordis/object-reference.ts`. Each parser validates the exact field set with the
//! original messages; commands, results and events stay JSON values once validated, because an
//! exact-key object rebuilt field by field equals its input.

use super::frames::{field_id, finite_number, has_tag, is_version, safe_integer, utf16_len, SourceCapability};
use super::json::{
    exact_keys, exact_object, is_json_value, optional_boolean, optional_non_negative_number, optional_string, wire_id,
};
use serde_json::{Map, Value};

/// A Client response outcome: the validated `result`, or a deliberate error.
#[derive(Clone, Debug, PartialEq)]
pub enum ClientOutcome {
    Ok(Value),
    Err { code: String, message: String },
}

/// `client-runtime/response` or `client-sources/response`.
#[derive(Clone, Debug, PartialEq)]
pub struct ClientResponseFrame {
    pub source_id: String,
    pub generation: String,
    pub session_id: String,
    pub request_id: String,
    pub outcome: ClientOutcome,
}

/// `client-console/event`; `event` is a validated `RuntimeConsoleBackendEvent`.
#[derive(Clone, Debug, PartialEq)]
pub struct ClientConsoleEventFrame {
    pub source_id: String,
    pub generation: String,
    pub session_id: String,
    pub event: Value,
}

const RUNTIME_ERROR_CODES: [&str; 6] =
    ["invalid-request", "object-not-found", "unsupported", "timeout", "result-too-large", "internal-error"];
const SOURCE_ERROR_CODES: [&str; 5] = ["invalid-request", "script-not-found", "load-failed", "result-too-large", "internal-error"];
const CONSOLE_TYPES: [&str; 18] = [
    "log", "debug", "info", "error", "warning", "dir", "dirxml", "table", "trace", "clear", "startGroup",
    "startGroupCollapsed", "endGroup", "assert", "profile", "profileEnd", "count", "timeEnd",
];
const REMOTE_TYPES: [&str; 8] = ["object", "function", "undefined", "string", "number", "boolean", "symbol", "bigint"];
const REMOTE_SUBTYPES: [&str; 19] = [
    "array", "null", "node", "regexp", "date", "map", "set", "weakmap", "weakset", "iterator", "generator", "error",
    "proxy", "promise", "typedarray", "arraybuffer", "dataview", "webassemblymemory", "wasmvalue",
];

fn null() -> &'static Value {
    &Value::Null
}

fn in_set(value: Option<&Value>, set: &[&str]) -> bool {
    value.and_then(Value::as_str).is_some_and(|v| set.contains(&v))
}

fn subtype_ok(value: Option<&Value>) -> bool {
    value.is_none() || in_set(value, &REMOTE_SUBTYPES)
}

// ---- capabilities ----

/// `parseClientRuntimeCapability`.
pub fn parse_client_runtime_capability(value: &Value) -> Result<SourceCapability, String> {
    let record = exact_object(value, &["type", "origin"], "Client Runtime capability")?;
    match (record.get("type").and_then(Value::as_str), record.get("origin").and_then(Value::as_str)) {
        (Some("client-runtime"), Some(origin)) if utf16_len(origin) <= 2_048 => {
            Ok(SourceCapability::ClientRuntime { origin: origin.into() })
        }
        _ => Err("inspector protocol: invalid Client Runtime capability".into()),
    }
}

/// `parseClientConsoleCapability`.
pub fn parse_client_console_capability(value: &Value) -> Result<SourceCapability, String> {
    let record = exact_object(value, &["type"], "Client Console capability")?;
    if record.get("type").and_then(Value::as_str) != Some("client-console") {
        return Err("inspector protocol: invalid Client Console capability".into());
    }
    Ok(SourceCapability::ClientConsole)
}

/// `parseClientSourcesCapability`.
pub fn parse_client_sources_capability(value: &Value) -> Result<SourceCapability, String> {
    let record = exact_object(value, &["type"], "Client Sources capability")?;
    if record.get("type").and_then(Value::as_str) != Some("client-sources") {
        return Err("inspector protocol: invalid Client Sources capability".into());
    }
    Ok(SourceCapability::ClientSources)
}

// ---- runtime/frames.ts ----

struct Envelope {
    source_id: String,
    generation: String,
    session_id: String,
}

/// Shared prologue of the session-scoped envelopes: exact keys, version and tag, then ids.
fn envelope(value: &Map<String, Value>, keys: &[&str], label: &str, tag: &str, invalid: &str) -> Result<Envelope, String> {
    exact_keys(value, keys, label)?;
    if !is_version(value.get("v")) || !has_tag(value, tag) {
        return Err(format!("inspector protocol: {invalid}"));
    }
    Ok(Envelope {
        source_id: field_id(value, "sourceId")?,
        generation: field_id(value, "generation")?,
        session_id: field_id(value, "sessionId")?,
    })
}

const REQUEST_KEYS: [&str; 7] = ["v", "t", "sourceId", "generation", "sessionId", "requestId", "command"];
const RESPONSE_KEYS: [&str; 7] = ["v", "t", "sourceId", "generation", "sessionId", "requestId", "outcome"];
const REQUEST_ID_KEYS: [&str; 6] = ["v", "t", "sourceId", "generation", "sessionId", "requestId"];
const SESSION_KEYS: [&str; 5] = ["v", "t", "sourceId", "generation", "sessionId"];

/// `parseClientRuntimeRequestFrame`.
pub fn parse_client_runtime_request_frame(value: &Map<String, Value>) -> Result<(), String> {
    envelope(value, &REQUEST_KEYS, "Client Runtime request", "client-runtime/request", "invalid Client Runtime request envelope")?;
    field_id(value, "requestId")?;
    parse_client_runtime_command(value.get("command").unwrap_or(null()))
}

/// `parseClientRuntimeCancelFrame`.
pub fn parse_client_runtime_cancel_frame(value: &Map<String, Value>) -> Result<(), String> {
    envelope(value, &REQUEST_ID_KEYS, "Client Runtime cancellation", "client-runtime/cancel", "invalid Client Runtime cancellation envelope")?;
    field_id(value, "requestId").map(|_| ())
}

/// `parseClientRuntimeResponseAcknowledgedFrame`.
pub fn parse_client_runtime_response_acknowledged_frame(value: &Map<String, Value>) -> Result<(), String> {
    envelope(
        value,
        &REQUEST_ID_KEYS,
        "Client Runtime response acknowledgement",
        "client-runtime/response-acknowledged",
        "invalid Client Runtime response acknowledgement envelope",
    )?;
    field_id(value, "requestId").map(|_| ())
}

/// `parseClientRuntimeSessionClosedFrame`.
pub fn parse_client_runtime_session_closed_frame(value: &Map<String, Value>) -> Result<(), String> {
    envelope(value, &SESSION_KEYS, "Client Runtime session close", "client-runtime/session-closed", "invalid Client Runtime session close envelope")
        .map(|_| ())
}

/// `parseClientRuntimeResponseFrame`.
pub fn parse_client_runtime_response_frame(value: &Map<String, Value>) -> Result<ClientResponseFrame, String> {
    let e = envelope(value, &RESPONSE_KEYS, "Client Runtime response", "client-runtime/response", "invalid Client Runtime response envelope")?;
    let request_id = field_id(value, "requestId")?;
    let outcome = parse_outcome(value.get("outcome"), OutcomeKind::Runtime)?;
    Ok(ClientResponseFrame { source_id: e.source_id, generation: e.generation, session_id: e.session_id, request_id, outcome })
}

#[derive(Clone, Copy)]
enum OutcomeKind {
    Runtime,
    Source,
}

fn parse_outcome(value: Option<&Value>, kind: OutcomeKind) -> Result<ClientOutcome, String> {
    let (name, codes): (&str, &[&str]) = match kind {
        OutcomeKind::Runtime => ("Client Runtime", &RUNTIME_ERROR_CODES),
        OutcomeKind::Source => ("Client source", &SOURCE_ERROR_CODES),
    };
    let map = value.and_then(Value::as_object);
    let ok = map.and_then(|m| m.get("ok")).and_then(Value::as_bool);
    let (Some(map), Some(ok)) = (map, ok) else {
        return Err(format!("inspector protocol: invalid {name} outcome"));
    };
    if ok {
        exact_keys(map, &["ok", "result"], &format!("successful {name} outcome"))?;
        let result = map.get("result").unwrap_or(null());
        match kind {
            OutcomeKind::Runtime => parse_client_runtime_result(result)?,
            OutcomeKind::Source => parse_client_source_result(result)?,
        }
        return Ok(ClientOutcome::Ok(result.clone()));
    }
    exact_keys(map, &["ok", "error"], &format!("failed {name} outcome"))?;
    let error = exact_object(map.get("error").unwrap_or(null()), &["code", "message"], &format!("{name} error"))?;
    match (error.get("code").and_then(Value::as_str), error.get("message").and_then(Value::as_str)) {
        (Some(code), Some(message)) if codes.contains(&code) => Ok(ClientOutcome::Err { code: code.into(), message: message.into() }),
        _ => Err(format!("inspector protocol: invalid {name} error")),
    }
}

// ---- runtime/console-frames.ts ----

/// `parseClientConsoleControlFrame` (`client-console/enable` and `/disable`).
pub fn parse_client_console_control_frame(value: &Map<String, Value>) -> Result<(), String> {
    exact_keys(value, &SESSION_KEYS, "Client Console control frame")?;
    if !is_version(value.get("v")) || !(has_tag(value, "client-console/enable") || has_tag(value, "client-console/disable")) {
        return Err("inspector protocol: invalid Client Console control frame".into());
    }
    field_id(value, "sourceId")?;
    field_id(value, "generation")?;
    field_id(value, "sessionId").map(|_| ())
}

/// `parseClientConsoleEventFrame`.
pub fn parse_client_console_event_frame(value: &Map<String, Value>) -> Result<ClientConsoleEventFrame, String> {
    let e = envelope(
        value,
        &["v", "t", "sourceId", "generation", "sessionId", "event"],
        "Client Console event frame",
        "client-console/event",
        "invalid Client Console event envelope",
    )?;
    let event = value.get("event").unwrap_or(null());
    parse_console_event(event)?;
    Ok(ClientConsoleEventFrame { source_id: e.source_id, generation: e.generation, session_id: e.session_id, event: event.clone() })
}

fn parse_console_event(value: &Value) -> Result<(), String> {
    let map = value.as_object();
    let kind = map.and_then(|m| m.get("type")).and_then(Value::as_str);
    let (Some(map), Some(kind @ ("console-api" | "exception"))) = (map, kind) else {
        return Err("inspector protocol: invalid Client Console event".into());
    };
    if kind == "console-api" {
        exact_keys(map, &["type", "event"], "Client Console API event")?;
        let event = exact_object(
            map.get("event").unwrap_or(null()),
            &["type", "arguments", "timestamp", "contextId", "stackTrace"],
            "Console API event",
        )?;
        let arguments = match event.get("arguments") {
            Some(Value::Array(arguments)) if in_set(event.get("type"), &CONSOLE_TYPES) && finite_number(event.get("timestamp")).is_some() => arguments,
            _ => return Err("inspector protocol: invalid Console API event".into()),
        };
        for argument in arguments {
            parse_client_runtime_remote_object(argument)?;
        }
        integer(event.get("contextId"), "contextId")?;
        if let Some(stack) = event.get("stackTrace") {
            parse_client_runtime_stack_trace(stack)?;
        }
        return Ok(());
    }
    exact_keys(map, &["type", "event"], "Client exception event")?;
    let event = exact_object(map.get("event").unwrap_or(null()), &["timestamp", "contextId", "details"], "Client exception event payload")?;
    if finite_number(event.get("timestamp")).is_none() {
        return Err("inspector protocol: invalid Client exception timestamp".into());
    }
    integer(event.get("contextId"), "contextId")?;
    parse_client_runtime_exception_details(event.get("details").unwrap_or(null()))
}

/// Optional `integer(value, label)`.
fn integer(value: Option<&Value>, label: &str) -> Result<(), String> {
    match value {
        None => Ok(()),
        Some(v) if safe_integer(Some(v)).is_some() => Ok(()),
        Some(_) => Err(format!("inspector protocol: {label} must be an integer")),
    }
}

// ---- runtime/command-codec.ts ----

/// `parseClientRuntimeCommand`.
pub fn parse_client_runtime_command(value: &Value) -> Result<(), String> {
    let map = value.as_object();
    let Some((map, op)) = map.and_then(|m| m.get("op").and_then(Value::as_str).map(|op| (m, op))) else {
        return Err("inspector protocol: Client Runtime command must have an op".into());
    };
    match op {
        "evaluate" => {
            exact_keys(
                map,
                &[
                    "op", "expression", "objectGroup", "includeCommandLineAPI", "silent", "returnByValue", "generatePreview",
                    "userGesture", "awaitPromise", "disableBreaks", "replMode", "allowUnsafeEvalBlockedByCSP", "timeoutMs",
                ],
                "evaluate command",
            )?;
            if !map.get("expression").is_some_and(Value::is_string) {
                return Err("inspector protocol: evaluate expression must be a string".into());
            }
            optional_string(map, "objectGroup")?;
            for key in [
                "includeCommandLineAPI", "silent", "returnByValue", "generatePreview", "userGesture", "awaitPromise",
                "disableBreaks", "replMode", "allowUnsafeEvalBlockedByCSP",
            ] {
                optional_boolean(map, key)?;
            }
            optional_non_negative_number(map, "timeoutMs").map(|_| ())
        }
        "get-properties" => {
            exact_keys(
                map,
                &["op", "handle", "ownProperties", "accessorPropertiesOnly", "generatePreview", "nonIndexedPropertiesOnly"],
                "get-properties command",
            )?;
            field_id(map, "handle")?;
            for key in ["ownProperties", "accessorPropertiesOnly", "generatePreview", "nonIndexedPropertiesOnly"] {
                optional_boolean(map, key)?;
            }
            Ok(())
        }
        "call-function" => parse_call_function(map),
        "await-promise" => {
            exact_keys(map, &["op", "promise", "returnByValue", "generatePreview"], "await-promise command")?;
            field_id(map, "promise")?;
            optional_boolean(map, "returnByValue")?;
            optional_boolean(map, "generatePreview").map(|_| ())
        }
        "release-object" => {
            exact_keys(map, &["op", "handle"], "release-object command")?;
            field_id(map, "handle").map(|_| ())
        }
        "release-object-group" => {
            exact_keys(map, &["op", "objectGroup"], "release-object-group command")?;
            if !map.get("objectGroup").is_some_and(Value::is_string) {
                return Err("inspector protocol: objectGroup must be a string".into());
            }
            Ok(())
        }
        "global-lexical-scope-names" => exact_keys(map, &["op"], "global-lexical-scope-names command"),
        other => Err(format!("inspector protocol: unknown Client Runtime command {}", Value::String(other.into()))),
    }
}

fn parse_call_function(map: &Map<String, Value>) -> Result<(), String> {
    exact_keys(
        map,
        &[
            "op", "functionDeclaration", "receiver", "arguments", "objectGroup", "silent", "returnByValue", "generatePreview",
            "userGesture", "awaitPromise",
        ],
        "call-function command",
    )?;
    if !map.get("functionDeclaration").is_some_and(Value::is_string) {
        return Err("inspector protocol: functionDeclaration must be a string".into());
    }
    if let Some(arguments) = map.get("arguments") {
        let Value::Array(arguments) = arguments else {
            return Err("inspector protocol: call arguments must be an array".into());
        };
        for argument in arguments {
            parse_call_argument(argument)?;
        }
    }
    if let Some(receiver) = map.get("receiver") {
        wire_id(receiver, "receiver")?;
    }
    optional_string(map, "objectGroup")?;
    for key in ["silent", "returnByValue", "generatePreview", "userGesture", "awaitPromise"] {
        optional_boolean(map, key)?;
    }
    Ok(())
}

fn parse_call_argument(value: &Value) -> Result<(), String> {
    let map = value.as_object();
    let Some((map, kind)) = map.and_then(|m| m.get("kind").and_then(Value::as_str).map(|k| (m, k))) else {
        return Err("inspector protocol: invalid Client Runtime call argument".into());
    };
    match kind {
        "value" => {
            exact_keys(map, &["kind", "value"], "value call argument")?;
            if !map.get("value").is_some_and(is_json_value) {
                return Err("inspector protocol: call argument value must be JSON".into());
            }
            Ok(())
        }
        "unserializable" => {
            exact_keys(map, &["kind", "value"], "unserializable call argument")?;
            if !map.get("value").is_some_and(Value::is_string) {
                return Err("inspector protocol: unserializable argument must be a string".into());
            }
            Ok(())
        }
        "object" => {
            exact_keys(map, &["kind", "handle"], "object call argument")?;
            field_id(map, "handle").map(|_| ())
        }
        "undefined" => exact_keys(map, &["kind"], "undefined call argument"),
        other => Err(format!("inspector protocol: unknown call argument {}", Value::String(other.into()))),
    }
}

// ---- runtime/value-codec.ts ----

/// `parseClientRuntimeResult`.
pub fn parse_client_runtime_result(value: &Value) -> Result<(), String> {
    let map = value.as_object();
    let Some((map, op)) = map.and_then(|m| m.get("op").and_then(Value::as_str).map(|op| (m, op))) else {
        return Err("inspector protocol: Client Runtime result must have an op".into());
    };
    match op {
        "evaluate" | "call-function" | "await-promise" => {
            exact_keys(map, &["op", "completion"], &format!("{op} result"))?;
            parse_completion(map.get("completion").unwrap_or(null()))
        }
        "get-properties" => {
            exact_keys(map, &["op", "properties", "internalProperties", "exceptionDetails"], "get-properties result")?;
            let Some(Value::Array(properties)) = map.get("properties") else {
                return Err("inspector protocol: properties must be an array".into());
            };
            let internal = match map.get("internalProperties") {
                None => None,
                Some(Value::Array(internal)) => Some(internal),
                Some(_) => return Err("inspector protocol: internalProperties must be an array".into()),
            };
            for property in properties {
                parse_property_descriptor(property)?;
            }
            for property in internal.into_iter().flatten() {
                parse_internal_property_descriptor(property)?;
            }
            match map.get("exceptionDetails") {
                Some(details) => parse_client_runtime_exception_details(details),
                None => Ok(()),
            }
        }
        "release-object" | "release-object-group" => exact_keys(map, &["op"], &format!("{op} result")),
        "global-lexical-scope-names" => {
            exact_keys(map, &["op", "names"], "global-lexical-scope-names result")?;
            match map.get("names") {
                Some(Value::Array(names)) if names.iter().all(Value::is_string) => Ok(()),
                _ => Err("inspector protocol: lexical scope names must be strings".into()),
            }
        }
        other => Err(format!("inspector protocol: unknown Client Runtime result {}", Value::String(other.into()))),
    }
}

fn parse_completion(value: &Value) -> Result<(), String> {
    let record = exact_object(value, &["result", "exceptionDetails"], "Client Runtime completion")?;
    parse_client_runtime_remote_object(record.get("result").unwrap_or(null()))?;
    match record.get("exceptionDetails") {
        Some(details) => parse_client_runtime_exception_details(details),
        None => Ok(()),
    }
}

/// `parseClientRuntimeRemoteObject`.
pub fn parse_client_runtime_remote_object(value: &Value) -> Result<(), String> {
    let record = exact_object(value, &["descriptor", "object", "semanticReference"], "Client Runtime object")?;
    let descriptor = record.get("descriptor").unwrap_or(null());
    parse_remote_object_descriptor(descriptor)?;
    let object = match record.get("object") {
        None => None,
        Some(object) => Some(exact_object(object, &["handle"], "Client Runtime object reference")?),
    };
    if let Some(object) = object {
        field_id(object, "handle")?;
    }
    if let Some(reference) = record.get("semanticReference") {
        parse_inspector_object_reference(reference)?;
    }
    validate_remote_object(descriptor.as_object().expect("descriptor parsed as an object"), object.is_some(), record.contains_key("semanticReference"))
}

fn parse_remote_object_descriptor(value: &Value) -> Result<(), String> {
    let record = exact_object(
        value,
        &["type", "subtype", "className", "value", "unserializableValue", "description", "preview"],
        "Runtime object descriptor",
    )?;
    if !in_set(record.get("type"), &REMOTE_TYPES) {
        return Err("inspector protocol: invalid Client RemoteObject type".into());
    }
    if !subtype_ok(record.get("subtype")) {
        return Err("inspector protocol: invalid Client RemoteObject subtype".into());
    }
    if record.get("value").is_some_and(|v| !is_json_value(v)) {
        return Err("inspector protocol: Client RemoteObject value must be JSON".into());
    }
    optional_string(record, "className")?;
    optional_string(record, "unserializableValue")?;
    optional_string(record, "description")?;
    match record.get("preview") {
        Some(preview) => parse_object_preview(preview),
        None => Ok(()),
    }
}

fn parse_object_preview(value: &Value) -> Result<(), String> {
    let record = exact_object(value, &["type", "subtype", "description", "overflow", "properties"], "object preview")?;
    let properties = match record.get("properties") {
        Some(Value::Array(properties))
            if in_set(record.get("type"), &REMOTE_TYPES)
                && subtype_ok(record.get("subtype"))
                && record.get("overflow").is_some_and(Value::is_boolean) =>
        {
            properties
        }
        _ => return Err("inspector protocol: invalid object preview".into()),
    };
    optional_string(record, "description")?;
    for property in properties {
        parse_property_preview(property)?;
    }
    Ok(())
}

fn parse_property_preview(value: &Value) -> Result<(), String> {
    let record = exact_object(value, &["name", "type", "value", "valuePreview", "subtype"], "property preview")?;
    let type_ok = record.get("type").and_then(Value::as_str) == Some("accessor") || in_set(record.get("type"), &REMOTE_TYPES);
    if !record.get("name").is_some_and(Value::is_string) || !type_ok || !subtype_ok(record.get("subtype")) {
        return Err("inspector protocol: invalid property preview".into());
    }
    optional_string(record, "value")?;
    match record.get("valuePreview") {
        Some(preview) => parse_object_preview(preview),
        None => Ok(()),
    }
}

fn parse_property_descriptor(value: &Value) -> Result<(), String> {
    let record = exact_object(
        value,
        &["name", "value", "writable", "get", "set", "configurable", "enumerable", "wasThrown", "isOwn", "symbol"],
        "property descriptor",
    )?;
    if !record.get("name").is_some_and(Value::is_string)
        || !record.get("configurable").is_some_and(Value::is_boolean)
        || !record.get("enumerable").is_some_and(Value::is_boolean)
    {
        return Err("inspector protocol: invalid property descriptor".into());
    }
    let data = record.contains_key("value") || record.contains_key("writable");
    let accessor = record.contains_key("get") || record.contains_key("set");
    if data && accessor {
        return Err("inspector protocol: property descriptor mixes data and accessor fields".into());
    }
    if let Some(value) = record.get("value") {
        parse_client_runtime_remote_object(value)?;
    }
    optional_boolean(record, "writable")?;
    for key in ["get", "set"] {
        if let Some(value) = record.get(key) {
            parse_client_runtime_remote_object(value)?;
        }
    }
    optional_boolean(record, "wasThrown")?;
    optional_boolean(record, "isOwn")?;
    match record.get("symbol") {
        Some(symbol) => parse_client_runtime_remote_object(symbol),
        None => Ok(()),
    }
}

fn parse_internal_property_descriptor(value: &Value) -> Result<(), String> {
    let record = exact_object(value, &["name", "value"], "internal property descriptor")?;
    if !record.get("name").is_some_and(Value::is_string) {
        return Err("inspector protocol: invalid internal property descriptor".into());
    }
    match record.get("value") {
        Some(value) => parse_client_runtime_remote_object(value),
        None => Ok(()),
    }
}

/// `parseClientRuntimeExceptionDetails`.
pub fn parse_client_runtime_exception_details(value: &Value) -> Result<(), String> {
    let record = exact_object(value, &["text", "lineNumber", "columnNumber", "url", "stackTrace", "exception"], "exception details")?;
    let line_ok = safe_integer(record.get("lineNumber")).is_some_and(|n| n >= 0);
    let column_ok = safe_integer(record.get("columnNumber")).is_some_and(|n| n >= 0);
    if !record.get("text").is_some_and(Value::is_string) || !line_ok || !column_ok {
        return Err("inspector protocol: invalid exception details".into());
    }
    optional_string(record, "url")?;
    if let Some(stack) = record.get("stackTrace") {
        parse_client_runtime_stack_trace(stack)?;
    }
    match record.get("exception") {
        Some(exception) => parse_client_runtime_remote_object(exception),
        None => Ok(()),
    }
}

/// `parseClientRuntimeStackTrace`.
pub fn parse_client_runtime_stack_trace(value: &Value) -> Result<(), String> {
    let record = exact_object(value, &["description", "callFrames", "parent"], "stack trace")?;
    let Some(Value::Array(frames)) = record.get("callFrames") else {
        return Err("inspector protocol: stack callFrames must be an array".into());
    };
    optional_string(record, "description")?;
    for frame in frames {
        parse_call_frame(frame)?;
    }
    match record.get("parent") {
        Some(parent) => parse_client_runtime_stack_trace(parent),
        None => Ok(()),
    }
}

fn parse_call_frame(value: &Value) -> Result<(), String> {
    let record = exact_object(value, &["functionName", "scriptKey", "url", "lineNumber", "columnNumber"], "stack call frame")?;
    if !record.get("functionName").is_some_and(Value::is_string)
        || !record.get("url").is_some_and(Value::is_string)
        || safe_integer(record.get("lineNumber")).is_none()
        || safe_integer(record.get("columnNumber")).is_none()
    {
        return Err("inspector protocol: invalid stack call frame".into());
    }
    match record.get("scriptKey") {
        Some(key) => wire_id(key, "scriptKey").map(|_| ()),
        None => Ok(()),
    }
}

/// `validateRemoteObject`: each type's exact value, unserializable-value and handle shape.
fn validate_remote_object(descriptor: &Map<String, Value>, has_object: bool, has_semantic_reference: bool) -> Result<(), String> {
    if has_semantic_reference && !has_object {
        return Err("inspector protocol: semanticReference requires a retained Client object".into());
    }
    let kind = descriptor.get("type").and_then(Value::as_str).unwrap_or("");
    if descriptor.contains_key("subtype") && kind != "object" {
        return Err("inspector protocol: only object RemoteObjects may have a subtype".into());
    }
    if descriptor.contains_key("preview") && kind != "object" {
        return Err("inspector protocol: only object RemoteObjects may have a preview".into());
    }
    let value = descriptor.get("value");
    let has_value = value.is_some();
    let unserializable = descriptor.get("unserializableValue").and_then(Value::as_str);
    let has_unserializable = descriptor.contains_key("unserializableValue");
    let require = |value_ok: bool, expected: (bool, bool, bool)| {
        if (value_ok, has_unserializable, has_object) != expected {
            return Err(format!("inspector protocol: invalid {kind} RemoteObject representation"));
        }
        Ok(())
    };
    match kind {
        "undefined" => require(has_value, (false, false, false)),
        "string" => require(value.is_some_and(Value::is_string), (true, false, false)),
        "boolean" => require(value.is_some_and(Value::is_boolean), (true, false, false)),
        "number" => {
            let finite = value.and_then(Value::as_f64).is_some_and(|f| f.is_finite() && !(f == 0.0 && f.is_sign_negative()));
            let special = matches!(unserializable, Some("NaN" | "Infinity" | "-Infinity" | "-0"));
            if has_object || finite == special {
                return Err("inspector protocol: invalid number RemoteObject representation".into());
            }
            Ok(())
        }
        "bigint" => {
            if has_value || has_object || !is_bigint_literal(unserializable.unwrap_or("")) {
                return Err("inspector protocol: invalid bigint RemoteObject representation".into());
            }
            Ok(())
        }
        "symbol" | "function" => require(has_value, (false, false, true)),
        "object" => {
            if descriptor.get("subtype").and_then(Value::as_str) == Some("null") {
                if value != Some(&Value::Null) || has_object || has_unserializable {
                    return Err("inspector protocol: invalid null RemoteObject representation".into());
                }
                return Ok(());
            }
            if has_unserializable || has_value == has_object {
                return Err("inspector protocol: object RemoteObject needs exactly one value or backend object".into());
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// `/^-?(?:0|[1-9]\d*)n$/u`.
fn is_bigint_literal(text: &str) -> bool {
    let Some(digits) = text.strip_suffix('n') else { return false };
    let digits = digits.strip_prefix('-').unwrap_or(digits);
    match digits.as_bytes() {
        [b'0'] => true,
        [first, rest @ ..] => (b'1'..=b'9').contains(first) && rest.iter().all(u8::is_ascii_digit),
        [] => false,
    }
}

/// `parseInspectorObjectReference`.
pub fn parse_inspector_object_reference(value: &Value) -> Result<(), String> {
    let record = exact_object(value, &["registryId", "handle"], "object reference")?;
    field_id(record, "registryId")?;
    field_id(record, "handle").map(|_| ())
}

// ---- sources/frames.ts and sources/codec.ts ----

/// `parseClientSourceRequestFrame`.
pub fn parse_client_source_request_frame(value: &Map<String, Value>) -> Result<(), String> {
    envelope(value, &REQUEST_KEYS, "Client source request", "client-sources/request", "invalid Client source request envelope")?;
    field_id(value, "requestId")?;
    parse_client_source_command(value.get("command").unwrap_or(null()))
}

/// `parseClientSourceResponseFrame`.
pub fn parse_client_source_response_frame(value: &Map<String, Value>) -> Result<ClientResponseFrame, String> {
    let e = envelope(value, &RESPONSE_KEYS, "Client source response", "client-sources/response", "invalid Client source response envelope")?;
    let request_id = field_id(value, "requestId")?;
    let outcome = parse_outcome(value.get("outcome"), OutcomeKind::Source)?;
    Ok(ClientResponseFrame { source_id: e.source_id, generation: e.generation, session_id: e.session_id, request_id, outcome })
}

/// `parseClientSourceSessionClosedFrame`.
pub fn parse_client_source_session_closed_frame(value: &Map<String, Value>) -> Result<(), String> {
    envelope(value, &SESSION_KEYS, "Client source session close", "client-sources/session-closed", "invalid Client source session close envelope")
        .map(|_| ())
}

/// `parseClientSourceCommand`.
pub fn parse_client_source_command(value: &Value) -> Result<(), String> {
    let map = value.as_object();
    let Some((map, op)) = map.and_then(|m| m.get("op").and_then(Value::as_str).map(|op| (m, op))) else {
        return Err("inspector protocol: Client source command must have an op".into());
    };
    if op == "list-scripts" {
        return exact_keys(map, &["op"], "Client source list command");
    }
    if op != "get-content-chunk" {
        return Err(format!("inspector protocol: unknown Client source command {}", Value::String(op.into())));
    }
    exact_keys(map, &["op", "scriptKey", "content", "offset", "maxBytes"], "Client source chunk command")?;
    field_id(map, "scriptKey")?;
    content_kind(map.get("content"))?;
    source_natural(map.get("offset"), "offset", true)?;
    source_natural(map.get("maxBytes"), "maxBytes", false).map(|_| ())
}

/// `parseClientSourceResult`.
pub fn parse_client_source_result(value: &Value) -> Result<(), String> {
    let map = value.as_object();
    let Some((map, op)) = map.and_then(|m| m.get("op").and_then(Value::as_str).map(|op| (m, op))) else {
        return Err("inspector protocol: Client source result must have an op".into());
    };
    if op == "list-scripts" {
        exact_keys(map, &["op", "scripts"], "Client source list result")?;
        let Some(Value::Array(scripts)) = map.get("scripts") else {
            return Err("inspector protocol: Client source scripts must be an array".into());
        };
        return scripts.iter().try_for_each(parse_script);
    }
    if op != "get-content-chunk" {
        return Err(format!("inspector protocol: unknown Client source result {}", Value::String(op.into())));
    }
    if map.get("available") == Some(&Value::Bool(false)) {
        exact_keys(map, &["op", "scriptKey", "content", "available"], "unavailable Client source chunk")?;
        field_id(map, "scriptKey")?;
        return content_kind(map.get("content"));
    }
    exact_keys(map, &["op", "scriptKey", "content", "available", "offset", "nextOffset", "data", "eof"], "Client source chunk result")?;
    let data = match map.get("data").and_then(Value::as_str) {
        Some(data) if map.get("available") == Some(&Value::Bool(true)) && map.get("eof").is_some_and(Value::is_boolean) => data,
        _ => return Err("inspector protocol: invalid Client source chunk result".into()),
    };
    let offset = source_natural(map.get("offset"), "offset", true)?;
    let next_offset = source_natural(map.get("nextOffset"), "nextOffset", true)?;
    if next_offset < offset || !is_base64(data) {
        return Err("inspector protocol: invalid Client source chunk data".into());
    }
    field_id(map, "scriptKey")?;
    content_kind(map.get("content"))
}

fn parse_script(value: &Value) -> Result<(), String> {
    let record = exact_object(
        value,
        &[
            "scriptKey", "url", "hash", "buildId", "sourceMapUrl", "startLine", "startColumn", "endLine", "endColumn",
            "isModule", "length",
        ],
        "Client script descriptor",
    )?;
    let url_ok = record.get("url").and_then(Value::as_str).is_some_and(|u| utf16_len(u) <= 8_192);
    if !url_ok || !record.get("hash").is_some_and(Value::is_string) {
        return Err("inspector protocol: invalid Client script identity".into());
    }
    field_id(record, "scriptKey")?;
    optional_string(record, "buildId")?;
    optional_string(record, "sourceMapUrl")?;
    for key in ["startLine", "startColumn", "endLine", "endColumn"] {
        source_natural(record.get(key), key, true)?;
    }
    optional_boolean(record, "isModule")?;
    if record.contains_key("length") {
        source_natural(record.get("length"), "length", true)?;
    }
    Ok(())
}

fn content_kind(value: Option<&Value>) -> Result<(), String> {
    if !in_set(value, &["source", "source-map"]) {
        return Err("inspector protocol: invalid Client source content kind".into());
    }
    Ok(())
}

fn source_natural(value: Option<&Value>, label: &str, zero: bool) -> Result<i64, String> {
    match safe_integer(value) {
        Some(n) if n >= i64::from(!zero) => Ok(n),
        _ => Err(format!("inspector protocol: {label} must be {} integer", if zero { "a non-negative" } else { "a positive" })),
    }
}

/// `/^(?:[A-Za-z\d+/]{4})*(?:[A-Za-z\d+/]{2}==|[A-Za-z\d+/]{3}=)?$/u`.
fn is_base64(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() % 4 != 0 {
        return false;
    }
    let padding = bytes.iter().rev().take_while(|b| **b == b'=').count();
    padding <= 2
        && bytes[..bytes.len() - padding].iter().all(|b| b.is_ascii_alphanumeric() || *b == b'+' || *b == b'/')
}
