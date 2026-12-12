//! `worker/cdp/protocol.ts`, `worker/cdp/target.ts` and `worker/cdp/session.ts` for the Rust Host
//! page target: request parsing, the page scaffold, `Network`, the Host console projection, the
//! `DSHInspector` domain, and explicit errors for the V8-only domains the native Host cannot serve.

use super::console::HOST_CONTEXT_ID;
use super::server::Hub;
use serde_json::{json, Map, Value};

pub const TARGET_TITLE: &str = "DeepSeek Harness Host";
pub const HOST_FRAME_ID: &str = "dsh-inspector-host-frame";
pub const LOADER_ID: &str = "dsh-inspector-loader";
pub const PRODUCT: &str = "dsh-experimental-inspector/0";

/// Parsed client request (`CdpRequest`).
#[derive(Clone, Debug, PartialEq)]
pub struct CdpRequest {
    pub id: u64,
    pub method: String,
    pub params: Map<String, Value>,
    /// Flattened-session id; only meaningful on proxied client targets.
    pub session_id: Option<String>,
}

/// `parseCdpRequest`.
pub fn parse_cdp_request(value: &Value) -> Result<CdpRequest, String> {
    const INVALID: &str = "inspector CDP: invalid request";
    let map = value.as_object().ok_or(INVALID)?;
    let id = map.get("id").and_then(Value::as_u64).filter(|id| *id <= 9_007_199_254_740_991).ok_or(INVALID)?;
    let method = map.get("method").and_then(Value::as_str).filter(|m| !m.is_empty()).ok_or(INVALID)?;
    let params = match map.get("params") {
        None => Map::new(),
        Some(Value::Object(params)) => params.clone(),
        Some(_) => return Err(INVALID.into()),
    };
    let session_id = map.get("sessionId").and_then(Value::as_str).map(str::to_string);
    Ok(CdpRequest { id, method: method.into(), params, session_id })
}

/// `cdpError`.
pub fn cdp_error(id: u64, code: i64, message: &str) -> Value {
    json!({ "id": id, "error": { "code": code, "message": message } })
}

/// Domains the original served from the Host's V8 isolate (`NATIVE_DOMAINS` plus Debugger).
const V8_ONLY: [&str; 5] = ["Runtime", "Debugger", "Profiler", "HeapProfiler", "Schema"];

/// `handleScaffold`: identity and page methods; `None` when not owned.
pub fn scaffold(method: &str, target_id: &str) -> Option<Value> {
    let frame = json!({
        "id": HOST_FRAME_ID, "loaderId": LOADER_ID, "url": "dsh://host", "domainAndRegistry": "",
        "securityOrigin": "dsh://host", "mimeType": "text/html", "secureContextType": "Secure",
        "crossOriginIsolatedContextType": "NotIsolated", "gatedAPIFeatures": [],
    });
    Some(match method {
        "Page.enable" | "Page.disable" | "Page.setLifecycleEventsEnabled" | "Target.setDiscoverTargets"
        | "Target.setAutoAttach" | "Log.enable" | "Log.disable" | "Console.enable" | "Console.disable" => json!({}),
        "Page.getFrameTree" => json!({ "frameTree": { "frame": frame, "childFrames": [] } }),
        "Page.getResourceTree" => json!({ "frameTree": { "frame": frame, "resources": [] } }),
        "Page.getNavigationHistory" => json!({
            "currentIndex": 0,
            "entries": [{ "id": 1, "url": "dsh://host", "userTypedURL": "dsh://host", "title": TARGET_TITLE, "transitionType": "typed" }],
        }),
        "Target.getTargetInfo" => json!({
            "targetInfo": {
                "targetId": target_id, "type": "page", "title": TARGET_TITLE, "url": "dsh://host",
                "attached": true, "canAccessOpener": false,
            },
        }),
        "Browser.getVersion" => json!({
            "protocolVersion": "1.3", "product": PRODUCT, "revision": "@experimental",
            "userAgent": "dsh-experimental-inspector", "jsVersion": "",
        }),
        _ => return None,
    })
}

/// `Runtime.executionContextCreated` params for the default Host context.
pub fn host_context(target_id: &str) -> Value {
    json!({
        "context": {
            "id": HOST_CONTEXT_ID, "origin": "", "name": "Host", "uniqueId": format!("{target_id}-host"),
            "auxData": { "isDefault": true, "type": "default", "frameId": HOST_FRAME_ID },
        },
    })
}

/// Dispatch one Host-target request; returns the response envelope.
pub fn dispatch(hub: &Hub, session: u64, request: &CdpRequest) -> Value {
    match dispatch_result(hub, session, request) {
        Ok(result) => json!({ "id": request.id, "result": result }),
        Err((code, message)) => cdp_error(request.id, code, &message),
    }
}

fn dispatch_result(hub: &Hub, session: u64, request: &CdpRequest) -> Result<Value, (i64, String)> {
    let method = request.method.as_str();
    let failed = |message: String| (-32000, message);
    if method.starts_with("Network.") {
        return hub.network_call(session, method, &request.params).map_err(failed);
    }
    match method {
        "DSHInspector.enable" => return Ok(json!({ "sources": hub.set_diagnostics(session, true) })),
        "DSHInspector.disable" => {
            hub.set_diagnostics(session, false);
            return Ok(json!({}));
        }
        "DSHInspector.getSources" => return Ok(json!({ "sources": hub.visible_sources(session) })),
        "DSHInspector.getCordisTree" => return Ok(json!({ "tree": hub.visible_tree(session) })),
        "Runtime.enable" => {
            hub.enable_runtime(session);
            return Ok(json!({}));
        }
        "Runtime.disable" => {
            hub.disable_runtime(session);
            return Ok(json!({}));
        }
        "Runtime.discardConsoleEntries" => {
            hub.discard_console();
            return Ok(json!({}));
        }
        "Runtime.runIfWaitingForDebugger" => return Ok(json!({})),
        _ => {}
    }
    let domain = method.split('.').next().unwrap_or("");
    if V8_ONLY.contains(&domain) {
        return Err(failed(format!(
            "{method} is unavailable: the dsh Host is native Rust and has no JavaScript realm"
        )));
    }
    scaffold(method, hub.target_id()).ok_or_else(|| (-32601, format!("Method not found: {method}")))
}
