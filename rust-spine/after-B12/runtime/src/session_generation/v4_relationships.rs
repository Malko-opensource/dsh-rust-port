use super::{
    is, object, read, required, text,
    v4_admission::{child, count, nonempty},
    Fields, RawValue, WireText,
};
use crate::{
    session_files::format_count, session_history::is_known_event_type, wire::JsonKind,
    wire_json::WireJson,
};
use std::collections::{HashMap, HashSet};

struct Event {
    kind: String,
    row: Fields,
}

impl Event {
    fn data(&self) -> Result<Fields, String> {
        child(&self.row, "data")
    }

    fn append(&self) -> bool {
        is(&self.row, "surfaceOp", "append")
    }
}

struct Tool {
    block: Fields,
    started: bool,
}

struct Compaction {
    id: WireText,
    command: Option<Box<RawValue>>,
    turn: Option<u64>,
    seq: usize,
    summarized: bool,
}

fn matches_number(fields: &Fields, key: &str, value: u64) -> bool {
    read::<f64>(fields, key) == Ok(value as f64)
}

fn earlier(value: &RawValue, current: usize) -> Result<usize, String> {
    serde_json::from_str::<f64>(value.get())
        .ok()
        .and_then(format_count)
        .and_then(|seq| usize::try_from(seq).ok())
        .filter(|seq| *seq < current)
        .ok_or_else(|| format!("V4 reference at {current} must name an earlier event"))
}

fn earlier_field(fields: &Fields, key: &str, current: usize) -> Result<usize, String> {
    earlier(required(fields, key)?, current)
}

fn equal(left: Option<&Box<RawValue>>, right: Option<&Box<RawValue>>, deep: bool) -> bool {
    let (Some(left), Some(right)) = (left, right) else {
        return left.is_none() && right.is_none();
    };
    let (Ok(left), Ok(right)) = (WireJson::from_raw(left), WireJson::from_raw(right)) else {
        return false;
    };
    let mut compare = vec![(left.root(), right.root())];
    while let Some((left, right)) = compare.pop() {
        if left.kind() != right.kind() {
            return false;
        }
        match left.kind() {
            JsonKind::Null => {}
            JsonKind::Text if left.text() == right.text() => {}
            JsonKind::Bool if left.boolean() == right.boolean() => {}
            JsonKind::Number
                if if deep {
                    left.number().map(f64::to_bits) == right.number().map(f64::to_bits)
                } else {
                    left.number() == right.number()
                } => {}
            JsonKind::Array if deep => {
                let (left, right) = (left.items().unwrap(), right.items().unwrap());
                if left.len() != right.len() {
                    return false;
                }
                compare.extend(left.zip(right));
            }
            JsonKind::Object if deep => {
                let keys = left.keys().unwrap();
                if keys.len() != right.keys().unwrap().len() {
                    return false;
                }
                for key in keys {
                    let Some(value) = right.field(&key.0) else {
                        return false;
                    };
                    compare.push((left.field(&key.0).unwrap(), value));
                }
            }
            _ => return false,
        }
    }
    true
}

struct Relationships<'a> {
    events: &'a [Event],
    orphan_compactions: HashSet<usize>,
    turn: Option<u64>,
    step: Option<u64>,
    next_turn: u64,
    next_step: u64,
    provider: Option<Box<RawValue>>,
    surface: Vec<usize>,
    protected_head: Option<usize>,
    tools: HashMap<WireText, Tool>,
    dispatches: HashMap<WireText, (Fields, bool)>,
    retries: Vec<Fields>,
    started_retries: HashSet<(WireText, u64)>,
    commands: HashSet<WireText>,
    compaction: Option<Compaction>,
}

impl<'a> Relationships<'a> {
    fn new(events: &'a [Event]) -> Self {
        let mut orphan_compactions = HashSet::new();
        let mut pending = None;
        for (seq, event) in events.iter().enumerate() {
            match event.kind.as_str() {
                "compaction/start" => pending = Some(seq),
                "compaction/end" => pending = None,
                "session/end-seed" => {
                    orphan_compactions.extend(pending.take());
                }
                _ => {}
            }
        }
        Self {
            events,
            orphan_compactions,
            turn: None,
            step: None,
            next_turn: 1,
            next_step: 1,
            provider: None,
            surface: Vec::new(),
            protected_head: None,
            tools: HashMap::new(),
            dispatches: HashMap::new(),
            retries: Vec::new(),
            started_retries: HashSet::new(),
            commands: HashSet::new(),
            compaction: None,
        }
    }

