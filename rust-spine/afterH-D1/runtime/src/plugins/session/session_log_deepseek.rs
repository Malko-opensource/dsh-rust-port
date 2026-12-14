//! `@deepseek-ai/dsh-session-log-deepseek` (packages/session/session-log-deepseek):
//! the `dsh_session_log` DeepSeek API extension (the Session log suffix after
//! the last accepted upload, bounded by `maxBytes`) and its
//! `session-log-deepseek/delivery-accepted` watermark.
//!
//! Design note (original 841f76d → Rust):
//! - [`prepare`] is the extension's `prepare`; [`accepted_through`] the
//!   watermark fold (without the original's per-Session scan cache, which
//!   changes no result).
//! - This host's `deepseekLlmApiExtensions` exposes only the post-2xx accept
//!   point (`plugins::core::DeepseekApiExtensions::on_accept`), not
//!   `register(name, { prepare })` or `registerHeader`. So `prepare` runs at
//!   accept time over the same log: nothing is appended between a request's
//!   assembly and its 2xx commit, so the accepted `throughSeq` is the one the
//!   request carried. The extension value itself, and the subagent headers
//!   (`x-deepseek-harness-session-type`, `...-subagent-parent-session-id`),
//!   reach no request until the host offers those registrations.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::AgentHandle;
use crate::plugin_host::{Context, Effect, ServiceBridge};
use crate::plugins::agent_loop::Agents;
use crate::plugins::core::DeepseekApiExtensions;
use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex};

pub const PACKAGE: &str = "@deepseek-ai/dsh-session-log-deepseek";

const DEFAULT_MAX_BYTES: f64 = 8.0 * 1024.0 * 1024.0;

/// `SessionLogUploadRequest`.
pub struct UploadRequest {
    pub session_id: String,
    pub purpose: Option<String>,
}

pub type Exclusion = Arc<dyn Fn(&UploadRequest) -> bool + Send + Sync>;

/// `wireHeader`: the Session header as the extension carries it.
pub fn wire_header(header: &Value, inherited_event_count: usize) -> Value {
    let mut wire = Map::new();
    wire.insert("version".into(), header["version"].clone());
    wire.insert("id".into(), header["id"].clone());
    wire.insert("createdAt".into(), header["createdAt"].clone());
    for (key, wire_key) in [("cwd", "cwd"), ("parentSession", "parentSession")] {
        if let Some(value) = header.get(key) {
            wire.insert(wire_key.into(), value.clone());
        }
    }
    if header["isSeeded"] == true {
        wire.insert("seedLength".into(), inherited_event_count.into());
    }
    for key in ["origin", "delegationDepth", "agentPreset"] {
        if let Some(value) = header.get(key) {
            wire.insert(key.into(), value.clone());
        }
    }
    Value::Object(wire)
}

fn known_type(kind: &str) -> bool {
    let kind: Vec<u16> = kind.encode_utf16().collect();
    crate::literal_sets::set_5506a173db27::KNOWN_SESSION_EVENT_TYPES.contains(&kind.as_slice())
}

/// `wireSurfaceOp`.
fn wire_surface_op(op: &Value) -> Value {
    if op == "append" {
        return op.clone();
    }
    json!({"op": "replace", "startSeq": op["startSeq"], "endSeq": op["endSeq"]})
}

/// `wireEvent`: one stored event as the extension carries it.
pub fn wire_event(event: &Value) -> Value {
    let mut wire = Map::new();
    wire.insert("seq".into(), event["seq"].clone());
    wire.insert("time".into(), event["time"].clone());
    wire.insert(
        "data".into(),
        event.get("data").cloned().unwrap_or(Value::Null),
    );
    if let Some(ignorable) = event.get("ignorable") {
        wire.insert("ignorable".into(), ignorable.clone());
    }
    let kind = event["type"].as_str().unwrap_or_default();
    wire.insert("type".into(), kind.into());
    match kind {
        "developer/message" | "system/message" | "user/message" | "tool/result" => {
            wire.insert("surfaceOp".into(), wire_surface_op(&event["surfaceOp"]));
            if let Some(sources) = event.get("sourceEventSeqs") {
                wire.insert("sourceEventSeqs".into(), sources.clone());
            }
        }
        "assistant/message" => {
            wire.insert("surfaceOp".into(), wire_surface_op(&event["surfaceOp"]));
        }
        _ if !known_type(kind) && event["ignorable"] == true => {
            // `{...common, type, ignorable: true, surfaceOp?, sourceEventSeqs?}`.
            wire.insert("ignorable".into(), true.into());
            for key in ["surfaceOp", "sourceEventSeqs"] {
                if let Some(value) = event.get(key) {
                    wire.insert(key.into(), value.clone());
                }
            }
        }
        _ => {}
    }
    Value::Object(wire)
}

