//! `worker/cdp/domains/debugger/{session,projector,script-registry,cdp-params}.ts` with the
//! Client source backend of `worker/realms/client/sources.ts`: read-only Sources for Client
//! realms (`Debugger.scriptParsed` from the Client catalog, `getScriptSource` and
//! `searchInContent` through bounded `client-sources` chunk reads). Client realms have no
//! debugger (`clientDebuggerCapability`), and the native Host has none either, so pausing,
//! stepping and breakpoints keep the original's unsupported answers or the native-Host error.

use super::cdp::{self, CdpRequest};
use super::cdp_runtime::check_string_id;
use super::json::{exact_keys, optional_boolean};
use super::realm_sessions::{Join, JoinRef, SessionCtx};
use crate::experimental::hook_protocol::js_regexp::JsRegExp;
use base64::Engine;
use serde_json::{json, Map, Value};
use std::collections::HashSet;

const CLIENT_DEBUGGER_UNAVAILABLE: &str = "Client native debugging is unavailable";
const CLIENT_SCRIPT_GONE: &str = "Client script is no longer available";

/// One announced script and the realm that owns its content (`DebuggerScriptRoute`).
struct ScriptRoute {
    script_id: String,
    context_id: i64,
    script: Value,
}

/// `DebuggerScriptRegistry`.
#[derive(Default)]
pub(super) struct ScriptRegistry {
    routes: Vec<ScriptRoute>,
    retired_unsupported: HashSet<String>,
}

impl ScriptRegistry {
    /// `register`: whether this is the script's first announcement.
    fn register(&mut self, context_id: i64, script: &Value) -> bool {
        let script_id = script.get("scriptKey").and_then(Value::as_str).unwrap_or("").to_string();
        let route = ScriptRoute { script_id: script_id.clone(), context_id, script: script.clone() };
        match self.routes.iter_mut().find(|r| r.script_id == script_id) {
            Some(existing) => {
                *existing = route;
                false
            }
            None => {
                self.routes.push(route);
                true
            }
        }
    }

    fn resolve(&self, script_id: &str) -> Result<Option<&ScriptRoute>, String> {
        check_string_id(script_id, "scriptId")?;
        Ok(self.routes.iter().find(|r| r.script_id == script_id))
    }

    fn by_field(&self, field: &str, value: &str) -> Option<&ScriptRoute> {
        self.routes.iter().find(|r| r.script.get(field).and_then(Value::as_str) == Some(value))
    }

    /// `byUrlPattern`: the first route whose url matches `new RegExp(pattern, 'u')`.
    fn by_url_pattern(&self, pattern: &str) -> Result<Option<&ScriptRoute>, String> {
        let expression = js_regex(pattern, false)?;
        Ok(self.routes.iter().find(|r| r.script.get("url").and_then(Value::as_str).is_some_and(|url| expression.test(url))))
    }

    fn was_unsupported(&self, script_id: &str) -> Result<bool, String> {
        check_string_id(script_id, "scriptId")?;
        Ok(self.retired_unsupported.contains(script_id))
    }

    /// `removeRealm`: Client realms never debug, so their ids keep failing as Client scripts.
    pub fn remove_realm(&mut self, context_id: i64) {
        let retired = &mut self.retired_unsupported;
        self.routes.retain(|r| {
            if r.context_id == context_id {
                retired.insert(r.script_id.clone());
                return false;
            }
            true
        });
    }

    fn clear(&mut self) {
        self.routes.clear();
        self.retired_unsupported.clear();
    }
}

/// Debugger state of one DevTools connection.
#[derive(Default)]
pub(super) struct DebuggerState {
    pub enabled: bool,
    pub scripts: ScriptRegistry,
}

/// `DebuggerDomainSession.handle` for every `Debugger.*` method.
pub(super) fn handle(ctx: &mut SessionCtx<'_>, request: &CdpRequest) {
    let params = &request.params;
    let result = match request.method.as_str() {
        "Debugger.enable" => enable(ctx, request),
        "Debugger.disable" => exact_keys(params, &[], "Debugger.disable parameters").map(|_| {
            disable(ctx);
            Some(json!({}))
        }),
        "Debugger.getScriptSource" => get_script_source(ctx, request),
        "Debugger.searchInContent" => search_in_content(ctx, request),
        "Debugger.evaluateOnCallFrame" => evaluate_on_call_frame(params),
        "Debugger.pause" => exact_keys(params, &[], "Debugger.pause parameters")
            .and_then(|_| Err("Debugger.pause is unsupported by every active realm".into())),
        "Debugger.resume" => exact_keys(params, &["terminateOnResume"], "Debugger.resume parameters")
            .and_then(|_| optional_boolean(params, "terminateOnResume"))
            .and_then(|_| Err("Debugger.resume is unsupported by every active realm".into())),
        _ => match unsupported_route(ctx, params) {
            Ok(Some(reason)) => Err(reason),
            Ok(None) => Err(cdp::native_error(&request.method)),
            Err(message) => Err(message),
        },
    };
    match result {
        Ok(Some(value)) => ctx.respond(request.id, Ok(value)),
        Ok(None) => {}
        Err(message) => ctx.respond(request.id, Err(message)),
    }
}