    fn require_turn(&self, kind: &str) -> Result<u64, String> {
        self.turn
            .ok_or_else(|| format!("{kind} is outside an open turn"))
    }

    fn require_step(&self, kind: &str, data: &Fields) -> Result<(), String> {
        if !self
            .turn
            .is_some_and(|turn| matches_number(data, "turn", turn))
            || !self
                .step
                .is_some_and(|step| matches_number(data, "step", step))
        {
            return Err(format!("{kind} does not match an open turn and step"));
        }
        Ok(())
    }

    fn close_tools(&self, kind: &str) -> Result<(), String> {
        if self.tools.is_empty() {
            Ok(())
        } else {
            Err(format!("{kind} leaves unresolved tool calls"))
        }
    }

    fn span(&self, start: usize, end: usize) -> Result<(usize, usize), String> {
        let first = self.surface.iter().position(|seq| *seq == start);
        let last = self.surface.iter().position(|seq| *seq == end);
        match (first, last) {
            (Some(first), Some(last)) if first <= last => Ok((first, last)),
            _ => Err("V4 span is not on the current surface".into()),
        }
    }

    fn fold_surface(&mut self, event: &Event, seq: usize) -> Result<(), String> {
        let system = event.kind == "system/message";
        if system && !self.surface.is_empty() && self.protected_head.is_none() {
            return Err("system/message requires a protected first surface head".into());
        }
        if event.append() {
            if system && self.surface.is_empty() {
                self.protected_head = Some(seq);
            }
            self.surface.push(seq);
            return Ok(());
        }
        let op = child(&event.row, "surfaceOp")?;
        let (first, last) = self.span(
            earlier_field(&op, "startSeq", seq)?,
            earlier_field(&op, "endSeq", seq)?,
        )?;
        let removed = &self.surface[first..=last];
        let sources: Vec<f64> = read(&event.row, "sourceEventSeqs")?;
        if removed.iter().any(|seq| !sources.contains(&(*seq as f64))) {
            return Err("Replacement omits shadowed surface nodes".into());
        }
        if self
            .protected_head
            .is_some_and(|head| removed.contains(&head))
        {
            if !system || removed.len() != 1 {
                return Err("Replacement shadows the protected system head".into());
            }
            self.protected_head = Some(seq);
        }
        self.surface.splice(first..=last, [seq]);
        Ok(())
    }

    fn tool(&mut self, event: &Event, data: &Fields) -> Result<(), String> {
        let kind = event.kind.as_str();
        if kind == "tool/result" && !event.append() {
            self.require_turn(kind)?;
            return Ok(());
        }
        self.require_step(kind, data)?;
        if kind == "assistant/message" {
            let message = child(data, "message")?;
            for block in read::<Vec<Box<RawValue>>>(&message, "content")? {
                let block = object(&block)?;
                if is(&block, "type", "tool-call") {
                    let id = nonempty(&block, "id")?;
                    if self
                        .tools
                        .insert(
                            id,
                            Tool {
                                block,
                                started: false,
                            },
                        )
                        .is_some()
                    {
                        return Err("assistant/message repeats an advertised tool call".into());
                    }
                }
            }
            return Ok(());
        }
        let message = (kind == "tool/result")
            .then(|| child(data, "message"))
            .transpose()?;
        let id = match &message {
            Some(message) => nonempty(message, "toolCallId")?,
            None => nonempty(data, "callId")?,
        };
        let pending = self
            .tools
            .get_mut(&id)
            .ok_or_else(|| format!("{kind} has no advertised tool call"))?;
        if let Some(message) = message {
            if !pending.started && !not_started_repair(event, data, &message, &id)? {
                return Err("tool/result is not the exact TOOL_NOT_STARTED repair".into());
            }
            self.tools.remove(&id);
        } else {
            if pending.started
                || ["name", "arguments"]
                    .iter()
                    .any(|key| !equal(pending.block.get(*key), data.get(*key), false))
            {
                return Err("tool/call does not match one advertised tool call".into());
            }
            pending.started = true;
        }
        Ok(())
    }

