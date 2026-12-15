//! Session fork boundary selection and deterministic repair of the child's open tail.
use crate::{
    scalar_declarations::port_repair_e5f2cc721e24::{C_TOOL_NOT_STARTED, C_TOOL_OUTCOME_UNKNOWN},
    session_files::{format_count, Header, SessionReader, CURRENT},
    session_history::Fields,
    sqlite_sessions::{ForkSource, LiveSqliteSessions},
    wire::{MaybeMissing, WireText},
    wire_records::port_types_bff8ad47a5fd::{T_SessionForkRequest, T_SessionForkValue},
    workspaces::{attach_forked_session, fork_workspace, WorkspaceFile},
};
use indexmap::IndexMap;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

fn field<T: DeserializeOwned>(row: &Fields, key: &str) -> Result<T, String> {
    serde_json::from_str(
        row.get(key)
            .ok_or_else(|| format!("Session event missing {key}"))?
            .get(),
    )
    .map_err(|error| error.to_string())
}

fn number(row: &Fields, key: &str) -> Result<u64, String> {
    format_count(field(row, key)?).ok_or_else(|| format!("Session event {key} is invalid"))
}

fn kind(row: &Fields) -> Result<String, String> {
    let units: WireText = field(row, "type")?;
    Ok(String::from_utf16_lossy(&units.0))
}

fn is_append(row: &Fields) -> bool {
    field::<String>(row, "surfaceOp").is_ok_and(|operation| operation == "append")
}

struct PendingCall {
    turn: u64,
    step: u64,
    call_seq: Option<usize>,
}

#[derive(Default)]
struct OpenTail {
    turn: Option<u64>,
    step: Option<u64>,
    calls: IndexMap<WireText, PendingCall>,
}