/// `Ok(None)`: the response follows from a Client reply.
type Outcome = Result<Option<Value>, String>;

fn enable(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Outcome {
    exact_keys(&request.params, &["maxScriptsCacheSize"], "Debugger.enable parameters")?;
    if ctx.state.debugger.enabled {
        return Ok(Some(json!({})));
    }
    if let Some(size) = request.params.get("maxScriptsCacheSize") {
        if !size.as_f64().is_some_and(|f| f.is_finite() && f >= 0.0) {
            return Err("Debugger.enable maxScriptsCacheSize must be a non-negative number".into());
        }
    }
    ctx.state.debugger.enabled = true;
    let contexts: Vec<i64> = ctx.state.realms.iter().map(|r| r.context_id()).collect();
    let id = request.id;
    let join = Join::start(ctx, contexts.len(), move |ctx, error| match error {
        None => ctx.respond(id, Ok(json!({}))),
        Some(message) => {
            ctx.state.debugger.enabled = false;
            ctx.state.debugger.scripts.clear();
            ctx.respond(id, Err(message));
        }
    });
    for context_id in contexts {
        publish_catalog(ctx, context_id, Some(join.clone()));
    }
    Ok(None)
}

fn disable(ctx: &mut SessionCtx<'_>) {
    ctx.state.debugger.enabled = false;
    ctx.state.debugger.scripts.clear();
    ctx.state.objects.release_group("backtrace");
}

/// `publishCatalog`: announce one realm's scripts, loading its catalog once per connection.
pub(super) fn publish_catalog(ctx: &mut SessionCtx<'_>, context_id: i64, join: Option<JoinRef>) {
    let settle = |ctx: &mut SessionCtx<'_>, join: Option<JoinRef>, error: Option<String>| {
        if let Some(join) = join {
            Join::settle(&join, ctx, error);
        }
    };
    let Some(realm) = ctx.state.realm(context_id) else { return settle(ctx, join, None) };
    if !ctx.state.debugger.enabled || !realm.supports("client-sources") {
        return settle(ctx, join, None);
    }
    if let Some(catalog) = realm.catalog.clone() {
        publish_scripts(ctx, context_id, &catalog);
        return settle(ctx, join, None);
    }
    let reply = ctx.on_reply(Box::new(move |ctx, result| {
        let loaded = result.map_err(|e| e.message).and_then(|value| load_catalog(ctx, context_id, &value));
        match loaded {
            Ok(catalog) => {
                publish_scripts(ctx, context_id, &catalog);
                settle(ctx, join, None);
            }
            Err(message) => settle(ctx, join, Some(message)),
        }
    }));
    ctx.source_request(context_id, json!({ "op": "list-scripts" }), reply);
}

/// `loadCatalog` + `register`: public script keys and the realm's context on every script.
fn load_catalog(ctx: &mut SessionCtx<'_>, context_id: i64, value: &Value) -> Result<Vec<Value>, String> {
    expect_op(value, "list-scripts")?;
    let Some(realm) = ctx.state.realm_mut(context_id) else { return Err("Client source session is closed".into()) };
    let scripts = value.get("scripts").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut catalog = Vec::with_capacity(scripts.len());
    for script in scripts {
        let local = script.get("scriptKey").and_then(Value::as_str).unwrap_or("").to_string();
        let public = realm.to_runtime(&local);
        let mut descriptor = script.as_object().cloned().unwrap_or_default();
        descriptor.insert("scriptKey".into(), json!(public));
        descriptor.insert("executionContextId".into(), json!(context_id));
        realm.local_keys.insert(public, local);
        catalog.push(Value::Object(descriptor));
    }
    realm.catalog = Some(catalog.clone());
    Ok(catalog)
}