    fn dispatch(&mut self, event: &Event, data: Fields) -> Result<(), String> {
        self.require_turn(&event.kind)?;
        let id = nonempty(&data, "subCallId")?;
        let root = nonempty(&data, "rootCallId")?;
        let parent = nonempty(&data, "parentCallId")?;
        if parent != root
            && self
                .dispatches
                .get(&parent)
                .and_then(|(start, _)| text(start, "rootCallId"))
                .as_ref()
                != Some(&root)
        {
            return Err("PTC parentCallId does not belong to rootCallId".into());
        }
        if event.kind == "tool/ptc-dispatch-start" {
            if self.dispatches.insert(id, (data, false)).is_some() {
                return Err("PTC dispatch repeats subCallId".into());
            }
        } else {
            let (start, settled) = self
                .dispatches
                .get_mut(&id)
                .ok_or("PTC dispatch has no unique start")?;
            if *settled
                || ["rootCallId", "parentCallId", "name", "arguments"]
                    .iter()
                    .any(|key| !equal(start.get(*key), data.get(*key), true))
            {
                return Err("PTC dispatch does not match its unique start".into());
            }
            *settled = true;
        }
        Ok(())
    }

    fn retry(&mut self, event: &Event, data: Fields) -> Result<(), String> {
        let id = nonempty(&data, "retryId")?;
        let attempt = count(&data, "retry")?;
        if event.kind == "llm/retry-started" {
            let scheduled = self
                .retries
                .iter()
                .find(|item| {
                    text(item, "retryId").as_ref() == Some(&id)
                        && matches_number(item, "retry", attempt)
                })
                .ok_or("llm/retry-started has no scheduled attempt")?;
            if ["turn", "step"]
                .iter()
                .any(|key| !equal(scheduled.get(*key), data.get(*key), false))
            {
                return Err("llm/retry-started changes scheduled coordinates".into());
            }
            if !self.started_retries.insert((id, attempt)) {
                return Err("llm/retry-started repeats one scheduled attempt".into());
            }
            return Ok(());
        }
        let turn = self.require_turn(&event.kind)?;
        if !matches_number(&data, "turn", turn)
            || !matches_number(&data, "step", self.step.unwrap_or(self.next_step - 1))
            || !equal(data.get("provider"), self.provider.as_ref(), false)
        {
            return Err("llm/retry does not match the current step or request provider".into());
        }
        let prior = self.retries.iter().rev().find(|item| {
            ["turn", "step", "provider", "policyKey"]
                .iter()
                .all(|key| equal(item.get(*key), data.get(*key), false))
        });
        if attempt
            != prior
                .map(|item| count(item, "retry").map(|n| n + 1))
                .transpose()?
                .unwrap_or(1)
        {
            return Err("llm/retry skips its policy attempt sequence".into());
        }
        let id_conflict = match prior {
            Some(item) => text(item, "retryId").as_ref() != Some(&id),
            None => self
                .retries
                .iter()
                .any(|item| text(item, "retryId").as_ref() == Some(&id)),
        };
        if id_conflict {
            return Err("llm/retry must keep one retryId per policy chain".into());
        }
        self.retries.push(data);
        Ok(())
    }

    fn compaction_owner(&mut self, data: &Fields) -> Result<&mut Compaction, String> {
        self.compaction
            .as_mut()
            .filter(|current| {
                text(data, "compactionId").as_ref() == Some(&current.id)
                    && equal(data.get("sourceCommandId"), current.command.as_ref(), false)
            })
            .ok_or_else(|| "V4 compaction record has no matching compaction/start".into())
    }

