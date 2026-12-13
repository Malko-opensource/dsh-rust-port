//! `worker/cdp/domains/runtime/{session,cdp-params,object-table}.ts` with the Client backend of
//! `worker/realms/client/{runtime,console,values}.ts`: Runtime routing across the native Host
//! (its default context and console ring; no V8, so evaluation answers the native-Host error)
//! and every visible Client realm, whose operations become `client-runtime/request` commands.
//! Remote object ids are connection-scoped (`runtime:<connectionId>:<n>`) and route back to
//! their realm and Client handle.

use super::cdp::{self, CdpRequest};
use super::frames::safe_integer;
use super::json::{exact_keys, is_json_value, optional_boolean, optional_string};
use super::realm_sessions::{CdpState, Join, SessionCtx};
use super::rpc::ConsoleListener;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// Object retained behind one connection-local CDP object id (`RuntimeObjectRoute`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ObjectRoute {
    pub context_id: i64,
    pub handle: String,
    pub group: Option<String>,
}

/// `RuntimeObjectTable`.
#[derive(Default)]
pub(super) struct ObjectTable {
    routes: HashMap<String, ObjectRoute>,
    next_object: u64,
    next_exception: u64,
}

/// `cdpStringId`.
pub(super) fn check_string_id(value: &str, label: &str) -> Result<(), String> {
    let units = value.encode_utf16().count();
    if units == 0 || units > 16_384 {
        return Err(format!("inspector CDP: {label} must contain 1 to 16384 characters"));
    }
    Ok(())
}

impl ObjectTable {
    pub fn resolve(&self, object_id: &str) -> Result<Option<ObjectRoute>, String> {
        check_string_id(object_id, "objectId")?;
        Ok(self.routes.get(object_id).cloned())
    }

    fn expose(&mut self, connection: &str, context_id: i64, handle: &str, group: Option<&str>) -> String {
        self.next_object += 1;
        let object_id = format!("runtime:{connection}:{}", self.next_object);
        let route = ObjectRoute { context_id, handle: handle.into(), group: group.map(str::to_string) };
        self.routes.insert(object_id.clone(), route);
        object_id
    }

    fn next_exception_id(&mut self) -> u64 {
        self.next_exception += 1;
        self.next_exception
    }

    /// Distinct realms retaining an object in `group`.
    fn realms_in_group(&self, group: &str) -> Vec<i64> {
        let mut realms: Vec<i64> = Vec::new();
        for route in self.routes.values().filter(|r| r.group.as_deref() == Some(group)) {
            if !realms.contains(&route.context_id) {
                realms.push(route.context_id);
            }
        }
        realms
    }

    pub fn release(&mut self, object_id: &str) {
        self.routes.remove(object_id);
    }

    pub fn release_group(&mut self, group: &str) {
        self.routes.retain(|_, r| r.group.as_deref() != Some(group));
    }

    fn release_realm(&mut self, context_id: i64) {
        self.routes.retain(|_, r| r.context_id != context_id);
    }

    pub fn clear(&mut self) {
        self.routes.clear();
    }
}

// ---- projection (values.ts + object-table.ts) ----

/// `remote`: a Client `{ descriptor, object?, semanticReference? }` as a CDP RemoteObject.
pub(super) fn remote(state: &mut CdpState, context_id: i64, value: &Value, group: Option<&str>) -> Value {
    let mut out = value.get("descriptor").and_then(Value::as_object).cloned().unwrap_or_default();
    let handle = value.get("object").and_then(|o| o.get("handle")).and_then(Value::as_str);
    let object_id = handle.map(|handle| state.objects.expose(&state.connection_id, context_id, handle, group));
    if let (Some(object_id), Some(reference)) = (&object_id, value.get("semanticReference")) {
        let source = state.realm(context_id).map(|r| r.target.source.descriptor.clone());
        let presentation = source.and_then(|s| state.dom.bind_object(object_id, &s.source_id, &s.generation, reference, group));
        if let Some(Value::Object(presentation)) = presentation {
            out.extend(presentation);
        }
    }
    if let Some(object_id) = object_id {
        out.insert("objectId".into(), Value::String(object_id));
    }
    Value::Object(out)
}

