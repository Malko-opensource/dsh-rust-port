//! One Session's transcript (toolkit-free): folds the Host's `session/follow`
//! frames — the snapshot, durable events and assistant-stream frames — into
//! the rows the conversation renders, as the original client's conversation
//! nodes do (packages/client/ui-chat/src/client/conversation-nodes and
//! chat-snapshot-builder: user, assistant text, reasoning, tool call,
//! turn error / max tokens / stopped).
//!
//! - User rows are owner messages (`user/message` with `source.kind:
//!   "user"`); runtime context, system prompts and injected notices stay
//!   hidden. A sent prompt shows at once as an echo and retires when its
//!   durable message (same `rpcId`) arrives.
//! - Assistant blocks come from `assistant/message`; while an attempt
//!   streams, its blocks come from the assistant-stream frames (and the
//!   baseline's active attempt) and are replaced by the durable message of
//!   the same turn and step.
//! - A tool call is preparing while its block streams, running once the
//!   message commits or `tool/call` dispatches it, done at `tool/result`;
//!   `approval/asked` without `approval/decided` marks it as waiting.
//!
//! Not in this slice: process groups (work-detail folding), turn tails and
//! usage, history paging (`hasMore` pages), compaction rows, attachments
//! (images and files show as a placeholder), message actions.
use crate::model::tool_card::Phase as ToolPhase;
use serde_json::Value;
use std::collections::HashMap;

/// One durable or live assistant block.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Text(String),
    Reasoning(String),
    /// A tool call by id (its state is in [`Transcript::tool`]).
    Tool(String),
}

#[derive(Clone, Debug, PartialEq)]
enum Node {
    User { seq: i64, text: String },
    Assistant { seq: i64, turn: u64, step: u64, blocks: Vec<Block> },
    TurnEnd { seq: i64, notice: Notice },
}

/// A turn that did not complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    Failed(String),
    MaxTokens,
    Stopped,
}