    fn compact(&mut self, event: &Event, data: &Fields, seq: usize) -> Result<(), String> {
        let kind = event.kind.as_str();
        if matches!(kind, "compaction/prune" | "compaction/summary") {
            let range = child(data, "shadowedRange")?;
            let (first, last) = self.span(
                earlier_field(&range, "start", seq)?,
                earlier_field(&range, "end", seq)?,
            )?;
            let shadowed: Vec<f64> = read(data, "shadowedSeqs")?;
            let expected = &self.surface[first..=last];
            if !shadowed
                .iter()
                .copied()
                .eq(expected.iter().map(|seq| *seq as f64))
                || self
                    .protected_head
                    .is_some_and(|head| expected.contains(&head))
            {
                return Err(
                    "Compaction must shadow the exact surface span and preserve the system head"
                        .into(),
                );
            }
        }
        match kind {
            "compaction/prune" => return Ok(()),
            "compaction/start" => {
                let owner = if required(data, "turn")?.get().trim() == "null" {
                    None
                } else {
                    Some(count(data, "turn")?)
                };
                if self.compaction.is_some() || owner != self.turn {
                    return Err("compaction/start overlaps or has the wrong owner turn".into());
                }
                self.compaction = Some(Compaction {
                    id: nonempty(data, "compactionId")?,
                    command: data.get("sourceCommandId").cloned(),
                    turn: owner,
                    seq,
                    summarized: false,
                });
                return Ok(());
            }
            _ => {}
        }
        let turn = self.turn;
        let current = self.compaction_owner(data)?;
        if current.turn != turn {
            return Err(format!("{kind} does not match the open turn"));
        }
        if kind == "compaction/summary" {
            if current.summarized {
                return Err("compaction/summary repeats".into());
            }
            current.summarized = true;
        } else {
            let matches = match current.turn {
                Some(turn) => matches_number(data, "turn", turn),
                None => required(data, "turn")?.get().trim() == "null",
            };
            if !matches || !data.contains_key("error") && !current.summarized {
                return Err(
                    "compaction/end changes owner turn or lacks a successful summary".into(),
                );
            }
            self.compaction = None;
        }
        Ok(())
    }

    fn developer(&self, data: &Fields, seq: usize) -> Result<(), String> {
        if !data.contains_key("headerSeq") {
            return Ok(());
        }
        let header_seq = earlier_field(data, "headerSeq", seq)?;
        let event = &self.events[header_seq];
        if event.kind != "request/header" {
            return Err(
                "developer/message headerSeq must reference an earlier request/header".into(),
            );
        }
        let header = child(&event.data()?, "header")?;
        let tools: Vec<Box<RawValue>> = read(&header, "tools").unwrap_or_default();
        let tools: Vec<_> = tools.iter().filter_map(|tool| object(tool).ok()).collect();
        let message = child(data, "message")?;
        for block in read::<Vec<Box<RawValue>>>(&message, "content")? {
            let Ok(block) = object(&block) else {
                continue;
            };
            if !is(&block, "type", "tool-addition") {
                continue;
            }
            let name = nonempty(&block, "toolName")?;
            let mut definitions = tools
                .iter()
                .filter(|tool| text(tool, "name").as_ref() == Some(&name));
            let definition = definitions
                .next()
                .ok_or("Tool addition is missing a header definition")?;
            if definitions.next().is_some()
                || text(definition, "description").is_none()
                || child(definition, "parameters").is_err()
            {
                return Err("Tool addition requires one complete header definition".into());
            }
        }
        Ok(())
    }

    fn title(&self, event: &Event, data: &Fields, seq: usize) -> Result<(), String> {
        let references: Vec<Box<RawValue>> = read(data, "messageSeqs")?;
        if event.kind == "session/title"
            && references.is_empty() != is(&child(data, "source")?, "kind", "user")
        {
            return Err("Title references must be empty exactly for a user title".into());
        }
        let mut seen = HashSet::new();
        for reference in &references {
            let index = earlier(reference, seq)?;
            let event = &self.events[index];
            if !seen.insert(index)
                || event.kind != "user/message"
                || !is(&child(&event.data()?, "source")?, "kind", "user")
            {
                return Err("Title references must cite distinct human user messages".into());
            }
        }
        if event.kind == "session/title-llm-request" {
            let messages: Vec<Box<RawValue>> = read(data, "messages")?;
            let [message] = messages.as_slice() else {
                return Err("Title request requires one message".into());
            };
            let message = object(message)?;
            let content: Vec<Box<RawValue>> = read(&message, "content")?;
            if references.is_empty()
                || !is(&message, "role", "user")
                || !is(&child(&message, "source")?, "kind", "dsh-session-title-llm")
                || content.len() != 1
                || !is(&object(&content[0])?, "type", "text")
            {
                return Err("Title request messages do not represent messageSeqs".into());
            }
        }
        Ok(())
    }