/// `completion`: `{ result, exceptionDetails? }`.
pub(super) fn completion(state: &mut CdpState, context_id: i64, value: &Value, group: Option<&str>) -> Value {
    let mut out = Map::new();
    out.insert("result".into(), remote(state, context_id, value.get("result").unwrap_or(&Value::Null), group));
    if let Some(details) = value.get("exceptionDetails") {
        out.insert("exceptionDetails".into(), exception(state, context_id, details, group));
    }
    Value::Object(out)
}

fn exception(state: &mut CdpState, context_id: i64, details: &Value, group: Option<&str>) -> Value {
    let mut out = details.as_object().cloned().unwrap_or_default();
    out.insert("exceptionId".into(), json!(state.objects.next_exception_id()));
    out.insert("executionContextId".into(), json!(context_id));
    if let Some(stack) = details.get("stackTrace") {
        out.insert("stackTrace".into(), stack_trace(state, context_id, stack));
    }
    if let Some(exception) = details.get("exception") {
        out.insert("exception".into(), remote(state, context_id, exception, group));
    }
    Value::Object(out)
}

/// `clientStackTrace` + `cdpStackTrace`: Client script keys become the realm's public ids.
fn stack_trace(state: &mut CdpState, context_id: i64, stack: &Value) -> Value {
    let mut out = Map::new();
    if let Some(description) = stack.get("description") {
        out.insert("description".into(), description.clone());
    }
    let frames = stack.get("callFrames").and_then(Value::as_array).cloned().unwrap_or_default();
    let frames: Vec<Value> = frames
        .iter()
        .map(|frame| {
            let script = frame.get("scriptKey").and_then(Value::as_str);
            let script_id = match (script, state.realm_mut(context_id)) {
                (Some(local), Some(realm)) => realm.to_runtime(local),
                _ => "0".into(),
            };
            json!({
                "functionName": frame.get("functionName").cloned().unwrap_or(Value::Null), "scriptId": script_id,
                "url": frame.get("url").cloned().unwrap_or(Value::Null),
                "lineNumber": frame.get("lineNumber").cloned().unwrap_or(Value::Null),
                "columnNumber": frame.get("columnNumber").cloned().unwrap_or(Value::Null),
            })
        })
        .collect();
    out.insert("callFrames".into(), Value::Array(frames));
    if let Some(parent) = stack.get("parent") {
        out.insert("parent".into(), stack_trace(state, context_id, parent));
    }
    Value::Object(out)
}

fn properties(state: &mut CdpState, context_id: i64, value: &Value, group: Option<&str>) -> Value {
    let mut out = Map::new();
    let list = value.get("properties").and_then(Value::as_array).cloned().unwrap_or_default();
    let projected: Vec<Value> = list
        .iter()
        .map(|property| {
            let mut map = property.as_object().cloned().unwrap_or_default();
            for key in ["value", "get", "set", "symbol"] {
                if let Some(item) = property.get(key) {
                    map.insert(key.into(), remote(state, context_id, item, group));
                }
            }
            Value::Object(map)
        })
        .collect();
    out.insert("result".into(), Value::Array(projected));
    if let Some(internal) = value.get("internalProperties").and_then(Value::as_array) {
        let projected: Vec<Value> = internal
            .iter()
            .map(|property| {
                let mut map = Map::new();
                map.insert("name".into(), property.get("name").cloned().unwrap_or(Value::Null));
                if let Some(item) = property.get("value") {
                    map.insert("value".into(), remote(state, context_id, item, group));
                }
                Value::Object(map)
            })
            .collect();
        out.insert("internalProperties".into(), Value::Array(projected));
    }
    if let Some(details) = value.get("exceptionDetails") {
        out.insert("exceptionDetails".into(), exception(state, context_id, details, group));
    }
    Value::Object(out)
}