impl Notice {
    /// `en` copy (ui-chat locale.ts).
    pub fn text(&self) -> String {
        match self {
            Notice::Failed(message) if message.is_empty() => "This turn failed".into(),
            Notice::Failed(message) => format!("This turn failed: {message}"),
            Notice::MaxTokens => "Output token limit reached".into(),
            Notice::Stopped => "Stopped".into(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolState {
    pub name: String,
    /// Complete argument text once the call committed.
    pub args_raw: Option<String>,
    /// The streamed argument text before it committed.
    pub partial: String,
    pub dispatched: bool,
    pub result: Option<ToolResult>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolResult {
    pub content: Vec<Value>,
    pub is_error: bool,
    pub error: Option<Value>,
    pub meta: Option<Value>,
}

impl ToolState {
    pub fn phase(&self) -> ToolPhase {
        match (&self.result, &self.args_raw) {
            (Some(result), args) => ToolPhase::Done {
                args_raw: args.clone(),
                content: result.content.clone(),
                is_error: result.is_error,
                error: result.error.clone(),
                meta: result.meta.clone(),
            },
            (None, Some(args)) => ToolPhase::Running { args_raw: args.clone() },
            (None, None) => ToolPhase::Preparing { partial: self.partial.clone() },
        }
    }
}

/// A block of the streaming attempt, by chunk index.
#[derive(Clone, Debug, Default)]
struct LiveBlock {
    index: i64,
    kind: String,
    text: String,
    tool_id: Option<String>,
}

#[derive(Clone, Debug, Default)]
struct Live {
    attempt_id: String,
    turn: u64,
    step: u64,
    blocks: Vec<LiveBlock>,
}

/// A sent prompt shown before its durable message (the submission echo).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Echo {
    pub request_id: String,
    pub text: String,
}

/// One rendered row, with a key stable across updates.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    User { key: String, text: String, pending: bool },
    Text { key: String, markdown: String, streaming: bool },
    Reasoning { key: String, text: String, running: bool },
    Tool { key: String, call_id: String },
    Notice { key: String, notice: Notice },
    /// The turn runs and nothing streams yet.
    Working { key: String },
}

impl Row {
    pub fn key(&self) -> &str {
        match self {
            Row::User { key, .. }
            | Row::Text { key, .. }
            | Row::Reasoning { key, .. }
            | Row::Tool { key, .. }
            | Row::Notice { key, .. }
            | Row::Working { key } => key,
        }
    }
}

/// The model selection projection (`modelSelection`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelSelection {
    pub provider: Option<String>,
    pub model: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Transcript {
    pub session_id: String,
    pub cwd: Option<String>,
    nodes: Vec<Node>,
    tools: HashMap<String, ToolState>,
    awaiting_approval: HashMap<String, String>,
    live: Option<Live>,
    echoes: Vec<Echo>,
    pub running: bool,
    /// The snapshot arrived (the conversation is live).
    pub opened: bool,
    /// Earlier history exists before the window (not paged in this slice).
    pub has_more: bool,
    pub model: ModelSelection,
    cursor: i64,
    /// Bumped on every visible change.
    pub revision: u64,
}

fn text_of(content: &Value) -> String {
    match content {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .map(|part| match part["type"].as_str() {
                Some("text") => part["text"].as_str().unwrap_or("").to_owned(),
                Some("image") => "[image]".into(),
                Some("file") => format!("[file: {}]", part["name"].as_str().or(part["path"].as_str()).unwrap_or("")),
                _ => String::new(),
            })
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

fn arguments_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

impl Transcript {
    pub fn new(session_id: impl Into<String>) -> Self {
        Transcript { session_id: session_id.into(), cursor: -1, ..Default::default() }
    }

    pub fn tool(&self, call_id: &str) -> Option<&ToolState> {
        self.tools.get(call_id)
    }

    /// Whether a call waits for an approval (asked, not decided).
    pub fn awaiting_approval(&self, call_id: &str) -> bool {
        self.awaiting_approval.values().any(|id| id == call_id)
    }

    pub fn echoes(&self) -> &[Echo] {
        &self.echoes
    }

    /// Show a prompt the composer just sent.
    pub fn echo(&mut self, request_id: &str, text: &str) {
        self.echoes.push(Echo { request_id: request_id.into(), text: text.into() });
        self.revision += 1;
    }

    /// A prompt the Host refused: its echo leaves.
    pub fn retire_echo(&mut self, request_id: &str) {
        let before = self.echoes.len();
        self.echoes.retain(|echo| echo.request_id != request_id);
        if self.echoes.len() != before {
            self.revision += 1;
        }
    }

    /// Apply one `session/follow` frame. `Ok(true)` when something visible changed.
    pub fn apply(&mut self, frame: &str) -> Result<bool, String> {
        let frame: Value = serde_json::from_str(frame).map_err(|error| format!("unreadable follow frame: {error}"))?;
        let before = self.revision;
        match frame["type"].as_str() {
            Some("snapshot") => self.snapshot(&frame)?,
            Some("event") => self.event(&frame["event"]),
            Some("assistant-stream") => self.stream(&frame["frame"]),
            _ => {}
        }
        Ok(self.revision != before)
    }

    fn snapshot(&mut self, frame: &Value) -> Result<(), String> {
        let echoes = std::mem::take(&mut self.echoes);
        *self = Transcript::new(self.session_id.clone());
        self.echoes = echoes;
        self.opened = true;
        self.cwd = frame["header"]["cwd"].as_str().map(str::to_owned);
        self.has_more = frame["hasMore"].as_bool().unwrap_or(false);
        self.projections(&frame["projections"]["values"]);
        for record in frame["records"].as_array().into_iter().flatten() {
            if record["type"] == "event" {
                self.event(&record["event"]);
            }
        }
        if let Some(active) = frame["assistantStream"].get("activeAttempt") {
            self.live_baseline(active);
        }
        self.revision += 1;
        Ok(())
    }

    fn projections(&mut self, values: &Value) {
        let selection = &values["modelSelection"];
        let chosen = if selection["next"].is_object() { &selection["next"] } else { &selection["lastUsed"] };
        self.model = ModelSelection {
            provider: chosen["provider"].as_str().map(str::to_owned),
            model: chosen["model"].as_str().map(str::to_owned),
        };
    }

    fn event(&mut self, event: &Value) {
        let seq = event["seq"].as_i64().unwrap_or(self.cursor + 1);
        if seq <= self.cursor {
            return;
        }
        self.cursor = seq;
        let data = &event["data"];
        match event["type"].as_str().unwrap_or("") {
            "user/message" => {
                let source = &data["source"];
                if source["kind"] != "user" {
                    return;
                }
                if let Some(rpc) = source["rpcId"].as_str() {
                    self.echoes.retain(|echo| echo.request_id != rpc);
                }
                self.nodes.push(Node::User { seq, text: text_of(&data["content"]) });
            }
            "assistant/message" => {
                let turn = data["turn"].as_u64().unwrap_or(0);
                let step = data["step"].as_u64().unwrap_or(0);
                let mut blocks = Vec::new();
                for block in data["message"]["content"].as_array().into_iter().flatten() {
                    match block["type"].as_str() {
                        Some("text") => blocks.push(Block::Text(block["text"].as_str().unwrap_or("").to_owned())),
                        Some("reasoning") => blocks.push(Block::Reasoning(block["text"].as_str().unwrap_or("").to_owned())),
                        Some("tool-call") => {
                            let id = block["id"].as_str().unwrap_or("").to_owned();
                            let tool = self.tools.entry(id.clone()).or_default();
                            tool.name = block["name"].as_str().unwrap_or("").to_owned();
                            tool.args_raw = Some(arguments_text(&block["arguments"]));
                            blocks.push(Block::Tool(id));
                        }
                        _ => {}
                    }
                }
                if self.live.as_ref().is_some_and(|live| live.turn == turn && live.step == step) {
                    self.live = None;
                }
                self.nodes.push(Node::Assistant { seq, turn, step, blocks });
            }
            "tool/call" => {
                let id = data["callId"].as_str().unwrap_or("").to_owned();
                let tool = self.tools.entry(id).or_default();
                tool.name = data["name"].as_str().unwrap_or(&tool.name).to_owned();
                if tool.args_raw.is_none() {
                    tool.args_raw = Some(arguments_text(&data["arguments"]));
                }
                tool.dispatched = true;
            }
            "tool/result" => {
                let message = &data["message"];
                let id = message["toolCallId"].as_str().or(data["callId"].as_str()).unwrap_or("").to_owned();
                let tool = self.tools.entry(id).or_default();
                tool.result = Some(ToolResult {
                    content: message["content"].as_array().cloned().unwrap_or_default(),
                    is_error: message["isError"].as_bool().unwrap_or(false),
                    error: data.get("error").filter(|error| !error.is_null()).cloned(),
                    meta: data.get("meta").or(message.get("meta")).filter(|meta| !meta.is_null()).cloned(),
                });
            }
            "approval/asked" => {
                if let (Some(id), Some(call)) = (data["id"].as_str(), data["callId"].as_str()) {
                    self.awaiting_approval.insert(id.to_owned(), call.to_owned());
                }
            }
            "approval/decided" => {
                if let Some(id) = data["id"].as_str() {
                    self.awaiting_approval.remove(id);
                }
            }
            "turn/start" => self.running = true,
            "turn/end" => {
                self.running = false;
                self.live = None;
                self.awaiting_approval.clear();
                let reason = &data["reason"];
                let notice = match reason["kind"].as_str() {
                    Some("error") => {
                        let error = &reason["error"];
                        Some(Notice::Failed(error["message"].as_str().or(error.as_str()).unwrap_or("").to_owned()))
                    }
                    Some("max-tokens") => Some(Notice::MaxTokens),
                    Some("aborted") => Some(Notice::Stopped),
                    _ => None,
                };
                if let Some(notice) = notice {
                    self.nodes.push(Node::TurnEnd { seq, notice });
                }
            }
            _ => return,
        }
        self.revision += 1;
    }

    fn stream(&mut self, frame: &Value) {
        let attempt = frame["attemptId"].as_str().unwrap_or("");
        match frame["type"].as_str() {
            Some("start") => {
                self.live = Some(Live {
                    attempt_id: attempt.to_owned(),
                    turn: frame["turn"].as_u64().unwrap_or(0),
                    step: frame["step"].as_u64().unwrap_or(0),
                    blocks: Vec::new(),
                });
            }
            Some("chunk") => {
                if !self.live.as_ref().is_some_and(|live| live.attempt_id == attempt) {
                    return;
                }
                self.chunk(&frame["chunk"]);
            }
            Some("end") => {
                if self.live.as_ref().is_some_and(|live| live.attempt_id == attempt) {
                    self.live = None;
                } else {
                    return;
                }
            }
            _ => return,
        }
        self.revision += 1;
    }

    fn live_baseline(&mut self, active: &Value) {
        self.live = Some(Live {
            attempt_id: active["attemptId"].as_str().unwrap_or("").to_owned(),
            turn: active["turn"].as_u64().unwrap_or(0),
            step: active["step"].as_u64().unwrap_or(0),
            blocks: Vec::new(),
        });
        // The compact stream record (session_history `Fields`).
        for record in active["stream"].as_array().into_iter().flatten() {
            match record["type"].as_str() {
                Some("chunk") => self.chunk(&record["chunk"]),
                Some(kind @ ("text-chunks" | "reasoning-chunks")) => {
                    let delta = if kind == "text-chunks" { "text-delta" } else { "reasoning-delta" };
                    for text in record["texts"].as_array().into_iter().flatten() {
                        self.chunk(&serde_json::json!({"type": delta, "index": record["index"], "text": text}));
                    }
                }
                Some("tool-call-chunks") => {
                    for args in record["args"].as_array().into_iter().flatten() {
                        self.chunk(&serde_json::json!({
                            "type": "tool-call-delta", "index": record["index"], "id": record["id"],
                            "name": record["name"], "argumentsDelta": args,
                        }));
                    }
                }
                _ => {}
            }
        }
    }

    fn chunk(&mut self, chunk: &Value) {
        let Some(live) = self.live.as_mut() else { return };
        let index = chunk["index"].as_i64().unwrap_or(0);
        let ensure = |live: &mut Live, kind: &str| -> usize {
            match live.blocks.iter().position(|block| block.index == index) {
                Some(at) => at,
                None => {
                    live.blocks.push(LiveBlock { index, kind: kind.to_owned(), ..Default::default() });
                    live.blocks.len() - 1
                }
            }
        };
        match chunk["type"].as_str().unwrap_or("") {
            "block-start" => {
                ensure(live, chunk["blockType"].as_str().unwrap_or(""));
            }
            kind @ ("text-delta" | "reasoning-delta") => {
                let at = ensure(live, if kind == "text-delta" { "text" } else { "reasoning" });
                live.blocks[at].text.push_str(chunk["text"].as_str().unwrap_or(""));
            }
            "tool-call-delta" => {
                let at = ensure(live, "tool-call");
                let id = chunk["id"].as_str().map(str::to_owned).unwrap_or_else(|| format!("call-{index}"));
                live.blocks[at].tool_id = Some(id.clone());
                let tool = self.tools.entry(id).or_default();
                if let Some(name) = chunk["name"].as_str().filter(|name| !name.is_empty()) {
                    tool.name = name.to_owned();
                }
                tool.partial.push_str(chunk["argumentsDelta"].as_str().unwrap_or(""));
            }
            "block-end" => {
                let block = &chunk["block"];
                let at = ensure(live, block["type"].as_str().unwrap_or(""));
                match block["type"].as_str() {
                    Some("text") | Some("reasoning") => live.blocks[at].text = block["text"].as_str().unwrap_or("").to_owned(),
                    Some("tool-call") => {
                        let id = block["id"].as_str().unwrap_or("").to_owned();
                        live.blocks[at].tool_id = Some(id.clone());
                        let tool = self.tools.entry(id).or_default();
                        tool.name = block["name"].as_str().unwrap_or(&tool.name).to_owned();
                        tool.partial = arguments_text(&block["arguments"]);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// The rows to render, in order.
    pub fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        let assistant = |rows: &mut Vec<Row>, prefix: String, blocks: &[Block], streaming: bool| {
            let last = blocks.len().saturating_sub(1);
            for (at, block) in blocks.iter().enumerate() {
                let key = format!("{prefix}:{at}");
                let tail = streaming && at == last;
                match block {
                    Block::Text(text) if !text.trim().is_empty() || tail => {
                        rows.push(Row::Text { key, markdown: text.clone(), streaming: tail })
                    }
                    Block::Text(_) => {}
                    Block::Reasoning(text) => {
                        if !reasoning_text(text).trim().is_empty() || tail {
                            rows.push(Row::Reasoning { key, text: text.clone(), running: tail });
                        }
                    }
                    Block::Tool(id) => rows.push(Row::Tool { key: format!("tool:{id}"), call_id: id.clone() }),
                }
            }
        };
        for node in &self.nodes {
            match node {
                Node::User { seq, text } => rows.push(Row::User { key: format!("user:{seq}"), text: text.clone(), pending: false }),
                Node::Assistant { turn, step, blocks, seq } => assistant(&mut rows, format!("assistant:{turn}:{step}:{seq}"), blocks, false),
                Node::TurnEnd { seq, notice } => rows.push(Row::Notice { key: format!("end:{seq}"), notice: notice.clone() }),
            }
        }
        let mut streaming = false;
        if let Some(live) = &self.live {
            let blocks: Vec<Block> = live
                .blocks
                .iter()
                .map(|block| match block.kind.as_str() {
                    "reasoning" => Block::Reasoning(block.text.clone()),
                    "tool-call" => Block::Tool(block.tool_id.clone().unwrap_or_else(|| format!("call-{}", block.index))),
                    _ => Block::Text(block.text.clone()),
                })
                .collect();
            streaming = !blocks.is_empty();
            assistant(&mut rows, format!("live:{}", live.attempt_id), &blocks, true);
        }
        for echo in &self.echoes {
            rows.push(Row::User { key: format!("echo:{}", echo.request_id), text: echo.text.clone(), pending: true });
        }
        if self.running && !streaming {
            rows.push(Row::Working { key: "working".into() });
        }
        rows
    }
}

/// `reasoningText`: drops a leading `<signature>…</signature>` envelope.
pub fn reasoning_text(text: &str) -> &str {
    const OPEN: &str = "<signature>";
    const CLOSE: &str = "</signature>";
    if !text.starts_with('<') {
        return text;
    }
    if OPEN.starts_with(text) {
        return "";
    }
    if !text.starts_with(OPEN) {
        return text;
    }
    let Some(end) = text[OPEN.len()..].find(CLOSE) else { return "" };
    text[OPEN.len() + end + CLOSE.len()..].trim_start_matches(['\n', '\r'])
}

/// The collapsed reasoning summary (ReasoningRow): the first line of the
/// settled text, or the first line of the latest completed paragraph while
/// it streams; `**` markers dropped.
pub fn reasoning_summary(raw: &str, running: bool) -> String {
    let text = reasoning_text(raw);
    let summary = if running { latest_completed_first_line(text) } else { text.split('\n').next().unwrap_or("").to_owned() };
    summary.replace("**", "")
}

fn latest_completed_first_line(text: &str) -> String {
    // Paragraphs split at blank lines; a paragraph's first line counts once
    // its newline arrived.
    let mut summary = String::new();
    let lines: Vec<&str> = text.split('\n').collect();
    let mut paragraph_start = true;
    for (at, line) in lines.iter().enumerate() {
        let complete = at + 1 < lines.len();
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            paragraph_start = true;
            continue;
        }
        if paragraph_start && complete {
            summary = line.trim().to_owned();
        }
        paragraph_start = false;
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event(seq: i64, kind: &str, data: Value) -> String {
        json!({"type": "event", "event": {"type": kind, "data": data, "seq": seq}}).to_string()
    }

    fn stream(frame: Value) -> String {
        json!({"type": "assistant-stream", "frame": frame}).to_string()
    }

    /// The opening frame recorded from the desktop root (loopback model).
    fn snapshot() -> String {
        json!({
            "type": "snapshot",
            "header": {"version": 4, "id": "s1", "cwd": "/ws/proj"},
            "projections": {"asOfSeq": 2, "values": {"modelSelection": {"lastUsed": null, "next": null}}},
            "cursor": 2,
            "records": [
                {"type": "event", "event": {"type": "permission/preset", "data": {"preset": "workspace-write"}, "seq": 0}},
                {"type": "event", "event": {"type": "sandbox/mode", "data": {"mode": "workspace-write"}, "seq": 1}},
                {"type": "event", "event": {"type": "approval/policy", "data": {"policy": "ask"}, "seq": 2}},
            ],
            "hasMore": false,
            "assistantStream": {"revision": 0},
        })
        .to_string()
    }

    fn user(seq: i64, text: &str, rpc: &str) -> String {
        event(seq, "user/message", json!({"content": [{"type": "text", "text": text}], "source": {"kind": "user", "rpcId": rpc}, "role": "user"}))
    }

    fn chunk(attempt: &str, index: u64, chunk: Value) -> String {
        stream(json!({"type": "chunk", "attemptId": attempt, "index": index, "chunk": chunk}))
    }

    // The frame sequence of a loopback turn (recorded from session/follow).
    #[test]
    fn a_streamed_reply_folds_into_one_durable_message() {
        let mut t = Transcript::new("s1");
        assert!(t.apply(&snapshot()).unwrap());
        assert!(t.opened);
        assert_eq!(t.cwd.as_deref(), Some("/ws/proj"));
        assert!(t.rows().is_empty());
        t.echo("r1", "hello **world** 한글");
        assert_eq!(t.rows(), vec![Row::User { key: "echo:r1".into(), text: "hello **world** 한글".into(), pending: true }]);
        t.apply(&event(3, "agent/inbox/spliced", json!({}))).unwrap();
        t.apply(&event(4, "turn/start", json!({"turn": 1}))).unwrap();
        t.apply(&event(7, "system/message", json!({"message": {}}))).unwrap();
        t.apply(&user(8, "hello **world** 한글", "r1")).unwrap();
        t.apply(&event(9, "user/message", json!({"content": [{"type": "text", "text": "<system-reminder>x</system-reminder>"}], "source": {"kind": "runtime-context"}}))).unwrap();
        let rows = t.rows();
        assert_eq!(rows[0], Row::User { key: "user:8".into(), text: "hello **world** 한글".into(), pending: false });
        assert_eq!(rows[1], Row::Working { key: "working".into() });
        assert_eq!(rows.len(), 2);
        let attempt = "s1:1";
        t.apply(&stream(json!({"type": "start", "attemptId": attempt, "turn": 1, "step": 1}))).unwrap();
        t.apply(&chunk(attempt, 0, json!({"type": "block-start", "index": 0, "blockType": "text"}))).unwrap();
        t.apply(&chunk(attempt, 1, json!({"type": "text-delta", "index": 0, "text": "Echo: "}))).unwrap();
        t.apply(&chunk(attempt, 2, json!({"type": "text-delta", "index": 0, "text": "hello "}))).unwrap();
        assert_eq!(t.rows()[1], Row::Text { key: "live:s1:1:0".into(), markdown: "Echo: hello ".into(), streaming: true });
        // A chunk of another attempt is ignored.
        assert!(!t.apply(&chunk("other", 3, json!({"type": "text-delta", "index": 0, "text": "x"}))).unwrap());
        t.apply(&event(13, "assistant/message", json!({"turn": 1, "step": 1, "message": {"role": "assistant", "content": [{"type": "text", "text": "Echo: hello **world** 한글"}]}}))).unwrap();
        // The durable message replaces the live attempt before its end frame.
        let rows = t.rows();
        assert_eq!(rows.len(), 3, "{rows:?}");
        assert!(matches!(&rows[1], Row::Text { streaming: false, .. }));
        assert_eq!(rows[2], Row::Working { key: "working".into() });
        t.apply(&stream(json!({"type": "end", "attemptId": attempt, "outcome": {"kind": "committed"}}))).unwrap();
        t.apply(&event(15, "turn/end", json!({"turn": 1, "reason": {"kind": "completed"}}))).unwrap();
        assert_eq!(
            t.rows(),
            vec![
                Row::User { key: "user:8".into(), text: "hello **world** 한글".into(), pending: false },
                Row::Text { key: "assistant:1:1:13:0".into(), markdown: "Echo: hello **world** 한글".into(), streaming: false },
            ]
        );
        assert!(!t.running);
        // A replayed (older) event changes nothing.
        assert!(!t.apply(&user(8, "again", "r9")).unwrap());
        // So does a repeat of the last delivered seq.
        assert!(!t.apply(&user(15, "again", "r9")).unwrap());
    }

    #[test]
    fn tool_calls_move_from_preparing_to_done() {
        let mut t = Transcript::new("s1");
        t.apply(&snapshot()).unwrap();
        t.apply(&event(4, "turn/start", json!({"turn": 1}))).unwrap();
        let attempt = "s1:1";
        t.apply(&stream(json!({"type": "start", "attemptId": attempt, "turn": 1, "step": 1}))).unwrap();
        t.apply(&chunk(attempt, 0, json!({"type": "block-start", "index": 0, "blockType": "reasoning"}))).unwrap();
        t.apply(&chunk(attempt, 1, json!({"type": "reasoning-delta", "index": 0, "text": "Plan **it**\nmore"}))).unwrap();
        t.apply(&chunk(attempt, 2, json!({"type": "block-start", "index": 1, "blockType": "tool-call"}))).unwrap();
        t.apply(&chunk(attempt, 3, json!({"type": "tool-call-delta", "index": 1, "id": "call-1", "name": "bash", "argumentsDelta": "{\"description\":\"List"}))).unwrap();
        let rows = t.rows();
        assert_eq!(rows[0], Row::Reasoning { key: "live:s1:1:0".into(), text: "Plan **it**\nmore".into(), running: false });
        assert_eq!(rows[1], Row::Tool { key: "tool:call-1".into(), call_id: "call-1".into() });
        assert_eq!(t.tool("call-1").unwrap().phase(), ToolPhase::Preparing { partial: "{\"description\":\"List".into() });
        let args = "{\"description\":\"List files\",\"command\":\"ls\"}";
        t.apply(&event(13, "assistant/message", json!({"turn": 1, "step": 1, "message": {"content": [
            {"type": "reasoning", "text": "Plan **it**\nmore"},
            {"type": "tool-call", "id": "call-1", "name": "bash", "arguments": args},
        ]}}))).unwrap();
        assert_eq!(t.tool("call-1").unwrap().phase(), ToolPhase::Running { args_raw: args.into() });
        t.apply(&event(14, "tool/call", json!({"callId": "call-1", "name": "bash", "arguments": args}))).unwrap();
        t.apply(&event(15, "approval/asked", json!({"id": "a1", "toolName": "bash", "callId": "call-1"}))).unwrap();
        assert!(t.awaiting_approval("call-1"));
        t.apply(&event(16, "approval/decided", json!({"id": "a1", "outcome": "allowed-once"}))).unwrap();
        assert!(!t.awaiting_approval("call-1"));
        t.apply(&event(17, "tool/result", json!({"message": {"role": "tool", "toolCallId": "call-1", "content": [{"type": "text", "text": "a\nb"}], "isError": false}}))).unwrap();
        let ToolPhase::Done { content, is_error, .. } = t.tool("call-1").unwrap().phase() else { panic!() };
        assert_eq!((content.len(), is_error), (1, false));
        let rows = t.rows();
        assert_eq!(rows.len(), 3, "{rows:?}");
        assert!(matches!(&rows[0], Row::Reasoning { running: false, .. }));
        assert_eq!(rows[1], Row::Tool { key: "tool:call-1".into(), call_id: "call-1".into() });
        assert_eq!(rows[2], Row::Working { key: "working".into() });
    }

    #[test]
    fn unfinished_turns_leave_a_notice() {
        let mut t = Transcript::new("s1");
        t.apply(&snapshot()).unwrap();
        for (seq, reason, notice) in [
            (3, json!({"kind": "aborted", "reason": {"kind": "user"}}), Notice::Stopped),
            (4, json!({"kind": "max-tokens"}), Notice::MaxTokens),
            (5, json!({"kind": "error", "error": {"message": "boom", "code": "UNKNOWN"}}), Notice::Failed("boom".into())),
        ] {
            t.apply(&event(seq, "turn/end", json!({"turn": 1, "reason": reason}))).unwrap();
            assert_eq!(t.rows().last(), Some(&Row::Notice { key: format!("end:{seq}"), notice: notice.clone() }));
        }
        assert_eq!(Notice::Failed("boom".into()).text(), "This turn failed: boom");
        assert_eq!(Notice::Stopped.text(), "Stopped");
    }

    #[test]
    fn a_follow_opened_mid_attempt_shows_the_baseline() {
        let mut t = Transcript::new("s1");
        let mut opening: Value = serde_json::from_str(&snapshot()).unwrap();
        opening["records"].as_array_mut().unwrap().push(json!({"type": "event", "event": {"type": "turn/start", "data": {"turn": 1}, "seq": 3}}));
        opening["assistantStream"] = json!({"revision": 4, "activeAttempt": {
            "attemptId": "s1:1", "startedAfterSeq": 3, "turn": 1, "step": 1, "nextIndex": 3,
            "stream": [
                {"type": "chunk", "time": 1, "chunk": {"type": "block-start", "index": 0, "blockType": "text"}},
                {"type": "text-chunks", "time0": 2, "index": 0, "dt": [1], "texts": ["par", "tial"]},
            ],
        }});
        t.apply(&opening.to_string()).unwrap();
        assert!(t.running);
        assert_eq!(t.rows(), vec![Row::Text { key: "live:s1:1:0".into(), markdown: "partial".into(), streaming: true }]);
        // A new snapshot (re-follow) keeps the echoes but replaces the rest.
        t.echo("r2", "next");
        t.apply(&snapshot()).unwrap();
        assert_eq!(t.rows(), vec![Row::User { key: "echo:r2".into(), text: "next".into(), pending: true }]);
        t.retire_echo("r2");
        assert!(t.rows().is_empty());
    }

    // ui-chat ReasoningRow: collapsed summary rules.
    #[test]
    fn reasoning_summaries() {
        assert_eq!(reasoning_summary("**Plan** the work\nthen more", false), "Plan the work");
        assert_eq!(reasoning_summary("First para\nbody\n\nSecond", true), "First para");
        assert_eq!(reasoning_summary("First para\nbody\n\nSecond line\n", true), "Second line");
        assert_eq!(reasoning_summary("partial", true), "");
        assert_eq!(reasoning_text("<signature>abc</signature>\nvisible"), "visible");
        assert_eq!(reasoning_text("<sig"), "");
        assert_eq!(reasoning_text("<b>x"), "<b>x");
        assert_eq!(text_of(&json!([{"type": "text", "text": "a"}, {"type": "image"}])), "a[image]");
    }
}