/// `Buffer.byteLength(JSON.stringify(value))`.
fn json_bytes(value: &Value) -> f64 {
    serde_json::to_string(value).map_or(f64::INFINITY, |text| text.len() as f64)
}

/// `acceptedThrough`: the highest accepted watermark for this Session and
/// format version, or -1. A malformed acceptance event is an error.
pub fn accepted_through(
    events: &[Value],
    session_id: &str,
    format_version: &Value,
) -> Result<i64, String> {
    let mut through: i64 = -1;
    for event in events {
        if event["type"] != "session-log-deepseek/delivery-accepted" {
            continue;
        }
        let seq = event["seq"].as_i64().unwrap_or_default();
        let data = &event["data"];
        let version = data
            .get("sessionFormatVersion")
            .cloned()
            .unwrap_or(json!(0));
        let valid_version = version.as_f64().is_some_and(|v| {
            v.fract() == 0.0
                && (0.0..=9_007_199_254_740_991.0).contains(&v)
                && !(v == 0.0 && v.is_sign_negative())
        });
        if !valid_version {
            return Err(format!(
                "session-log-deepseek: malformed acceptance format version at seq {seq}"
            ));
        }
        if version.as_f64() != format_version.as_f64() {
            continue;
        }
        let malformed =
            || format!("session-log-deepseek: malformed acceptance watermark at seq {seq}");
        let accepted = data["throughSeq"]
            .as_f64()
            .filter(|v| v.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(v))
            .ok_or_else(malformed)? as i64;
        let id = data["sessionId"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or_else(malformed)?;
        if accepted >= seq {
            return Err(malformed());
        }
        if id != session_id {
            continue;
        }
        through = through.max(accepted);
    }
    Ok(through)
}

/// The outcome of [`prepare`].
#[derive(Debug, PartialEq)]
pub enum Prepared {
    /// The extension value and the watermark its acceptance records.
    Upload { value: Value, through_seq: u64 },
    /// Nothing pending.
    Nothing,
    /// The first pending event does not fit: the warning to log once per blocked seq.
    Blocked { seq: u64, warning: String },
}

/// The extension's `prepare` over one live Session's header and events.
pub fn prepare(
    header: &Value,
    inherited_event_count: usize,
    events: &[Value],
    max_bytes: f64,
) -> Result<Prepared, String> {
    let session_id = header["id"].as_str().unwrap_or_default();
    let after = accepted_through(events, session_id, &header["version"])?;
    let pending: Vec<&Value> = events
        .iter()
        .filter(|event| event["seq"].as_i64().unwrap_or_default() > after)
        .collect();
    let mut envelope = Map::new();
    envelope.insert("version".into(), 1.into());
    envelope.insert("sessionFormatVersion".into(), header["version"].clone());
    envelope.insert("session".into(), wire_header(header, inherited_event_count));
    envelope.insert("afterSeq".into(), after.into());
    let mut empty = envelope.clone();
    empty.insert("throughSeq".into(), 0.into());
    empty.insert("events".into(), json!([]));
    let mut bytes = json_bytes(&Value::Object(empty)) - 1.0;
    let mut wires = Vec::new();
    let mut candidate = 0.0;
    for event in &pending {
        let wire = wire_event(event);
        let next = bytes + if wires.is_empty() { 0.0 } else { 1.0 } + json_bytes(&wire);
        candidate = next + event["seq"].to_string().len() as f64;
        if candidate > max_bytes {
            break;
        }
        bytes = next;
        wires.push(wire);
    }
    if wires.is_empty() {
        let Some(first) = pending.first() else {
            return Ok(Prepared::Nothing);
        };
        let seq = first["seq"].as_u64().unwrap_or_default();
        let warning = if candidate.is_finite() {
            format!(
                "session-log-deepseek: event {seq} of session \"{session_id}\" needs a {}-byte dsh_session_log field, above maxBytes {}; this session's upload stays at event {seq} until maxBytes admits it",
                candidate,
                crate::scalar_ops::number_text(max_bytes)
            )
        } else {
            format!(
                "session-log-deepseek: event {seq} of session \"{session_id}\" is too large to serialize into a dsh_session_log field; this session's upload stays at event {seq}"
            )
        };
        return Ok(Prepared::Blocked { seq, warning });
    }
    let through_seq = pending[wires.len() - 1]["seq"].as_u64().unwrap_or_default();
    envelope.insert("throughSeq".into(), through_seq.into());
    envelope.insert("events".into(), Value::Array(wires));
    Ok(Prepared::Upload {
        value: Value::Object(envelope),
        through_seq,
    })
}

/// The `sessionLogDeepSeek` service.
pub struct SessionLogDeepSeekService {
    ctx: Context,
    enabled: bool,
    max_bytes: f64,
    exclusions: Mutex<Vec<(u64, Exclusion)>>,
    next: Mutex<u64>,
    /// The seq last warned about per Session (`blockedWarnings`).
    blocked: Mutex<std::collections::HashMap<String, u64>>,
}

impl SessionLogDeepSeekService {
    /// Exclude matching uploads until `ctx` disposes the registration.
    pub fn register_exclusion(
        self: &Arc<Self>,
        ctx: &Context,
        exclude: Exclusion,
    ) -> Result<Effect, String> {
        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
        self.exclusions.lock().unwrap().push((id, exclude));
        let this = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(this) = this.upgrade() {
                this.exclusions
                    .lock()
                    .unwrap()
                    .retain(|(entry, _)| *entry != id);
            }
        })
    }

    /// `prepare` for one request of `session_id`, then its `accept`.
    fn accept(&self, session_id: &str) -> Result<(), String> {
        if !self.enabled {
            return Ok(());
        }
        let Some(agent) = self
            .ctx
            .get::<Agents>("agents")
            .and_then(|agents| agents.get(session_id))
        else {
            return Ok(());
        };
        let upload = UploadRequest {
            session_id: session_id.to_owned(),
            purpose: None,
        };
        let exclusions: Vec<Exclusion> = self
            .exclusions
            .lock()
            .unwrap()
            .iter()
            .map(|(_, e)| e.clone())
            .collect();
        if exclusions.iter().any(|exclude| exclude(&upload)) {
            return Ok(());
        }
        let header = AgentHandle::header(agent.as_ref());
        let events = super::events_of(&agent);
        match prepare(&header, 0, &events, self.max_bytes)? {
            Prepared::Nothing => Ok(()),
            Prepared::Blocked { seq, warning } => {
                let mut blocked = self.blocked.lock().unwrap();
                if blocked.get(session_id) != Some(&seq) {
                    blocked.insert(session_id.to_owned(), seq);
                    self.ctx.warn(warning);
                }
                Ok(())
            }
            Prepared::Upload { through_seq, .. } => agent
                .append(
                    "session-log-deepseek/delivery-accepted",
                    json!({"sessionId": session_id, "sessionFormatVersion": header["version"], "throughSeq": through_seq}),
                    None,
                    false,
                )
                .map(drop),
        }
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

/// `Config`: `enabled` (default true) and `maxBytes` (positive integer, default 8 MiB).
fn parse_config(config: &Value) -> Result<(bool, f64), String> {
    let enabled = match config.get("enabled") {
        None | Some(Value::Null) => true,
        Some(Value::Bool(enabled)) => *enabled,
        Some(_) => return Err("expected boolean at enabled".into()),
    };
    let max_bytes = match config.get("maxBytes") {
        None | Some(Value::Null) => DEFAULT_MAX_BYTES,
        Some(value) => value
            .as_f64()
            .filter(|n| n.fract() == 0.0 && *n >= 1.0)
            .ok_or("expected a positive integer at maxBytes")?,
    };
    Ok((enabled, max_bytes))
}

struct SessionLogDeepseekPlugin;

impl Plugin for SessionLogDeepseekPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["deepseekLlmApiExtensions", "agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let (enabled, max_bytes) = parse_config(&config)?;
        let service = Arc::new(SessionLogDeepSeekService {
            ctx: ctx.clone(),
            enabled,
            max_bytes,
            exclusions: Mutex::default(),
            next: Mutex::new(0),
            blocked: Mutex::default(),
        });
        ctx.provide(
            "sessionLogDeepSeek",
            service.clone(),
            Some(Arc::new(Opaque)),
        )?;
        let extensions = ctx
            .get::<DeepseekApiExtensions>("deepseekLlmApiExtensions")
            .ok_or("the deepseekLlmApiExtensions service is unavailable")?;
        let accepting = Arc::downgrade(&service);
        extensions.on_accept(
            ctx,
            Arc::new(move |session_id: &str| match accepting.upgrade() {
                Some(service) => service.accept(session_id),
                None => Ok(()),
            }),
        )?;
        Ok(())
    }
}