    fn accept(&mut self, event: &Event, seq: usize) -> Result<(), String> {
        let kind = event.kind.as_str();
        let surface = matches!(
            kind,
            "system/message"
                | "user/message"
                | "developer/message"
                | "assistant/message"
                | "tool/result"
        );
        let step = matches!(
            kind,
            "system/message" | "developer/message" | "assistant/attempt"
        );
        if !surface
            && !step
            && !matches!(
                kind,
                "turn/start"
                    | "turn/end"
                    | "step/start"
                    | "step/end"
                    | "tool/call"
                    | "request/header"
                    | "request/context"
                    | "tool/ptc-dispatch-start"
                    | "tool/ptc-dispatch"
                    | "llm/retry"
                    | "llm/retry-started"
                    | "session/title"
                    | "session/title-llm-request"
                    | "command/run"
                    | "command/done"
                    | "compaction/start"
                    | "compaction/summary"
                    | "compaction/end"
                    | "compaction/prune"
                    | "session/end-seed"
            )
        {
            return Ok(());
        }
        let data = event.data()?;
        if step {
            self.require_step(kind, &data)?;
        }
        if matches!(kind, "turn/start" | "turn/end")
            && self
                .compaction
                .as_ref()
                .is_some_and(|state| !self.orphan_compactions.contains(&state.seq))
        {
            return Err(format!("{kind} crosses an open compaction"));
        }
        if surface {
            self.fold_surface(event, seq)?;
        }
        match kind {
            "turn/start" => {
                if self.turn.is_some() || !matches_number(&data, "turn", self.next_turn) {
                    return Err("turn/start does not open the expected turn".into());
                }
                self.turn = Some(self.next_turn);
                self.next_step = 1;
                self.tools.clear();
            }
            "turn/end" => {
                let turn = self.require_turn(kind)?;
                if !matches_number(&data, "turn", turn) || self.step.is_some() {
                    return Err("turn/end does not match an open turn without an open step".into());
                }
                self.close_tools(kind)?;
                self.turn = None;
                self.next_turn += 1;
            }
            "step/start" => {
                let turn = self.require_turn(kind)?;
                if !matches_number(&data, "turn", turn)
                    || self.step.is_some()
                    || !matches_number(&data, "step", self.next_step)
                {
                    return Err("step/start does not match the open turn and next step".into());
                }
                self.step = Some(self.next_step);
            }
            "step/end" => {
                self.require_step(kind, &data)?;
                self.close_tools(kind)?;
                self.step = None;
                self.next_step += 1;
            }
            "assistant/message" | "tool/call" | "tool/result" => self.tool(event, &data)?,
            "developer/message" => self.developer(&data, seq)?,
            "request/header" => {
                self.require_turn(kind)?;
                self.provider = child(&child(&data, "header")?, "config")?.shift_remove("provider");
            }
            "request/context" => {
                self.require_turn(kind)?;
            }
            "tool/ptc-dispatch-start" | "tool/ptc-dispatch" => self.dispatch(event, data)?,
            "llm/retry" | "llm/retry-started" => self.retry(event, data)?,
            "session/title" | "session/title-llm-request" => self.title(event, &data, seq)?,
            "command/run" => {
                if !self.commands.insert(nonempty(&data, "commandId")?) {
                    return Err("command/run repeats commandId".into());
                }
            }
            "command/done" => {
                if !self.commands.contains(&nonempty(&data, "commandId")?) {
                    return Err("command/done has no prior command/run".into());
                }
                if let Some(source) = data.get("sourceEventSeq") {
                    let index = earlier(source, seq)?;
                    if !is(&data, "kind", "success")
                        || matches!(
                            self.events[index].kind.as_str(),
                            "command/run" | "command/done"
                        )
                    {
                        return Err("command/done has invalid sourceEventSeq".into());
                    }
                }
            }
            "compaction/start" | "compaction/summary" | "compaction/end" | "compaction/prune" => {
                self.compact(event, &data, seq)?
            }
            "user/message" => {
                let source = child(&data, "source")?;
                if !event.append() && is(&source, "kind", "compact-checkpoint") {
                    self.compaction_owner(&source)?;
                }
            }
            "session/end-seed" => self.compaction = None,
            _ => {}
        }
        Ok(())
    }
}