/// `consoleEvent`: one validated Client Console event for this connection.
fn console_event(ctx: &mut SessionCtx<'_>, context_id: i64, event: Value) {
    if !ctx.state.runtime_enabled || ctx.state.realm(context_id).is_none() {
        return;
    }
    let payload = event.get("event").cloned().unwrap_or(Value::Null);
    let event_context = payload.get("contextId").cloned().unwrap_or(json!(context_id));
    if event.get("type").and_then(Value::as_str) == Some("console-api") {
        let arguments = payload.get("arguments").and_then(Value::as_array).cloned().unwrap_or_default();
        let args: Vec<Value> = arguments.iter().map(|a| remote(ctx.state, context_id, a, Some("console"))).collect();
        let mut params = Map::new();
        params.insert("type".into(), payload.get("type").cloned().unwrap_or(Value::Null));
        params.insert("args".into(), Value::Array(args));
        params.insert("timestamp".into(), payload.get("timestamp").cloned().unwrap_or(Value::Null));
        params.insert("executionContextId".into(), event_context);
        if let Some(stack) = payload.get("stackTrace") {
            params.insert("stackTrace".into(), stack_trace(ctx.state, context_id, stack));
        }
        ctx.event("Runtime.consoleAPICalled", Value::Object(params));
        return;
    }
    let mut details = exception(ctx.state, context_id, payload.get("details").unwrap_or(&Value::Null), Some("console"));
    if let Value::Object(map) = &mut details {
        map.insert("executionContextId".into(), event_context);
    }
    let timestamp = payload.get("timestamp").cloned().unwrap_or(Value::Null);
    ctx.event("Runtime.exceptionThrown", json!({ "timestamp": timestamp, "exceptionDetails": details }));
}

// ---- cdp-params.ts ----

fn exact(params: &Map<String, Value>, keys: &[&str], label: &str) -> Result<(), String> {
    exact_keys(params, keys, label)
}

fn copy_booleans(params: &Map<String, Value>, keys: &[&str], out: &mut Map<String, Value>) -> Result<(), String> {
    for key in keys {
        if let Some(flag) = optional_boolean(params, key)? {
            out.insert((*key).into(), Value::Bool(flag));
        }
    }
    Ok(())
}

fn copy_group(params: &Map<String, Value>, out: &mut Map<String, Value>) -> Result<Option<String>, String> {
    let group = optional_string(params, "objectGroup")?;
    if let Some(group) = &group {
        out.insert("objectGroup".into(), Value::String(group.clone()));
    }
    Ok(group)
}

fn optional_json_object(params: &Map<String, Value>, key: &str) -> Result<(), String> {
    match params.get(key) {
        None => Ok(()),
        Some(value @ Value::Object(_)) if is_json_value(value) => Ok(()),
        Some(_) => Err(format!("Runtime {key} must be a JSON object")),
    }
}

/// `parseContextSelector`.
fn parse_context_selector(params: &Map<String, Value>, numeric_key: &str) -> Result<(), String> {
    let numeric = params.get(numeric_key);
    let unique = params.get("uniqueContextId");
    if numeric.is_some() && safe_integer(numeric).is_none() {
        return Err(format!("Runtime {numeric_key} must be an integer"));
    }
    if unique.is_some_and(|u| !u.is_string()) {
        return Err("Runtime uniqueContextId must be a string".into());
    }
    if numeric.is_some() && unique.is_some() {
        return Err("Runtime context selectors are mutually exclusive".into());
    }
    Ok(())
}

/// `parseEvaluate`: the `evaluate` command fields and the object group.
fn parse_evaluate(params: &Map<String, Value>) -> Result<(Map<String, Value>, Option<String>), String> {
    exact(
        params,
        &[
            "expression", "objectGroup", "includeCommandLineAPI", "silent", "contextId", "returnByValue", "generatePreview",
            "userGesture", "awaitPromise", "throwOnSideEffect", "timeout", "disableBreaks", "replMode",
            "allowUnsafeEvalBlockedByCSP", "uniqueContextId", "serializationOptions",
        ],
        "Runtime.evaluate params",
    )?;
    let Some(expression) = params.get("expression").and_then(Value::as_str) else {
        return Err("Runtime.evaluate expression must be a string".into());
    };
    parse_context_selector(params, "contextId")?;
    let timeout = params.get("timeout");
    if timeout.is_some_and(|t| !t.as_f64().is_some_and(|f| f.is_finite() && f >= 0.0)) {
        return Err("Runtime.evaluate timeout must be a non-negative finite number".into());
    }
    let mut command = Map::new();
    command.insert("op".into(), json!("evaluate"));
    command.insert("expression".into(), json!(expression));
    let group = copy_group(params, &mut command)?;
    copy_booleans(
        params,
        &[
            "includeCommandLineAPI", "silent", "returnByValue", "generatePreview", "userGesture", "awaitPromise",
            "disableBreaks", "replMode", "allowUnsafeEvalBlockedByCSP",
        ],
        &mut command,
    )?;
    optional_boolean(params, "throwOnSideEffect")?;
    optional_json_object(params, "serializationOptions")?;
    if let Some(timeout) = timeout {
        command.insert("timeoutMs".into(), timeout.clone());
    }
    Ok((command, group))
}