impl OpenTail {
    fn observe(&mut self, row: &Fields, seq: usize) -> Result<(), String> {
        match kind(row)?.as_str() {
            "turn/start" => {
                self.turn = Some(number(&field(row, "data")?, "turn")?);
                self.step = None;
                self.calls.clear();
            }
            "turn/end" => {
                self.turn = None;
                self.step = None;
                self.calls.clear();
            }
            "step/start" => self.step = Some(number(&field(row, "data")?, "step")?),
            "step/end" => {
                self.step = None;
                self.calls.clear();
            }
            "assistant/message" => {
                let data: Fields = field(row, "data")?;
                let message = field(&data, "message")?;
                let blocks: Vec<Fields> = field(&message, "content")?;
                for block in blocks {
                    if kind(&block)? == "tool-call" {
                        self.calls.insert(
                            field(&block, "id")?,
                            PendingCall {
                                turn: number(&data, "turn")?,
                                step: number(&data, "step")?,
                                call_seq: None,
                            },
                        );
                    }
                }
            }
            "tool/call" => {
                let data = field(row, "data")?;
                if let Some(call) = self.calls.get_mut(&field::<WireText>(&data, "callId")?) {
                    call.call_seq = Some(seq);
                }
            }
            "tool/result" if is_append(row) => {
                let data: Fields = field(row, "data")?;
                let message: Fields = field(&data, "message")?;
                let source = field(&message, "source")?;
                let id = field::<WireText>(&source, "callId")?;
                if let Some(call) = self.calls.get(&id) {
                    if call.turn == number(&data, "turn")? && call.step == number(&data, "step")? {
                        self.calls.shift_remove(&id);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn finish(
        mut self,
        output: &mut Vec<String>,
        base: usize,
        time: f64,
        cause: CloseCause,
    ) -> Result<(), String> {
        let Some(turn) = self.turn else {
            return Ok(());
        };
        self.finish_tools(output, base, time, cause)?;
        if let Some(step) = self.step {
            push_at(
                output,
                base,
                "step/end",
                time,
                json!({"turn":turn,"step":step}),
                None,
                None,
            )?;
        }
        push_at(
            output,
            base,
            "turn/end",
            time,
            json!({"turn":turn,"reason":{"kind":cause.kind()}}),
            None,
            None,
        )
    }

    fn finish_tools(
        &mut self,
        output: &mut Vec<String>,
        base: usize,
        time: f64,
        cause: CloseCause,
    ) -> Result<(), String> {
        for (id, call) in std::mem::take(&mut self.calls) {
            let seq = base + output.len();
            let mut message_id = WireText::from(cause.kind());
            message_id.0.extend("-tool-result-".encode_utf16());
            message_id.0.extend_from_slice(&id.0);
            message_id.0.extend(format!("-{seq}").encode_utf16());
            let started = call.call_seq.is_some();
            let (name, code) = if started {
                ("ToolOutcomeUnknownError", C_TOOL_OUTCOME_UNKNOWN)
            } else {
                ("ToolNotStartedError", C_TOOL_NOT_STARTED)
            };
            let text = cause.tool_text(started);
            let result = ToolResult {
                turn: call.turn,
                step: call.step,
                message: ToolMessage {
                    id: message_id,
                    role: "tool",
                    tool_call_id: &id,
                    is_error: true,
                    source: ToolSource {
                        kind: "tool",
                        call_id: &id,
                    },
                    content: [Text { kind: "text", text }],
                },
                error: ToolFailure {
                    name,
                    code: WireText(code.to_vec()),
                },
            };
            push_at(
                output,
                base,
                "tool/result",
                time,
                result,
                Some("append"),
                call.call_seq.map(|seq| [seq]),
            )?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum CloseCause {
    Forked,
    Interrupted,
}

impl CloseCause {
    fn kind(self) -> &'static str {
        match self {
            Self::Forked => "forked",
            Self::Interrupted => "interrupted",
        }
    }

    fn tool_text(self, started: bool) -> &'static str {
        match (self, started) {
            (Self::Forked, true) => "The history inherited by this branch records this tool call starting but does not include its result. The parent session may have completed it after the fork point. Decide whether to retry from the tool semantics: retry only if the operation is read-only or idempotent; if it may have side effects, first verify external state or ask the user. Do not retry blindly.",
            (Self::Forked, false) => "The history inherited by this branch has no record of this tool call starting. The parent session may have executed it after the fork point. Decide whether to retry from the tool semantics: retry only if the operation is read-only or idempotent; if it may have side effects, first verify external state or ask the user. Do not retry blindly.",
            (Self::Interrupted, true) => "The tool call was interrupted after it was recorded, but no result was durably recorded. Its outcome is unknown. Decide whether to retry from the tool semantics: retry only if the operation is read-only or idempotent; if it may have side effects, first verify external state or ask the user. Do not retry blindly.",
            (Self::Interrupted, false) => "The tool call was interrupted before the Harness recorded it as started. Retry it if it is still needed.",
        }
    }
}

#[derive(Serialize)]
struct ToolResult<'a> {
    turn: u64,
    step: u64,
    message: ToolMessage<'a>,
    error: ToolFailure,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ToolMessage<'a> {
    id: WireText,
    role: &'static str,
    tool_call_id: &'a WireText,
    is_error: bool,
    source: ToolSource<'a>,
    content: [Text; 1],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ToolSource<'a> {
    kind: &'static str,
    call_id: &'a WireText,
}

#[derive(Serialize)]
struct Text {
    #[serde(rename = "type")]
    kind: &'static str,
    text: &'static str,
}

#[derive(Serialize)]
struct ToolFailure {
    name: &'static str,
    code: WireText,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Event<T> {
    #[serde(rename = "type")]
    kind: &'static str,
    seq: usize,
    time: f64,
    data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    surface_op: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_event_seqs: Option<[usize; 1]>,
}

fn push_at(
    seed: &mut Vec<String>,
    base: usize,
    kind: &'static str,
    time: f64,
    data: impl Serialize,
    surface_op: Option<&'static str>,
    source_event_seqs: Option<[usize; 1]>,
) -> Result<(), String> {
    let event = Event {
        kind,
        seq: base + seed.len(),
        time,
        data,
        surface_op,
        source_event_seqs,
    };
    seed.push(serde_json::to_string(&event).map_err(|error| error.to_string())?);
    Ok(())
}

pub(crate) fn latest_completed_boundary(events: &[String]) -> Result<Option<usize>, String> {
    let mut boundary = None;
    let mut extend = false;
    for (seq, raw) in events.iter().enumerate() {
        let row: Fields = serde_json::from_str(raw).map_err(|error| error.to_string())?;
        match kind(&row)?.as_str() {
            "turn/end" => {
                boundary = Some(seq);
                extend = true;
            }
            "turn/start" | "agent/inbox/spliced" => extend = false,
            "user/message" if is_append(&row) => {
                extend = false;
            }
            _ if extend => boundary = Some(seq),
            _ => {}
        }
    }
    Ok(boundary)
}

pub(crate) fn build_seed(events: &[String], boundary: usize) -> Result<Vec<String>, String> {
    let prefix = events
        .get(..=boundary)
        .ok_or("Session fork boundary does not exist")?;
    let (tail, time) = scan_open_tail(prefix)?;
    let mut seed = prefix.to_vec();
    push_at(
        &mut seed,
        0,
        "session/end-seed",
        time,
        serde_json::json!({"inherited":true}),
        None,
        None,
    )?;
    tail.finish(&mut seed, 0, time, CloseCause::Forked)?;
    Ok(seed)
}

fn scan_open_tail(prefix: &[String]) -> Result<(OpenTail, f64), String> {
    let mut tail = OpenTail::default();
    let mut time = 0.0;
    for (seq, raw) in prefix.iter().enumerate() {
        let row: Fields = serde_json::from_str(raw).map_err(|error| error.to_string())?;
        if number(&row, "seq")? != seq as u64 {
            return Err("Session fork prefix is not contiguous".into());
        }
        tail.observe(&row, seq)?;
        time = field(&row, "time")?;
    }
    Ok((tail, time))
}

pub(crate) fn interrupted_turn_closers(events: &[String]) -> Result<Vec<String>, String> {
    let (tail, time) = scan_open_tail(events)?;
    let mut output = Vec::new();
    tail.finish(&mut output, events.len(), time, CloseCause::Interrupted)?;
    Ok(output)
}

pub(crate) fn interrupted_tool_results(events: &[String]) -> Result<Vec<String>, String> {
    let (mut tail, time) = scan_open_tail(events)?;
    let mut output = Vec::new();
    tail.finish_tools(&mut output, events.len(), time, CloseCause::Interrupted)?;
    Ok(output)
}

#[derive(Debug)]
pub struct ForkFailure {
    pub code: &'static str,
    pub message: String,
    pub details: Value,
}

impl ForkFailure {
    fn new(code: &'static str, message: impl Into<String>, details: Value) -> Self {
        Self {
            code,
            message: message.into(),
            details,
        }
    }

    fn io(message: impl Into<String>) -> Self {
        Self::new("gateway/internal", message, json!({}))
    }
}

pub async fn fork_session(
    request: T_SessionForkRequest,
    store: Arc<dyn SessionReader>,
    writers: Arc<LiveSqliteSessions>,
    workspaces: Option<WorkspaceFile>,
) -> Result<T_SessionForkValue, ForkFailure> {
    let at = match request.f_atSeq {
        MaybeMissing::Missing => None,
        MaybeMissing::Present(seq) => Some(
            format_count(seq.get())
                .and_then(|value| usize::try_from(value).ok())
                .ok_or_else(|| {
                    ForkFailure::new(
                        "gateway/bad-request",
                        "atSeq must be a non-negative safe integer",
                        json!({}),
                    )
                })?,
        ),
    };
    let source_id = request.f_sessionId.value().clone();
    let source_text = String::from_utf16_lossy(&source_id.0);
    let side = !request.f_origin.is_missing();
    let live = if let Some(binding) = writers.bound(&source_id) {
        let snapshot = binding.logical_events().map_err(|error| {
            ForkFailure::io(format!(
                "fork source unavailable for session \"{source_text}\": {error}"
            ))
        })?;
        binding.flush(None).await.map_err(ForkFailure::io)?;
        Some(snapshot)
    } else {
        None
    };
    let prepared = tokio::task::spawn_blocking({
        let workspaces = workspaces.clone();
        move || {
            let source_error = |error| ForkFailure::io(format!("fork source unavailable for session \"{source_text}\": {error}"));
            let (parent, _) = store.workspace_file_session(&source_id, false).map_err(source_error)?
                .ok_or_else(|| ForkFailure::new(
                    "session/not-found", format!("session \"{source_text}\" not found"), json!({"sessionId": source_text}),
                ))?;
            if parent.stored_version != CURRENT {
                return Err(ForkFailure::new(
                    "session/migration-required", "Open the source Session to complete migration before forking",
                    json!({"sessionId":source_text}),
                ));
            }
            if side && parent.origin.as_deref() == Some("subagent") {
                return Err(ForkFailure::new(
                    "gateway/bad-request", "a subagent Session cannot be the source of a side conversation", json!({}),
                ));
            }
            let events = match live {
                Some(events) => events,
                None => {
                    let history = store.read_history(&parent).map_err(source_error)?;
                    history.stored_prefix(history.event_count()).map_err(source_error)?
                }
            };
            let boundary = match at {
                Some(value) => Some(value),
                None => latest_completed_boundary(&events).map_err(source_error)?,
            };
            let boundary = boundary.filter(|&boundary| boundary < events.len()).ok_or_else(|| {
                let message = match at {
                    Some(index) => {
                        let last = events.len().checked_sub(1).map_or_else(|| "none".into(), |last| last.to_string());
                        format!("event {index} does not exist in session \"{source_text}\" (last seq: {last})")
                    }
                    None => format!("session \"{source_text}\" has no completed turn to fork from"),
                };
                ForkFailure::new("session/fork-unavailable", message, json!({"sessionId":source_text}))
            })?;
            let seed = build_seed(&events, boundary).map_err(source_error)?;
            let workspace = workspaces.as_ref().map(|file| fork_workspace(file, &parent, store.as_ref()))
                .transpose().map_err(|error| ForkFailure::io(
                    format!("failed to resolve fork workspace for session \"{source_text}\": {error}")
                ))?.flatten();
            let id = format!("session-{}", Uuid::new_v4());
            let child = Header {
                id: WireText::from(id.as_str()),
                version: CURRENT,
                stored_version: CURRENT,
                created_at: chrono::Utc::now().timestamp_millis().try_into()
                    .map_err(|_| ForkFailure::io("Session fork clock is negative"))?,
                cwd: parent.cwd,
                // Only a side conversation records durable lineage at this endpoint.
                parent: side.then_some(parent.id),
                seeded: true,
                origin: side.then(|| "side".into()),
                delegation_depth: 0,
                agent_preset: parent.agent_preset,
            };
            let inherited = boundary as u64 + 1;
            Ok::<_, ForkFailure>((id, child, inherited, seed, workspace, source_id, source_text))
        }
    }).await.map_err(|error| ForkFailure::io(error.to_string()))??;
    // The live writer table is host state: the fork binds its writer here, on
    // the calling (host) task, as `create` and `open` do (thread policy).
    let (id, child, inherited, seed, workspace, source_id, source_text) = prepared;
    let writer = writers.fork(&child, Some(inherited), ForkSource {
        session_id: &source_id,
        end_seq: inherited,
        events: &seed,
    }).map_err(|error| ForkFailure::io(
        format!("failed to fork session \"{source_text}\": {error}"),
    ))?.ok_or_else(|| ForkFailure::new(
        "gateway/service-unavailable", "Active Session storage cannot materialize a fork", json!({"endpoint":"session/fork"}),
    ))?;
    if let Err(error) = writers.dispose(&writer).await {
        eprintln!("Forked Session storage handle cleanup failed: {error}");
    }
    if let (Some(file), Some(workspace)) = (workspaces, workspace) {
        let workspace_id = workspace.clone();
        let child = child.clone();
        let attached =
            tokio::task::spawn_blocking(move || attach_forked_session(&file, &workspace, &child))
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| result);
        if let Err(error) = attached {
            return Err(ForkFailure::new(
                "session/workspace-attach-failed",
                format!("session \"{id}\" was forked but could not attach to workspace \"{workspace_id}\": {error}"),
                json!({"sessionId":id,"workspaceId":workspace_id}),
            ));
        }
    }
    Ok(T_SessionForkValue {
        f_sessionId: child.id.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        session_files::{Encoding, SessionStore},
        workspaces::{attach_session_at, create, list, path_units},
    };

    fn event(kind: &str, seq: usize, data: Value) -> String {
        json!({"type":kind,"seq":seq,"time":100 + seq,"data":data}).to_string()
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Session fork behavior is verified on Windows")]
    fn distinguishes_unstarted_and_unacknowledged_tools_in_the_forked_tail() {
        let mut message: Value = serde_json::from_str(&event("assistant/message", 2, json!({
            "turn":1,"step":1,"stream":[],
            "message":{"id":"assistant","role":"assistant","source":{"kind":"model","provider":"fixture","model":"fixture"},
                "content":[{"type":"tool-call","id":"started"},{"type":"tool-call","id":"unstarted"}]},
        }))).unwrap();
        message["surfaceOp"] = json!("append");
        let events = [
            event("turn/start", 0, json!({"turn":1})),
            event("step/start", 1, json!({"turn":1,"step":1})),
            message.to_string(),
            event(
                "tool/call",
                3,
                json!({"turn":1,"step":1,"callId":"started"}),
            ),
        ];
        assert_eq!(latest_completed_boundary(&events).unwrap(), None);
        let seed = build_seed(&events, 3).unwrap();
        assert_eq!(&seed[..4], &events);
        let item = |idx: usize| serde_json::from_str::<Value>(&seed[idx]).unwrap();
        assert_eq!(item(4)["type"], "session/end-seed");
        assert_eq!(item(4)["data"]["inherited"], true);
        assert_eq!(item(5)["data"]["error"]["code"], "TOOL_OUTCOME_UNKNOWN");
        assert_eq!(item(5)["sourceEventSeqs"], json!([3]));
        assert_eq!(item(6)["data"]["error"]["code"], "TOOL_NOT_STARTED");
        assert!(item(6).get("sourceEventSeqs").is_none());
        assert_eq!(item(7)["type"], "step/end");
        assert_eq!(item(8)["data"]["reason"]["kind"], "forked");
        assert_eq!(item(8)["time"], 103.0);
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "Session fork behavior is verified on Windows")]
    async fn owner_fork_uses_the_live_cut_and_attaches_the_persisted_child() {
        let root = tempfile::tempdir().unwrap();
        let store: Arc<dyn SessionReader> = Arc::new(SessionStore {
            root: root.path().join("sessions"),
            encoding: Encoding::Plain,
            cache: None,
        });
        let cwd = WireText(path_units(root.path()).unwrap());
        let header = Header {
            id: WireText::from("fork-parent"),
            version: CURRENT,
            stored_version: CURRENT,
            created_at: 1,
            cwd: Some(cwd.clone()),
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let file = WorkspaceFile::Json(root.path().join("workspace.json"));
        create(&file, &cwd.0).unwrap();
        let writers = Arc::new(LiveSqliteSessions::new(store.clone()));
        let parent = writers.create(&header, None).unwrap().unwrap();
        parent
            .publish(vec![
                event("turn/start", 0, json!({"turn":1})),
                event("step/start", 1, json!({"turn":1,"step":1})),
            ])
            .unwrap();
        attach_session_at(&file, &cwd, Some(&cwd), &header.id).unwrap();
        let request =
            serde_json::from_value(json!({"sessionId":"fork-parent","atSeq":1,"origin":"side"}))
                .unwrap();
        let child = fork_session(request, store.clone(), writers.clone(), Some(file.clone()))
            .await
            .unwrap();
        let (child, _) = store
            .workspace_file_session(child.f_sessionId.value(), false)
            .unwrap()
            .unwrap();
        assert_eq!(child.origin.as_deref(), Some("side"));
        assert_eq!(child.parent.as_ref(), Some(&header.id));
        let loaded = store.read_history(&child).unwrap();
        let page = serde_json::to_value(loaded.page(&Default::default()).unwrap()).unwrap();
        assert_eq!(page["records"][2]["event"]["type"], "session/end-seed");
        assert_eq!(page["records"][3]["event"]["type"], "step/end");
        assert_eq!(
            page["records"][4]["event"]["data"]["reason"]["kind"],
            "forked"
        );
        assert_eq!(store.read_history(&header).unwrap().event_count(), 2);
        assert_eq!(list(&file).unwrap()[0].session_ids, [child.id, header.id]);
        writers.close().await.unwrap();
    }
}