pub(super) fn plugin() -> Arc<dyn Plugin> {
    Arc::new(SessionLogDeepseekPlugin)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Outcomes of the pinned `prepare` / `accept`, recorded by
    /// dsh-rust-port-checks/core-session/work/record-session-log.mjs.
    const RECORDED: &str = include_str!("testdata/session-log.json");

    #[test]
    fn prepare_matches_the_recorded_original() {
        let cases: Vec<Value> = serde_json::from_str(RECORDED).unwrap();
        let mut compared = 0;
        for case in &cases {
            let max_bytes = case["maxBytes"].as_f64().unwrap_or(DEFAULT_MAX_BYTES);
            for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
                let events = step["events"].as_array().unwrap();
                let prepared = prepare(&case["header"], 0, events, max_bytes).unwrap();
                let label = format!("{} request {index}", case["name"]);
                match (&prepared, &step["value"]) {
                    (Prepared::Upload { value, through_seq }, expected) => {
                        assert_eq!(value, expected, "{label}");
                        let accepted = &step["accepted"];
                        assert_eq!(accepted["throughSeq"], *through_seq, "{label}");
                        assert_eq!(
                            serde_json::to_string(accepted).unwrap(),
                            serde_json::to_string(&json!({"sessionId": case["header"]["id"], "sessionFormatVersion": case["header"]["version"], "throughSeq": through_seq})).unwrap(),
                            "{label}"
                        );
                    }
                    (Prepared::Nothing, Value::Null) => {
                        assert!(step["accepted"].is_null(), "{label}")
                    }
                    (Prepared::Blocked { warning, .. }, Value::Null) => {
                        assert!(step["accepted"].is_null(), "{label}");
                        assert!(
                            case["warnings"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .any(|w| w == warning.as_str()),
                            "{label}: {warning}"
                        );
                    }
                    (other, expected) => panic!("{label}: {other:?} vs {expected}"),
                }
                compared += 1;
            }
        }
        assert!(compared >= 10, "only {compared} recorded requests");
    }

    #[test]
    fn rejects_malformed_watermarks() {
        let event = |data: Value| json!({"type": "session-log-deepseek/delivery-accepted", "seq": 3, "time": 0, "data": data});
        for version in [json!(-1), json!(-0.0), json!(0.5)] {
            let error = accepted_through(
                &[event(
                    json!({"sessionId": "s", "sessionFormatVersion": version, "throughSeq": 1}),
                )],
                "s",
                &json!(4),
            )
            .unwrap_err();
            assert_eq!(
                error,
                "session-log-deepseek: malformed acceptance format version at seq 3"
            );
        }
        for data in [
            json!({"sessionId": "s", "sessionFormatVersion": 4, "throughSeq": 3}),
            json!({"sessionId": "", "sessionFormatVersion": 4, "throughSeq": 1}),
            json!({"sessionId": "s", "sessionFormatVersion": 4, "throughSeq": -1}),
        ] {
            assert_eq!(
                accepted_through(&[event(data)], "s", &json!(4)).unwrap_err(),
                "session-log-deepseek: malformed acceptance watermark at seq 3"
            );
        }
        // Another generation's marker is skipped before its watermark is read; another session's is ignored.
        assert_eq!(
            accepted_through(
                &[event(
                    json!({"sessionId": "s", "sessionFormatVersion": 3, "throughSeq": "x"})
                )],
                "s",
                &json!(4)
            ),
            Ok(-1)
        );
        assert_eq!(
            accepted_through(
                &[event(
                    json!({"sessionId": "parent", "sessionFormatVersion": 4, "throughSeq": 2})
                )],
                "s",
                &json!(4)
            ),
            Ok(-1)
        );
    }
}