/// `assertClientEvaluationOptions`.
fn assert_client_evaluation(params: &Map<String, Value>) -> Result<(), String> {
    let flag = |key: &str| params.get(key) == Some(&Value::Bool(true));
    if flag("throwOnSideEffect") {
        return Err("Client Runtime does not support throwOnSideEffect".into());
    }
    if params.contains_key("serializationOptions") {
        return Err("Client Runtime does not support serializationOptions".into());
    }
    if flag("disableBreaks") {
        return Err("Client Runtime does not support disableBreaks".into());
    }
    if flag("allowUnsafeEvalBlockedByCSP") {
        return Err("Client Runtime cannot bypass the page Content Security Policy".into());
    }
    if params.contains_key("timeout") && !flag("awaitPromise") {
        return Err("Client Runtime supports timeout only when awaitPromise is enabled".into());
    }
    Ok(())
}

/// `CdpCallArgument`.
enum CallArgument {
    Plain(Value),
    Object(String),
}

/// `parseCallArgument`.
fn parse_call_argument(value: &Value) -> Result<CallArgument, String> {
    let Value::Object(map) = value else { return Err("Runtime.callFunctionOn argument must be an object".into()) };
    exact(map, &["value", "unserializableValue", "objectId"], "Runtime.callFunctionOn argument")?;
    if map.len() > 1 {
        return Err("Runtime.callFunctionOn argument has multiple value representations".into());
    }
    if let Some(item) = map.get("value") {
        if !is_json_value(item) {
            return Err("Runtime.callFunctionOn argument value must be JSON".into());
        }
        return Ok(CallArgument::Plain(json!({ "kind": "value", "value": item })));
    }
    if let Some(item) = map.get("unserializableValue") {
        let Some(text) = item.as_str() else { return Err("Runtime.callFunctionOn unserializableValue must be a string".into()) };
        return Ok(CallArgument::Plain(json!({ "kind": "unserializable", "value": text })));
    }
    if let Some(item) = map.get("objectId") {
        let Some(text) = item.as_str() else { return Err("Runtime.callFunctionOn argument objectId must be a string".into()) };
        return Ok(CallArgument::Object(text.into()));
    }
    Ok(CallArgument::Plain(json!({ "kind": "undefined" })))
}

/// `parseCallFunction`: command fields without receiver/arguments, the arguments, the group.
fn parse_call_function(params: &Map<String, Value>) -> Result<(Map<String, Value>, Vec<CallArgument>, Option<String>), String> {
    exact(
        params,
        &[
            "functionDeclaration", "objectId", "arguments", "silent", "returnByValue", "generatePreview", "userGesture",
            "awaitPromise", "executionContextId", "objectGroup", "throwOnSideEffect", "uniqueContextId", "serializationOptions",
        ],
        "Runtime.callFunctionOn params",
    )?;
    let Some(declaration) = params.get("functionDeclaration").and_then(Value::as_str) else {
        return Err("Runtime.callFunctionOn functionDeclaration must be a string".into());
    };
    parse_context_selector(params, "executionContextId")?;
    let object_id = match params.get("objectId") {
        None => None,
        Some(Value::String(id)) => Some(id),
        Some(_) => return Err("Runtime.callFunctionOn objectId must be a string".into()),
    };
    let selected = params.contains_key("executionContextId") || params.contains_key("uniqueContextId");
    if object_id.is_none() && !selected {
        return Err("Runtime.callFunctionOn requires objectId or an execution context".into());
    }
    if object_id.is_some() && selected {
        return Err("Runtime.callFunctionOn objectId and execution context are mutually exclusive".into());
    }
    let arguments = match params.get("arguments") {
        None => Vec::new(),
        Some(Value::Array(items)) => items.iter().map(parse_call_argument).collect::<Result<_, _>>()?,
        Some(_) => return Err("Runtime.callFunctionOn arguments must be an array".into()),
    };
    let mut command = Map::new();
    command.insert("op".into(), json!("call-function"));
    command.insert("functionDeclaration".into(), json!(declaration));
    let group = copy_group(params, &mut command)?;
    copy_booleans(params, &["silent", "returnByValue", "generatePreview", "userGesture", "awaitPromise"], &mut command)?;
    optional_boolean(params, "throwOnSideEffect")?;
    optional_json_object(params, "serializationOptions")?;
    Ok((command, arguments, group))
}