fn not_started_repair(
    event: &Event,
    data: &Fields,
    message: &Fields,
    call_id: &WireText,
) -> Result<bool, String> {
    let error = child(data, "error")?;
    if !is(&error, "name", "ToolNotStartedError")
        || !is(&error, "code", "TOOL_NOT_STARTED")
        || read::<bool>(message, "isError") != Ok(true)
        || event.row.contains_key("sourceEventSeqs")
    {
        return Ok(false);
    }
    let id = nonempty(message, "id")?;
    let prefix = |kind: &str| {
        kind.encode_utf16()
            .chain(call_id.0.iter().copied())
            .chain(std::iter::once(b'-' as u16))
            .collect::<Vec<_>>()
    };
    if id.0.starts_with(&prefix("forked-tool-result-")) {
        return Ok(true);
    }
    let interrupt = prefix("interrupted-tool-result-");
    let suffix =
        id.0.strip_prefix(interrupt.as_slice())
            .and_then(|suffix| String::from_utf16(suffix).ok());
    let valid_suffix = suffix.is_some_and(|suffix| {
        !suffix.is_empty()
            && (suffix.len() == 1 || !suffix.starts_with('0'))
            && suffix.bytes().all(|byte| byte.is_ascii_digit())
            && suffix
                .parse::<u64>()
                .is_ok_and(|seq| seq <= 9_007_199_254_740_991)
    });
    let content: Vec<Box<RawValue>> = read(message, "content")?;
    let [block] = content.as_slice() else {
        return Ok(false);
    };
    let block = object(block)?;
    Ok(valid_suffix && is(&block, "type", "text") && is(&block, "text",
        "The tool call was interrupted before the Harness recorded it as started. Retry it if it is still needed."))
}

pub(super) fn validate(events: &[String]) -> Result<(), String> {
    let events = events
        .iter()
        .map(|event| {
            let raw: Box<RawValue> =
                serde_json::from_str(event).map_err(|error| error.to_string())?;
            let row = object(&raw)?;
            let tag: WireText = read(&row, "type")?;
            let kind = if is_known_event_type(&tag) {
                String::from_utf16_lossy(&tag.0)
            } else {
                String::new()
            };
            Ok(Event { kind, row })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut state = Relationships::new(&events);
    for (seq, event) in events.iter().enumerate() {
        state.accept(event, seq)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn keeps_open_tail_and_rejects_mismatched_or_unsettled_tools() {
        let mut rows = vec![
            json!({"type":"turn/start","seq":0,"time":0,"data":{"turn":1}}).to_string(),
            json!({"type":"step/start","seq":1,"time":1,"data":{"turn":1,"step":1}}).to_string(),
            json!({"type":"assistant/message","seq":2,"time":2,"surfaceOp":"append","data":{
                "turn":1,"step":1,"message":{"content":[{"type":"tool-call","id":"call",
                "name":"tool","arguments":"{}"}]}
            }})
            .to_string(),
        ];
        validate(&rows).unwrap();
        let mut start = json!({"type":"tool/call","seq":3,"time":3,"data":{
            "turn":1,"step":1,"callId":"call","name":"different","arguments":"{}"
        }});
        rows.push(start.to_string());
        assert!(validate(&rows).unwrap_err().contains("does not match"));
        start["data"]["name"] = json!("tool");
        rows[3] = start.to_string();
        let end = json!({"type":"step/end","seq":4,"time":4,"data":{"turn":1,"step":1}});
        rows.push(end.to_string());
        assert!(validate(&rows).unwrap_err().contains("unresolved"));
        rows[4] = json!({"type":"tool/result","seq":4,"time":4,"surfaceOp":"append","data":{
            "turn":1,"step":1,"message":{"toolCallId":"call"}
        }})
        .to_string();
        let mut end = end;
        end["seq"] = json!(5);
        rows.push(end.to_string());
        rows.push(json!({"type":"turn/end","seq":6,"time":6,"data":{"turn":1}}).to_string());
        validate(&rows).unwrap();
    }
}