/// `publishScript` for each script: `Debugger.scriptParsed` on first registration.
fn publish_scripts(ctx: &mut SessionCtx<'_>, context_id: i64, catalog: &[Value]) {
    for script in catalog {
        if !ctx.state.debugger.enabled || ctx.state.realm(context_id).is_none() {
            return;
        }
        if ctx.state.debugger.scripts.register(context_id, script) {
            ctx.event("Debugger.scriptParsed", script_parsed(script, context_id));
        }
    }
}

/// `scriptParsedEvent`.
fn script_parsed(script: &Value, context_id: i64) -> Value {
    let field = |key: &str| script.get(key).cloned().unwrap_or(Value::Null);
    let mut params = Map::new();
    params.insert("scriptId".into(), field("scriptKey"));
    for key in ["url", "startLine", "startColumn", "endLine", "endColumn"] {
        params.insert(key.into(), field(key));
    }
    params.insert("executionContextId".into(), script.get("executionContextId").cloned().unwrap_or(json!(context_id)));
    params.insert("hash".into(), field("hash"));
    params.insert("buildId".into(), script.get("buildId").cloned().unwrap_or(json!("")));
    if let Some(map) = script.get("sourceMapUrl") {
        params.insert("sourceMapURL".into(), map.clone());
    }
    for key in ["isModule", "length"] {
        if let Some(value) = script.get(key) {
            params.insert(key.into(), value.clone());
        }
    }
    Value::Object(params)
}

fn expect_op(value: &Value, op: &str) -> Result<(), String> {
    let actual = value.get("op").and_then(Value::as_str).unwrap_or("");
    if actual != op {
        return Err(format!("Client source returned {actual} for {op}"));
    }
    Ok(())
}

/// A routed Client script: its realm and Client-local key, or why it is not one.
fn client_script(ctx: &SessionCtx<'_>, script_id: &str) -> Result<Option<(i64, String)>, String> {
    let Some(route) = ctx.state.debugger.scripts.resolve(script_id)? else {
        if ctx.state.debugger.scripts.was_unsupported(script_id)? || script_id.starts_with("client:") {
            return Err(CLIENT_SCRIPT_GONE.into());
        }
        return Ok(None);
    };
    let local = ctx.state.realm(route.context_id).and_then(|r| r.local_keys.get(script_id).cloned());
    let Some(local) = local else { return Err(CLIENT_SCRIPT_GONE.into()) };
    Ok(Some((route.context_id, local)))
}