/// `assertClientCallOptions`.
fn assert_client_call(params: &Map<String, Value>) -> Result<(), String> {
    if params.get("throwOnSideEffect") == Some(&Value::Bool(true)) {
        return Err("Client Runtime does not support throwOnSideEffect".into());
    }
    if params.contains_key("serializationOptions") {
        return Err("Client Runtime does not support serializationOptions".into());
    }
    if params.get("userGesture") == Some(&Value::Bool(true)) {
        return Err("Client Runtime does not support userGesture".into());
    }
    Ok(())
}

// ---- session.ts ----

/// A realm selected by a CDP execution-context selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Realm {
    Host,
    Client(i64),
}

/// `realmFromOptionalSelector`.
fn realm_from_selector(state: &CdpState, params: &Map<String, Value>, numeric_key: &str) -> Result<Option<Realm>, String> {
    if let Some(numeric) = params.get(numeric_key).and_then(|v| safe_integer(Some(v))) {
        if state.realm(numeric).is_some() {
            return Ok(Some(Realm::Client(numeric)));
        }
        if numeric < 0 {
            return Err("Client execution context is no longer available".into());
        }
        return Ok(Some(Realm::Host));
    }
    if let Some(unique) = params.get("uniqueContextId").and_then(Value::as_str) {
        if let Some(realm) = state.by_unique(unique) {
            return Ok(Some(Realm::Client(realm.context_id())));
        }
        if unique.starts_with("dsh-client:") {
            return Err("Client execution context is no longer available".into());
        }
        return Ok(Some(Realm::Host));
    }
    Ok(None)
}

/// `unsupportedNativeRoute`: a Runtime method only a native transport serves, aimed at a Client.
fn unsupported_native_route(state: &CdpState, params: &Map<String, Value>) -> Result<Option<String>, String> {
    const NO_NATIVE: &str = "Client realm has no native CDP transport";
    for key in ["contextId", "executionContextId"] {
        let Some(context) = params.get(key).and_then(Value::as_f64) else { continue };
        if state.realms.iter().any(|r| r.context_id() as f64 == context) {
            return Ok(Some(NO_NATIVE.into()));
        }
        if context < 0.0 {
            return Ok(Some("Client execution context is no longer available".into()));
        }
    }
    if let Some(unique) = params.get("uniqueContextId").and_then(Value::as_str) {
        if state.by_unique(unique).is_some() {
            return Ok(Some(NO_NATIVE.into()));
        }
        if unique.starts_with("dsh-client:") {
            return Ok(Some("Client execution context is no longer available".into()));
        }
    }
    for (key, value) in params {
        let Some(object_id) = value.as_str() else { continue };
        if key == "objectId" || key.ends_with("ObjectId") {
            if state.objects.resolve(object_id)?.is_some() {
                return Ok(Some(NO_NATIVE.into()));
            }
        }
    }
    Ok(None)
}

/// `RuntimeDomainSession.handle`: `false` leaves the method to the native Host fallback.
pub(super) fn handle(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> bool {
    let routed = match request.method.as_str() {
        "Runtime.enable" => enable(ctx).map(|result| {
            ctx.respond(request.id, Ok(result));
            true
        }),
        "Runtime.disable" => {
            disable(ctx);
            ctx.respond(request.id, Ok(json!({})));
            Ok(true)
        }
        "Runtime.evaluate" => evaluate(ctx, request).map(|_| true),
        "Runtime.getProperties" => get_properties(ctx, request),
        "Runtime.callFunctionOn" => call_function(ctx, request),
        "Runtime.awaitPromise" => await_promise(ctx, request),
        "Runtime.releaseObject" => release_object(ctx, request),
        "Runtime.releaseObjectGroup" => release_object_group(ctx, request).map(|_| true),
        "Runtime.globalLexicalScopeNames" => global_lexical_scope_names(ctx, request).map(|_| true),
        "Runtime.discardConsoleEntries" => {
            discard_console_entries(ctx, request);
            Ok(true)
        }
        _ => match unsupported_native_route(ctx.state, &request.params) {
            Ok(Some(reason)) => Err(reason),
            Ok(None) => Ok(false),
            Err(message) => Err(message),
        },
    };
    match routed {
        Ok(handled) => handled,
        Err(message) => {
            ctx.respond(request.id, Err(message));
            true
        }
    }
}

fn enable(ctx: &mut SessionCtx<'_>) -> Result<Value, String> {
    if !ctx.state.runtime_enabled {
        // The native Host realm: its default context and the console ring replay.
        ctx.event("Runtime.executionContextCreated", cdp::host_context(ctx.target_id));
        for params in ctx.console.replay() {
            ctx.event("Runtime.consoleAPICalled", params);
        }
    }
    ctx.state.runtime_enabled = true;
    let contexts: Vec<i64> = ctx.state.realms.iter().map(|r| r.context_id()).collect();
    for context_id in contexts {
        if let Err(message) = attach_console(ctx, context_id) {
            disable(ctx);
            return Err(message);
        }
        announce(ctx, context_id);
    }
    Ok(json!({}))
}

fn disable(ctx: &mut SessionCtx<'_>) {
    for realm in &mut ctx.state.realms {
        if let Some(id) = realm.console.take() {
            ctx.runtime.unsubscribe_console(ctx.registry, id);
        }
    }
    for realm in &ctx.state.realms {
        let deferred = ctx.runtime.close_target_session(ctx.registry, &realm.target, &realm.runtime_session);
        ctx.deferred.extend(deferred);
    }
    ctx.state.runtime_enabled = false;
    ctx.state.objects.clear();
    for realm in &mut ctx.state.realms {
        realm.announced = false;
    }
}

/// `attachConsole`: `client-console/enable` for this connection's Runtime session.
pub(super) fn attach_console(ctx: &mut SessionCtx<'_>, context_id: i64) -> Result<(), String> {
    let Some(realm) = ctx.state.realm(context_id) else { return Ok(()) };
    if !realm.supports("client-console") || realm.console.is_some() {
        return Ok(());
    }
    let (target, session) = (realm.target.clone(), realm.runtime_session.clone());
    let (hub, id) = (ctx.hub.clone(), ctx.id);
    let listener: ConsoleListener = Arc::new(move |event: Value| {
        let Some(hub) = hub.upgrade() else { return };
        hub.with_session(id, move |ctx| console_event(ctx, context_id, event));
    });
    let subscription = ctx.runtime.subscribe_console(ctx.registry, &target, &session, listener)?;
    if let Some(realm) = ctx.state.realm_mut(context_id) {
        realm.console = Some(subscription);
    }
    Ok(())
}

/// `announce`: `Runtime.executionContextCreated` for one Client context.
pub(super) fn announce(ctx: &mut SessionCtx<'_>, context_id: i64) {
    let enabled = ctx.state.runtime_enabled;
    let Some(realm) = ctx.state.realm_mut(context_id) else { return };
    if !enabled || realm.announced {
        return;
    }
    realm.announced = true;
    let d = &realm.target.source.descriptor;
    let params = json!({
        "context": {
            "id": context_id, "uniqueId": realm.target.unique_context_id, "origin": realm.target.origin,
            "name": format!("Client \u{2014} {}", d.label),
            "auxData": { "isDefault": false, "type": "dsh-client", "sourceId": d.source_id },
        },
    });
    ctx.event("Runtime.executionContextCreated", params);
}

/// `receiveRealm('closed')`: drop Console, objects and announce the destroyed context.
pub(super) fn realm_closed(ctx: &mut SessionCtx<'_>, context_id: i64) {
    let Some(realm) = ctx.state.realm_mut(context_id) else { return };
    let console = realm.console.take();
    let announced = std::mem::replace(&mut realm.announced, false);
    let unique = realm.target.unique_context_id.clone();
    if let Some(id) = console {
        ctx.runtime.unsubscribe_console(ctx.registry, id);
    }
    ctx.state.objects.release_realm(context_id);
    if announced {
        let params = json!({ "executionContextId": context_id, "executionContextUniqueId": unique });
        ctx.event("Runtime.executionContextDestroyed", params);
    }
}

fn expect_op(value: &Value, op: &'static str) -> Result<(), String> {
    let actual = value.get("op").and_then(Value::as_str).unwrap_or("");
    if actual != op {
        return Err(format!("Client Runtime returned {actual} for {op}"));
    }
    Ok(())
}

fn evaluate(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Result<(), String> {
    let (command, group) = parse_evaluate(&request.params)?;
    let realm = realm_from_selector(ctx.state, &request.params, "contextId")?.unwrap_or(Realm::Host);
    let Realm::Client(context_id) = realm else { return Err(cdp::native_error(&request.method)) };
    assert_client_evaluation(&request.params)?;
    let reply = ctx.reply(request.id, move |ctx, value| {
        expect_op(&value, "evaluate")?;
        Ok(completion(ctx.state, context_id, &value["completion"], group.as_deref()))
    });
    ctx.runtime_request(context_id, Value::Object(command), reply);
    Ok(())
}

/// Resolve the object id held in `params[key]`; `None` when absent or not this table's.
fn route_of(ctx: &SessionCtx<'_>, request: &CdpRequest, key: &str) -> Result<Option<(String, ObjectRoute)>, String> {
    let Some(object_id) = request.params.get(key).and_then(Value::as_str) else { return Ok(None) };
    Ok(ctx.state.objects.resolve(object_id)?.map(|route| (object_id.to_string(), route)))
}

fn get_properties(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Result<bool, String> {
    let Some((_, route)) = route_of(ctx, request, "objectId")? else { return Ok(false) };
    let params = &request.params;
    exact(
        params,
        &["objectId", "ownProperties", "accessorPropertiesOnly", "generatePreview", "nonIndexedPropertiesOnly"],
        "Runtime.getProperties params",
    )?;
    let mut command = Map::new();
    command.insert("op".into(), json!("get-properties"));
    copy_booleans(params, &["ownProperties", "accessorPropertiesOnly", "generatePreview", "nonIndexedPropertiesOnly"], &mut command)?;
    command.insert("handle".into(), json!(route.handle));
    let (context_id, group) = (route.context_id, route.group);
    let reply = ctx.reply(request.id, move |ctx, value| {
        expect_op(&value, "get-properties")?;
        Ok(properties(ctx.state, context_id, &value, group.as_deref()))
    });
    ctx.runtime_request(context_id, Value::Object(command), reply);
    Ok(true)
}

fn call_function(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Result<bool, String> {
    let object_id = request.params.get("objectId").and_then(Value::as_str);
    let receiver = route_of(ctx, request, "objectId")?.map(|(_, route)| route);
    let selected = realm_from_selector(ctx.state, &request.params, "executionContextId")?;
    if receiver.is_none() && selected.is_none() && object_id.is_some() {
        return Ok(false);
    }
    let realm = receiver.as_ref().map(|r| Realm::Client(r.context_id)).or(selected).unwrap_or(Realm::Host);
    if let (Some(receiver), Some(selected)) = (&receiver, selected) {
        if Realm::Client(receiver.context_id) != selected {
            return Err("Runtime.callFunctionOn receiver and execution context belong to different realms".into());
        }
    }
    let (mut command, arguments, group) = parse_call_function(&request.params)?;
    let Realm::Client(context_id) = realm else { return Err(cdp::native_error(&request.method)) };
    assert_client_call(&request.params)?;
    let group = group.or_else(|| receiver.as_ref().and_then(|r| r.group.clone()));
    if let Some(receiver) = &receiver {
        command.insert("receiver".into(), json!(receiver.handle));
    }
    let mut routed = Vec::new();
    for argument in arguments {
        match argument {
            CallArgument::Plain(value) => routed.push(value),
            CallArgument::Object(object_id) => match ctx.state.objects.resolve(&object_id)? {
                Some(route) if route.context_id == context_id => routed.push(json!({ "kind": "object", "handle": route.handle })),
                _ => return Err("Runtime.callFunctionOn cannot pass an object between realms".into()),
            },
        }
    }
    command.insert("arguments".into(), Value::Array(routed));
    let reply = ctx.reply(request.id, move |ctx, value| {
        expect_op(&value, "call-function")?;
        Ok(completion(ctx.state, context_id, &value["completion"], group.as_deref()))
    });
    ctx.runtime_request(context_id, Value::Object(command), reply);
    Ok(true)
}

fn await_promise(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Result<bool, String> {
    let Some((_, route)) = route_of(ctx, request, "promiseObjectId")? else { return Ok(false) };
    let params = &request.params;
    exact(params, &["promiseObjectId", "returnByValue", "generatePreview"], "Runtime.awaitPromise params")?;
    let mut command = Map::new();
    command.insert("op".into(), json!("await-promise"));
    copy_booleans(params, &["returnByValue", "generatePreview"], &mut command)?;
    command.insert("promise".into(), json!(route.handle));
    let (context_id, group) = (route.context_id, route.group);
    let reply = ctx.reply(request.id, move |ctx, value| {
        expect_op(&value, "await-promise")?;
        Ok(completion(ctx.state, context_id, &value["completion"], group.as_deref()))
    });
    ctx.runtime_request(context_id, Value::Object(command), reply);
    Ok(true)
}

fn release_object(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Result<bool, String> {
    let Some((object_id, route)) = route_of(ctx, request, "objectId")? else { return Ok(false) };
    exact(&request.params, &["objectId"], "Runtime.releaseObject params")?;
    let reply = ctx.reply(request.id, move |ctx, value| {
        expect_op(&value, "release-object")?;
        ctx.state.objects.release(&object_id);
        Ok(json!({}))
    });
    ctx.runtime_request(route.context_id, json!({ "op": "release-object", "handle": route.handle }), reply);
    Ok(true)
}

/// Send `release-object-group` to every realm in `contexts`, then forget the group locally.
fn release_group_in(ctx: &mut SessionCtx<'_>, id: u64, group: String, contexts: Vec<i64>) {
    let forget = group.clone();
    let join = Join::start(ctx, contexts.len(), move |ctx, error| {
        ctx.state.objects.release_group(&forget);
        ctx.respond(id, error.map_or(Ok(json!({})), Err));
    });
    for context_id in contexts {
        let part = join.clone();
        let reply = ctx.on_reply(Box::new(move |ctx, result| {
            let error = result.map_err(|e| e.message).and_then(|value| expect_op(&value, "release-object-group")).err();
            Join::settle(&part, ctx, error);
        }));
        ctx.runtime_request(context_id, json!({ "op": "release-object-group", "objectGroup": group }), reply);
    }
}

fn release_object_group(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Result<(), String> {
    exact(&request.params, &["objectGroup"], "Runtime.releaseObjectGroup params")?;
    let Some(group) = request.params.get("objectGroup").and_then(Value::as_str) else {
        return Err("Runtime.releaseObjectGroup objectGroup must be a string".into());
    };
    let contexts = ctx.state.objects.realms_in_group(group);
    release_group_in(ctx, request.id, group.to_string(), contexts);
    Ok(())
}

fn global_lexical_scope_names(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Result<(), String> {
    exact(&request.params, &["executionContextId"], "Runtime.globalLexicalScopeNames params")?;
    parse_context_selector(&request.params, "executionContextId")?;
    let realm = realm_from_selector(ctx.state, &request.params, "executionContextId")?.unwrap_or(Realm::Host);
    let Realm::Client(context_id) = realm else { return Err(cdp::native_error(&request.method)) };
    let reply = ctx.reply(request.id, move |_, value| {
        expect_op(&value, "global-lexical-scope-names")?;
        Ok(json!({ "names": value.get("names").cloned().unwrap_or_else(|| json!([])) }))
    });
    ctx.runtime_request(context_id, json!({ "op": "global-lexical-scope-names" }), reply);
    Ok(())
}

/// Clear the Host ring, then release every realm's `console` group.
fn discard_console_entries(ctx: &mut SessionCtx<'_>, request: &CdpRequest) {
    ctx.console.clear();
    let contexts: Vec<i64> = ctx.state.realms.iter().map(|r| r.context_id()).collect();
    release_group_in(ctx, request.id, "console".into(), contexts);
}

/// `resolveObject`: evaluate a realm-registry lookup in the Client that owns a Cordis node.
pub(super) fn resolve_object(
    ctx: &mut SessionCtx<'_>,
    context_id: i64,
    expression: String,
    group: Option<String>,
    then: impl FnOnce(&mut SessionCtx<'_>, Result<Value, String>) + Send + 'static,
) {
    let mut command = json!({ "op": "evaluate", "expression": expression, "generatePreview": true });
    if let Some(group) = &group {
        command["objectGroup"] = json!(group);
    }
    let reply = ctx.on_reply(Box::new(move |ctx, result| {
        let outcome = result.map_err(|e| e.message).and_then(|value| {
            expect_op(&value, "evaluate")?;
            if value["completion"].get("exceptionDetails").is_some() {
                return Err("Cordis object lookup failed".into());
            }
            Ok(completion(ctx.state, context_id, &value["completion"], group.as_deref())["result"].clone())
        });
        then(ctx, outcome);
    }));
    ctx.runtime_request(context_id, command, reply);
}