fn get_script_source(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Outcome {
    exact_keys(&request.params, &["scriptId"], "Debugger.getScriptSource parameters")?;
    let Some(script_id) = request.params.get("scriptId").and_then(Value::as_str) else {
        return Err("Debugger.getScriptSource requires scriptId".into());
    };
    let Some((context_id, local)) = client_script(ctx, script_id)? else { return Err(cdp::native_error(&request.method)) };
    let id = request.id;
    read_source(ctx, context_id, local, Box::new(move |ctx, source| {
        ctx.respond(id, source.map(|text| json!({ "scriptSource": text })));
    }));
    Ok(None)
}

fn search_in_content(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Outcome {
    let params = &request.params;
    exact_keys(params, &["scriptId", "query", "caseSensitive", "isRegex"], "Debugger.searchInContent parameters")?;
    let (Some(script_id), Some(query)) = (params.get("scriptId").and_then(Value::as_str), params.get("query").and_then(Value::as_str))
    else {
        return Err("Debugger.searchInContent requires scriptId and query".into());
    };
    if params.get("caseSensitive").is_some_and(|v| !v.is_boolean()) {
        return Err("Debugger.searchInContent caseSensitive must be a boolean".into());
    }
    if params.get("isRegex").is_some_and(|v| !v.is_boolean()) {
        return Err("Debugger.searchInContent isRegex must be a boolean".into());
    }
    let Some((context_id, local)) = client_script(ctx, script_id)? else { return Err(cdp::native_error(&request.method)) };
    let case_sensitive = params.get("caseSensitive") == Some(&Value::Bool(true));
    let expression = if params.get("isRegex") == Some(&Value::Bool(true)) {
        Some(js_regex(query, !case_sensitive)?)
    } else {
        None
    };
    let (id, query) = (request.id, query.to_string());
    read_source(ctx, context_id, local, Box::new(move |ctx, source| {
        let found = source.map(|text| json!({ "result": search_lines(&text, &query, case_sensitive, expression.as_ref()) }));
        ctx.respond(id, found);
    }));
    Ok(None)
}

/// `new RegExp(pattern, 'u' | 'iu')` on the shared V8-compatible matcher (backreferences,
/// lookaround, named groups). `i` is a scoped modifier around the whole pattern. Recorded
/// difference: the matcher implements the flagless grammar, so the `u` flag's stricter syntax,
/// `\u{...}` escapes, code-point `.` and Unicode case folding are not reproduced.
fn js_regex(pattern: &str, ignore_case: bool) -> Result<JsRegExp, String> {
    let invalid = |error: String| format!("Invalid regular expression: /{pattern}/{}: {error}", if ignore_case { "iu" } else { "u" });
    // Validate the pattern as written first: wrapping can balance it (`a)(b` -> `(?i:a)(b)`).
    let plain = JsRegExp::new(pattern).map_err(invalid)?;
    if !ignore_case {
        return Ok(plain);
    }
    JsRegExp::new(&format!("(?i:{pattern})")).map_err(invalid)
}

/// `searchLines`: a literal query, or `expression.test(line)` per line.
fn search_lines(source: &str, query: &str, case_sensitive: bool, expression: Option<&JsRegExp>) -> Value {
    let expected = if case_sensitive { query.to_string() } else { query.to_lowercase() };
    let lines: Vec<Value> = source
        .split('\n')
        .enumerate()
        .filter(|(_, line)| match expression {
            Some(expression) => expression.test(line),
            None if case_sensitive => line.contains(&expected),
            None => line.to_lowercase().contains(&expected),
        })
        .map(|(number, line)| json!({ "lineNumber": number, "lineContent": line }))
        .collect();
    Value::Array(lines)
}

type SourceDone = Box<dyn FnOnce(&mut SessionCtx<'_>, Result<String, String>) + Send>;

/// `getScriptSource` -> `read(localKey, 'source')`: bounded chunks until `eof`, then strict
/// UTF-8.
fn read_source(ctx: &mut SessionCtx<'_>, context_id: i64, local: String, done: SourceDone) {
    let limits = (ctx.sources.chunk_bytes, ctx.sources.max_content_bytes);
    read_chunk(ctx, context_id, local, 0, Vec::new(), limits, done);
}

fn read_chunk(
    ctx: &mut SessionCtx<'_>,
    context_id: i64,
    local: String,
    offset: u64,
    mut bytes: Vec<u8>,
    limits: (u64, u64),
    done: SourceDone,
) {
    let (chunk_bytes, max_bytes) = limits;
    let command = json!({
        "op": "get-content-chunk", "scriptKey": local, "content": "source", "offset": offset, "maxBytes": chunk_bytes,
    });
    let reply = ctx.on_reply(Box::new(move |ctx, result| {
        let chunk = result.map_err(|e| e.message).and_then(|value| {
            expect_op(&value, "get-content-chunk")?;
            if value.get("available") != Some(&Value::Bool(true)) {
                return Err("Client script source is unavailable".into());
            }
            const INVALID: &str = "Client source returned an invalid content chunk";
            let data = value.get("data").and_then(Value::as_str).unwrap_or("");
            let decoded = base64::engine::general_purpose::STANDARD.decode(data).map_err(|_| INVALID.to_string())?;
            let next = value.get("nextOffset").and_then(Value::as_u64).unwrap_or(u64::MAX);
            let eof = value.get("eof") == Some(&Value::Bool(true));
            let length = decoded.len() as u64;
            if length > chunk_bytes || next != offset + length || (!eof && next == offset) || next > max_bytes {
                return Err(INVALID.into());
            }
            Ok((decoded, next, eof))
        });
        match chunk {
            Err(message) => done(ctx, Err(message)),
            Ok((decoded, next, eof)) => {
                bytes.extend_from_slice(&decoded);
                if !eof {
                    return read_chunk(ctx, context_id, local, next, bytes, limits, done);
                }
                let text = String::from_utf8(bytes).map_err(|_| "The encoded data was not valid for encoding utf-8".to_string());
                done(ctx, text);
            }
        }
    }));
    ctx.source_request(context_id, command, reply);
}

/// `parseCallFrameEvaluation`; no active realm can evaluate on a call frame.
fn evaluate_on_call_frame(params: &Map<String, Value>) -> Outcome {
    exact_keys(
        params,
        &[
            "callFrameId", "expression", "objectGroup", "includeCommandLineAPI", "silent", "returnByValue", "generatePreview",
            "throwOnSideEffect", "timeout",
        ],
        "Debugger.evaluateOnCallFrame parameters",
    )?;
    let (Some(frame), Some(_)) = (params.get("callFrameId").and_then(Value::as_str), params.get("expression").and_then(Value::as_str))
    else {
        return Err("Debugger.evaluateOnCallFrame requires callFrameId and expression".into());
    };
    if params.get("timeout").is_some_and(|t| !t.as_f64().is_some_and(|f| f.is_finite() && f >= 0.0)) {
        return Err("Debugger.evaluateOnCallFrame timeout must be a non-negative number".into());
    }
    super::json::optional_string(params, "objectGroup")?;
    for key in ["includeCommandLineAPI", "silent", "returnByValue", "generatePreview", "throwOnSideEffect"] {
        optional_boolean(params, key)?;
    }
    if frame.starts_with("client:") {
        return Err(CLIENT_DEBUGGER_UNAVAILABLE.into());
    }
    Err("No active realm supports call-frame evaluation".into())
}

/// `requestScriptId`.
fn request_script_id(params: &Map<String, Value>) -> Option<&str> {
    if let Some(id) = params.get("scriptId").and_then(Value::as_str) {
        return Some(id);
    }
    ["location", "start", "end"]
        .iter()
        .find_map(|key| params.get(*key).and_then(Value::as_object).and_then(|m| m.get("scriptId")).and_then(Value::as_str))
}

/// `unsupportedRoute`: a native Debugger method aimed at a Client script or object.
fn unsupported_route(ctx: &SessionCtx<'_>, params: &Map<String, Value>) -> Result<Option<String>, String> {
    let scripts = &ctx.state.debugger.scripts;
    if let Some(script_id) = request_script_id(params) {
        if scripts.resolve(script_id)?.is_some() {
            return Ok(Some(CLIENT_DEBUGGER_UNAVAILABLE.into()));
        }
        if scripts.was_unsupported(script_id)? {
            return Ok(Some(CLIENT_SCRIPT_GONE.into()));
        }
    }
    if let Some(url) = params.get("url").and_then(Value::as_str) {
        if scripts.by_field("url", url).is_some() {
            return Ok(Some(CLIENT_DEBUGGER_UNAVAILABLE.into()));
        }
    }
    if let Some(pattern) = params.get("urlRegex").and_then(Value::as_str) {
        if scripts.by_url_pattern(pattern)?.is_some() {
            return Ok(Some(CLIENT_DEBUGGER_UNAVAILABLE.into()));
        }
    }
    if let Some(hash) = params.get("scriptHash").and_then(Value::as_str) {
        if scripts.by_field("hash", hash).is_some() {
            return Ok(Some(CLIENT_DEBUGGER_UNAVAILABLE.into()));
        }
    }
    if let Some(object_id) = params.get("objectId").and_then(Value::as_str) {
        if ctx.state.objects.resolve(object_id)?.is_some() {
            return Ok(Some(CLIENT_DEBUGGER_UNAVAILABLE.into()));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod regex_tests {
    use super::{js_regex, search_lines};
    use serde_json::json;

    #[test]
    fn search_in_content_matches_lines_with_a_regular_expression() {
        let source = "const A = 1;\nlet b = 22;\nCONST c = 333;";
        let sensitive = js_regex(r"^const\s+\w", false).unwrap();
        assert_eq!(search_lines(source, "", true, Some(&sensitive)), json!([{ "lineNumber": 0, "lineContent": "const A = 1;" }]));
        let insensitive = js_regex(r"^const", true).unwrap();
        let found = search_lines(source, "", false, Some(&insensitive));
        assert_eq!(found.as_array().unwrap().len(), 2);
        assert_eq!(search_lines(source, "\\d{3}", true, None), json!([]));
        assert_eq!(search_lines(source, "B =", false, None), json!([{ "lineNumber": 1, "lineContent": "let b = 22;" }]));
        assert!(js_regex("(", false).unwrap_err().starts_with("Invalid regular expression: /(/u"));
        // Rejected as written, even though `(?i:a)(b)` would parse.
        assert!(js_regex("a)(b", true).unwrap_err().starts_with("Invalid regular expression: /a)(b/iu"));
        // V8 accepts backreferences and lookaround: `(a)\1` matches `aa`.
        let back = js_regex(r"(a)\1", true).unwrap();
        assert_eq!(search_lines("a\nxAAx\nab", "", false, Some(&back)), json!([{ "lineNumber": 1, "lineContent": "xAAx" }]));
        let look = js_regex(r"(?<=let )b(?= =)", false).unwrap();
        assert_eq!(search_lines(source, "", true, Some(&look)), json!([{ "lineNumber": 1, "lineContent": "let b = 22;" }]));
    }
}
