//! A passive chronological page from a stable Session log. Holding a snapshot never starts an agent.
mod image_projection;
pub(crate) use image_projection::Target as ImageOffloadTarget;
mod model;
mod outline;
mod prompt;
mod surface;
use crate::literal_sets::set_5506a173db27::KNOWN_SESSION_EVENT_TYPES;
use crate::session_files::format_count;
use crate::session_inbox::Inbox;
use crate::wire::WireText;
use outline::Outline;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::collections::{HashMap, HashSet};

mod fields;
pub(crate) use fields::Fields;
pub(crate) fn get<T: serde::de::DeserializeOwned>(fields: &Fields, name: &str) -> Option<T> {
    serde_json::from_str(fields.get(name)?.get()).ok()
}
fn uint(raw: &RawValue) -> Option<u64> {
    format_count(serde_json::from_str(raw.get()).ok()?)
}

pub(crate) fn physical_sources(raw: &RawValue, seq: usize) -> Result<Vec<usize>, String> {
    let value = crate::wire_json::WireJson::from_raw(raw)?;
    crate::session_headers::decode_sequence_ranges(value.root(), seq)
        .map_err(|error| String::from_utf16_lossy(&error.message.0))
}

pub(crate) fn logical_sources(raw: &RawValue, seq: usize) -> Result<Vec<usize>, String> {
    let values: Vec<&RawValue> = serde_json::from_str(raw.get()).map_err(|_| "invalid sourceEventSeqs")?;
    let mut output = Vec::new();
    for value in values {
        if output.len() == seq {
            return Err("too many source sequences".into());
        }
        let item = uint(value).and_then(|v| usize::try_from(v).ok()).filter(|v| *v < seq)
            .ok_or("sourceEventSeqs must refer to earlier events")?;
        output.push(item);
    }
    let mut seen = HashSet::new();
    if output.iter().any(|&item| !seen.insert(item)) {
        return Err("invalid sourceEventSeqs order or duplicate".into());
    }
    Ok(output)
}

#[derive(PartialEq, Eq)]
enum Kind {
    Message,
    Turn,
    Other,
}
struct Event {
    wire: Box<RawValue>,
    kind: Kind,
    group_start: usize,
}
#[derive(Default)]
pub struct Snapshot {
    outline: Outline,
    events: Vec<Event>,
    nodes: Vec<usize>,
    projected_messages: HashMap<usize, Box<RawValue>>,
    surface_generation: u64,
    request_header: Option<Box<RawValue>>,
    request_context: Option<Box<RawValue>>,
    open_turn: Option<u64>,
    last_turn: u64,
    open_step: Option<u64>,
    last_inherited: Option<usize>,
    inbox: Inbox,
    prompts: prompt::PromptHistory,
    system_prompt: crate::system_prompt::Committed,
    runtime_context: crate::runtime_context::Projection,
    working_directory: Option<WireText>,
    model: model::Selection,
    inbox_error: Option<String>,
    has_title: bool,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnWindow {
    pub min_messages: usize,
    pub min_turns: usize,
}
fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}
#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Window {
    #[serde(default, deserialize_with = "present")]
    pub max_messages: Option<usize>,
    #[serde(default, deserialize_with = "present")]
    pub turn_window: Option<TurnWindow>,
    #[serde(default, deserialize_with = "present")]
    pub before_seq: Option<usize>,
    #[serde(default, deserialize_with = "present")]
    pub through_seq: Option<i64>,
}
#[derive(Serialize)]
pub struct Record<'a> {
    r#type: &'static str,
    event: &'a RawValue,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<'a> {
    pub cursor: i64,
    pub records: Vec<Record<'a>>,
    pub has_more: bool,
}

#[derive(Serialize)]
pub struct ObservedPage<'a> {
    #[serde(flatten)]
    page: Page<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    projections: Option<crate::projection_cache::ProjectionBaseline>,
}

impl Snapshot {
    fn surface_message(&self, seq: usize) -> Result<Option<Box<RawValue>>, String> {
        if let Some(message) = self.projected_messages.get(&seq) {
            return Ok(Some(message.clone()));
        }
        let event: Fields = serde_json::from_str(self.events[seq].wire.get()).map_err(|error| error.to_string())?;
        let name: String = get(&event, "type").ok_or("Missing Session surface event type")?;
        let data = event.get("data").ok_or("Missing Session surface event data")?;
        if name == "user/message" {
            return Ok(Some(data.clone()));
        }
        let data: Fields = serde_json::from_str(data.get()).map_err(|error| error.to_string())?;
        let message = data.get("message").ok_or("Missing Session surface message")?;
        if name != "tool/result" {
            let fields: Fields = serde_json::from_str(message.get()).map_err(|error| error.to_string())?;
            let content: Vec<Box<RawValue>> = get(&fields, "content").ok_or("Missing Session surface content")?;
            if content.is_empty() {
                return Ok(None);
            }
        }
        Ok(Some(message.clone()))
    }

    fn model_messages(&self) -> Result<Vec<Box<RawValue>>, String> {
        let mut messages = Vec::with_capacity(self.nodes.len());
        for &seq in &self.nodes {
            messages.extend(self.surface_message(seq)?);
        }
        Ok(messages)
    }

    fn oldest_retained_images(&self, mut count: u64) -> Result<Vec<ImageOffloadTarget>, String> {
        let mut targets = Vec::new();
        for &seq in &self.nodes {
            if count == 0 { break; }
            let event: Fields = serde_json::from_str(self.events[seq].wire.get())
                .map_err(|error| error.to_string())?;
            if !matches!(get::<String>(&event, "type").as_deref(), Some("user/message" | "tool/result")) {
                continue;
            }
            let message = self.surface_message(seq)?.ok_or("Missing input message during image offload")?;
            let indexes = image_projection::retained_indexes(&message, &mut count)?;
            if !indexes.is_empty() {
                targets.push(image_projection::Target { seq, image_indexes:indexes });
            }
        }
        Ok(targets)
    }

    pub(crate) fn request_history(&self, mode: crate::request_history::ToolUpdateMode) -> Result<crate::request_history::RequestHistory, String> {
        crate::request_history::project(self.events.iter().map(|event| event.wire.as_ref()), self.model_messages()?, mode)
    }

    pub(crate) fn inherited_count(&self) -> usize {
        self.last_inherited.unwrap_or(0)
    }

    pub(crate) fn event_count(&self) -> usize {
        self.events.len()
    }

    /// Wire events in seq order.
    pub(crate) fn event_wires(&self) -> impl Iterator<Item = &RawValue> + '_ {
        self.events.iter().map(|event| event.wire.as_ref())
    }

    /// Stored rows `[from, end)`, for readers that already hold the prefix.
    pub(crate) fn stored_range(&self, from: usize, end: usize) -> Result<Vec<String>, String> {
        let range = self.events.get(from.min(end)..end).ok_or("Session log range is out of bounds")?;
        Ok(range.iter().map(|event| event.wire.get().to_owned()).collect())
    }

    pub(crate) fn stored_prefix(&self, end: usize) -> Result<Vec<String>, String> {
        let prefix = self.events.get(..end).ok_or("Parent Session is not persisted through the requested fork boundary")?;
        Ok(prefix.iter().map(|event| event.wire.get().to_owned()).collect())
    }

    pub fn inbox(&self) -> Result<&Inbox, String> {
        self.inbox_error.as_ref().map_or(Ok(&self.inbox), |error| Err(error.clone()))
    }

    pub(crate) fn has_title(&self) -> bool {
        self.has_title
    }

    pub fn observed_page(
        &self,
        window: &Window,
        header: &crate::session_files::Header,
        registry: Option<&crate::projection_cache::ProjectionRegistry>,
    ) -> Result<ObservedPage<'_>, String> {
        let page = self.page(window)?;
        let projections = if window.before_seq.is_none() && window.through_seq.is_none() {
            registry
                .map(|r| r.replay_snapshot(header, self))
                .transpose()?
        } else {
            None
        };
        Ok(ObservedPage { page, projections })
    }

    pub fn turn_outline(
        &self,
    ) -> &[crate::wire_records::port_types_b14ec194bcd8::T_TurnOutlineEntry] {
        &self.outline.0.f_turns
    }

    pub fn next_turn_at(&self, through: i64) -> Result<Vec<crate::session_inbox::InboxMessage>, String> {
        use crate::session_inbox::InboxTarget;
        if through < -1 || through >= self.events.len() as i64 {
            return Err("Invalid Session queue history cut".into());
        }
        let count = (through + 1) as usize;
        if count == self.events.len() {
            return Ok(self.inbox()?.queue(InboxTarget::NextTurn).to_vec());
        }
        let mut inbox = Inbox::default();
        for (seq, event) in self.events[..count].iter().enumerate() {
            let fields: Fields = serde_json::from_str(event.wire.get())
                .map_err(|error| error.to_string())?;
            let name: String = get(&fields, "type").ok_or("Missing Session event type")?;
            inbox.apply(&name, &fields, seq)?;
        }
        Ok(inbox.queue(InboxTarget::NextTurn).to_vec())
    }

    pub fn records_after(&self, after: i64, through: i64) -> Result<Vec<Record<'_>>, String> {
        if after < -1 || through < after || through >= self.events.len() as i64 {
            return Err("Invalid Session history live range".into());
        }
        Ok(self.events[(after + 1) as usize..(through + 1) as usize]
            .iter()
            .map(|event| Record { r#type: "event", event: &event.wire })
            .collect())
    }

    pub fn page(&self, window: &Window) -> Result<Page<'_>, String> {
        const MAX_SAFE: u64 = 9_007_199_254_740_991;
        let max = window.max_messages.unwrap_or(50);
        if max == 0 || max as u64 > MAX_SAFE {
            return Err("maxMessages must be a positive safe integer".into());
        }
        if let Some(w) = &window.turn_window {
            if w.min_messages == 0
                || w.min_messages > max
                || w.min_turns == 0
                || w.min_turns as u64 > MAX_SAFE
            {
                return Err("invalid turn window".into());
            }
        }
        if window.before_seq.is_some_and(|n| n as u64 > MAX_SAFE) {
            return Err("invalid beforeSeq".into());
        }
        let last = self.events.len() as i64 - 1;
        let cursor = window.through_seq.unwrap_or(last);
        if cursor < -1 || cursor > last {
            return Err(format!(
                "invalid session history cut {cursor} for cursor {last}"
            ));
        }
        let end = window
            .before_seq
            .unwrap_or(usize::MAX)
            .min((cursor + 1) as usize);
        let (mut messages, mut turns, mut start) = (0, 0, 0);
        for i in (0..end).rev() {
            let e = &self.events[i];
            if e.kind == Kind::Turn {
                turns += 1;
                if window
                    .turn_window
                    .as_ref()
                    .is_some_and(|w| turns >= w.min_turns && messages >= w.min_messages)
                {
                    start = i;
                    break;
                }
            }
            if e.kind == Kind::Message {
                messages += 1;
                if messages >= max {
                    start = e.group_start;
                    break;
                }
            }
        }
        Ok(Page {
            cursor,
            has_more: start > 0,
            records: self.events[start..end]
                .iter()
                .map(|e| Record {
                    r#type: "event",
                    event: &e.wire,
                })
                .collect(),
        })
    }
}

// Structural errors can mark an interrupted append. A later committed turn/end
// proves the intervening corruption was not just an unfinished tail.
fn event(
    row: &mut Fields,
    index: usize,
    name: &str,
    known: bool,
    decode_sources: fn(&RawValue, usize) -> Result<Vec<usize>, String>,
) -> Result<(Event, bool, Option<Vec<usize>>), String> {
    let seq = row
        .get("seq")
        .and_then(|v| uint(v))
        .ok_or("invalid event sequence")?;
    if seq != index as u64 {
        return Err(format!("expected seq {index}, got {seq}"));
    }
    let time: f64 = get(row, "time").ok_or("missing event time")?;
    if format_count(time.abs()).is_none() || time == 0.0 && time.is_sign_negative() {
        return Err("invalid event time".into());
    }
    if get::<WireText>(row, "type").is_none() {
        return Err("missing event type".into());
    }
    if row.unexpected(&["type", "seq", "time", "data", "ignorable", "sourceEventSeqs", "surfaceOp"], &[]).is_some() || !row.contains_key("data")
        || row.contains_key("ignorable") && get::<bool>(row, "ignorable") != Some(true)
    {
        return Err("invalid session event envelope".into());
    }
    let surface = get::<String>(row, "surfaceOp");
    let kind = if matches!(name, "user/message" | "assistant/message")
        && surface.as_deref() == Some("append")
    {
        Kind::Message
    } else if name == "turn/start" {
        Kind::Turn
    } else {
        Kind::Other
    };
    let inherited = name == "session/end-seed"
        && get::<Fields>(row, "data").and_then(|d| get::<bool>(&d, "inherited")) == Some(true);
    let mut group_start = index;
    let mut sources = None;
    if let Some(raw) = row.get("sourceEventSeqs").filter(|_| known) {
        let seqs = decode_sources(raw, index)?;
        if let Some(min) = seqs.iter().min() {
            group_start = *min
        }
        row.insert(
            "sourceEventSeqs".into(),
            serde_json::value::to_raw_value(&seqs).map_err(|e| e.to_string())?,
        );
        sources = Some(seqs);
    }
    let wire = serde_json::value::to_raw_value(row).map_err(|e| e.to_string())?;
    Ok((
        Event {
            wire,
            kind,
            group_start,
        },
        inherited,
        sources,
    ))
}

#[derive(Default)]
pub(crate) struct Replay {
    snapshot: Snapshot,
    pub(crate) claim_discarded: bool,
}

struct LogicalEvent {
    row: Fields,
    name: String,
    known: bool,
    record: (Event, bool, Option<Vec<usize>>),
}

fn prepare_logical(mut row: Fields, index: usize) -> Result<LogicalEvent, String> {
    let tag: Option<WireText> = get(&row, "type");
    let name = tag.as_ref().map(|t| String::from_utf16_lossy(&t.0)).unwrap_or_default();
    crate::session_generation::retired_syntax::stored_fields(&name, &row, None)?;
    let tag = tag.ok_or("missing event type")?;
    let known = known_event(&row, Some(&tag), index)?;
    if let Some(raw) = row.get("sourceEventSeqs").filter(|_| known) {
        let values: Vec<Box<RawValue>> =
            serde_json::from_str(raw.get()).map_err(|_| "invalid sourceEventSeqs")?;
        if values.iter().any(|n| uint(n).is_none()) {
            return Err("invalid SQLite source sequence".into());
        }
    }
    if let Some(raw) = row.get("surfaceOp").filter(|_| known) {
        if serde_json::from_str::<String>(raw.get()).ok().as_deref() != Some("append") {
            let op: Fields =
                serde_json::from_str(raw.get()).map_err(|_| "invalid surface operation")?;
            if op.len() != 3
                || get::<String>(&op, "op").as_deref() != Some("replace")
                || ["startSeq", "endSeq"]
                    .iter()
                    .any(|k| op.get(*k).and_then(|v| uint(v)).is_none())
            {
                return Err("invalid surface operation".into());
            }
        }
    }
    let record = event(&mut row, index, &name, known, logical_sources)?;
    Ok(LogicalEvent { row, name, known, record })
}

pub(crate) fn is_known_event_type(tag: &WireText) -> bool {
    KNOWN_SESSION_EVENT_TYPES.contains(&tag.0.as_slice())
}

fn known_event(row: &Fields, tag: Option<&WireText>, index: usize) -> Result<bool, String> {
    let known = tag.is_none_or(is_known_event_type);
    if !known && get::<bool>(row, "ignorable") != Some(true) {
        return Err(format!("unknown required Session event at seq {index}"));
    }
    Ok(known)
}

impl Replay {
    pub(crate) fn from_snapshot(mut snapshot: Snapshot) -> Self {
        snapshot.runtime_context.restore(snapshot.nodes.iter().rev().filter_map(|&seq| {
            serde_json::from_str(snapshot.events.get(seq)?.wire.get()).ok().map(|row| (seq, row))
        }));
        Self { snapshot, claim_discarded: false }
    }

    pub(crate) fn len(&self) -> usize {
        self.snapshot.events.len()
    }

    pub(crate) fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    pub(crate) fn into_snapshot(self) -> Snapshot {
        self.snapshot
    }

    pub(crate) fn logical_events(&self) -> Result<Vec<String>, String> {
        self.snapshot.stored_prefix(self.len())
    }

    /// Logical rows from `from` on (`logical_events()[from..]`).
    pub(crate) fn logical_events_from(&self, from: usize) -> Result<Vec<String>, String> {
        self.snapshot.stored_range(from, self.len())
    }

    pub(crate) fn inbox(&self) -> Result<&Inbox, String> {
        self.snapshot.inbox()
    }

    pub(crate) fn selected_model(&self) -> Result<Option<crate::wire_records::port_call_config_36dc490ab4d6::T_LlmCallConfig>, String> {
        self.snapshot.model.current()
    }

    pub(crate) fn accepted_prompt(&self, request_id: &WireText) -> bool {
        self.snapshot.prompts.accepted(request_id)
    }

    pub(crate) fn prompt_was_observed(&self, request_id: &WireText) -> bool {
        self.snapshot.prompts.was_observed(request_id)
    }

    pub(crate) fn can_continue_prompt(&self) -> bool {
        self.snapshot.prompts.can_continue()
    }

    pub(crate) fn has_title(&self) -> bool {
        self.snapshot.has_title()
    }

    pub(crate) fn request_history(&self, mode: crate::request_history::ToolUpdateMode) -> Result<crate::request_history::RequestHistory, String> {
        self.snapshot.request_history(mode)
    }

    pub(crate) fn turn_cursor(&self) -> (u64, Option<u64>, Option<u64>) {
        (self.snapshot.last_turn, self.snapshot.open_turn, self.snapshot.open_step)
    }

    pub(crate) fn oldest_retained_images(&self, count: u64) -> Result<Vec<ImageOffloadTarget>, String> {
        self.snapshot.oldest_retained_images(count)
    }

    pub(crate) fn working_directory(&self) -> Option<&WireText> {
        self.snapshot.working_directory.as_ref()
    }

    pub(crate) fn runtime_context_update(&self, directory: Option<&WireText>)
        -> Result<Option<crate::sqlite_sessions::SessionEventInput>, String>
    {
        let sections = directory.map(crate::runtime_context::Section::working_directory)
            .transpose()?.into_iter().collect();
        self.snapshot.runtime_context.project(sections)
    }

    /// The names of the system-prompt sections the log has admitted.
    /// The latest `request/header` header.
    pub(crate) fn request_header(&self) -> Option<&RawValue> {
        self.snapshot.request_header.as_deref()
    }

    /// The latest `request/context` data.
    pub(crate) fn request_context(&self) -> Option<&RawValue> {
        self.snapshot.request_context.as_deref()
    }

    pub(crate) fn admitted_system_sections(&self) -> std::collections::HashSet<String> {
        self.snapshot.system_prompt.section_names()
    }

    pub(crate) fn system_prompt_updates(
        &self,
        presentation: &crate::system_prompt::Presentation,
        position: (u64, u64),
    ) -> Result<Vec<crate::sqlite_sessions::SessionEventInput>, String> {
        let snapshot = &self.snapshot;
        // Released sessions written before the prompt owner was mounted may
        // have no protected head. V4 cannot insert one ahead of existing input.
        let nodes = &snapshot.nodes;
        let read = |seq: usize| -> Result<Fields, String> {
            serde_json::from_str(snapshot.events[seq].wire.get()).map_err(|error| error.to_string())
        };
        let is_system = |row: &Fields| get::<String>(row, "type").as_deref() == Some("system/message");
        let mut system_nodes = Vec::new();
        if let Some(&first) = nodes.first() {
            if !is_system(&read(first)?) {
                return Ok(Vec::new());
            }
        }
        if snapshot.system_prompt.needs_rebuild() {
            for &seq in nodes {
                let row = read(seq)?;
                if is_system(&row) {
                    let empty = snapshot.surface_message(seq)?.is_none();
                    system_nodes.push((seq as u64, empty));
                }
            }
        }
        snapshot.system_prompt.updates(presentation, position, nodes.is_empty(), system_nodes)
    }

    pub(crate) fn request_boundary(&self) -> crate::step_request::RequestBoundary<'_> {
        let snapshot = &self.snapshot;
        crate::step_request::RequestBoundary {
            next_seq: self.len(),
            surface_generation: snapshot.surface_generation,
            header: snapshot.request_header.as_deref(),
            context: snapshot.request_context.as_deref(),
            open_step: snapshot.open_turn.zip(snapshot.open_step),
        }
    }

    fn project_image_offload(&mut self, row: &Fields, name: &str) -> Result<(), String> {
        if name != "image/offload" {
            return Ok(());
        }
        let snapshot = &mut self.snapshot;
        let updates = image_projection::project(row, &snapshot.nodes,
            |seq| snapshot.events.get(seq).map(|event| event.wire.as_ref()),
            |seq| snapshot.projected_messages.get(&seq).map(Box::as_ref))?;
        snapshot.projected_messages.extend(updates);
        Ok(())
    }

    fn adopt(
        &mut self,
        row: &Fields,
        name: &str,
        tag: Option<&WireText>,
        record: (Event, bool, Option<Vec<usize>>),
    ) -> Result<(), String> {
        let index = self.len();
        let known = known_event(row, tag, index)?;
        let (event, inherited, sources) = record;
        surface::apply(&mut self.snapshot.nodes, row, name, known, index, sources.as_deref())?;
        self.project_image_offload(row, name)?;
        self.commit(row, name, event, inherited, sources.as_deref());
        Ok(())
    }

    fn commit(&mut self, row: &Fields, name: &str, event: Event, inherited: bool, sources: Option<&[usize]>) {
        let index = self.len();
        if inherited {
            self.snapshot.last_inherited = Some(index);
        }
        let snapshot = &mut self.snapshot;
        if name == "image/offload" || surface::role(name).is_some()
            && row.get("surfaceOp").is_some_and(|op| op.get().trim_start().starts_with('{'))
        {
            snapshot.surface_generation += 1;
        }
        match name {
            "request/header" => {
                snapshot.request_header = get::<Fields>(row, "data").and_then(|mut data| data.shift_remove("header"));
            }
            "request/context" => snapshot.request_context = row.get("data").cloned(),
            "turn/start" => {
                snapshot.open_turn = get::<Fields>(row, "data").and_then(|data| data.get("turn").and_then(|value| uint(value)));
                if let Some(turn) = snapshot.open_turn {
                    snapshot.last_turn = turn;
                }
                snapshot.open_step = None;
            }
            "step/start" => {
                let coordinates: Option<(u64, u64)> = get::<Fields>(row, "data").and_then(|data| {
                    Some((uint(data.get("turn")?)?, uint(data.get("step")?)?))
                });
                snapshot.open_step = coordinates.and_then(|(turn, step)| (Some(turn) == snapshot.open_turn).then_some(step));
            }
            "step/end" => snapshot.open_step = None,
            "turn/end" => {
                snapshot.open_turn = None;
                snapshot.open_step = None;
            }
            _ => {}
        }
        self.snapshot.model.apply(name, row);
        self.snapshot.prompts.apply(name, row, inherited);
        self.snapshot.system_prompt.observe(name, row);
        self.snapshot.runtime_context.observe(index, name, row, sources);
        if name == "workspace-root/change" {
            if let Some(cwd) = get::<Fields>(row, "data")
                .and_then(|data| get::<WireText>(&data, "cwd"))
                .filter(crate::session_files::absolute)
            {
                self.snapshot.working_directory = Some(cwd);
            }
        }
        self.snapshot.outline.apply(name, row, index);
        if name == "session/title" {
            self.snapshot.has_title = true;
        }
        if self.snapshot.inbox_error.is_none() {
            self.snapshot.inbox_error = self.snapshot.inbox.apply(name, row, index).err();
        }
        self.snapshot.events.push(event);
    }

    pub(crate) fn publish(&mut self, rows: Vec<Fields>) -> Result<(), String> {
        let needs_prior_nodes = rows.iter().any(|row| {
            row.get("surfaceOp").is_some_and(|op| op.get().starts_with('{'))
                || get::<String>(row, "type").as_deref() == Some("image/offload")
        });
        let mut nodes = if needs_prior_nodes { self.snapshot.nodes.clone() } else { Vec::new() };
        let mut updates = HashMap::<usize, Box<RawValue>>::new();
        let mut events: Vec<LogicalEvent> = Vec::with_capacity(rows.len());
        for (offset, row) in rows.into_iter().enumerate() {
            let seq = self.len() + offset;
            let event = prepare_logical(row, seq)?;
            surface::validate_live_data(&event.name, &event.row)?;
            surface::apply(
                &mut nodes, &event.row, &event.name, event.known, seq, event.record.2.as_deref(),
            )?;
            if event.name == "image/offload" {
                let projected = image_projection::project(&event.row, &nodes,
                    |seq| {
                        if seq < self.len() {
                            self.snapshot.events.get(seq).map(|event| event.wire.as_ref())
                        } else {
                            events.get(seq - self.len()).map(|event| event.record.0.wire.as_ref())
                        }
                    },
                    |seq| updates.get(&seq).or_else(|| self.snapshot.projected_messages.get(&seq)).map(Box::as_ref))?;
                updates.extend(projected);
            }
            events.push(event);
        }
        self.snapshot.projected_messages.extend(updates);
        if needs_prior_nodes {
            self.snapshot.nodes = nodes;
        } else {
            self.snapshot.nodes.extend(nodes);
        }
        // Offload projections were made above, against the batch's own rows;
        // projecting them again here would see the images already offloaded.
        for LogicalEvent { row, name, record: (event, inherited, sources), .. } in events {
            self.commit(&row, &name, event, inherited, sources.as_deref());
        }
        Ok(())
    }

    pub(crate) fn logical(&mut self, row: Fields) -> Result<(), String> {
        let seq = self.len();
        self.adopt_logical(prepare_logical(row, seq)?)
    }

    fn adopt_logical(&mut self, value: LogicalEvent) -> Result<(), String> {
        let seq = self.len();
        let LogicalEvent { row, name, known, record: (event, inherited, sources) } = value;
        surface::apply(&mut self.snapshot.nodes, &row, &name, known, seq, sources.as_deref())?;
        self.commit(&row, &name, event, inherited, sources.as_deref());
        Ok(())
    }

    pub(crate) fn finish_sqlite(
        self,
        seeded: bool,
        cut: u64,
        count: u64,
    ) -> Result<Snapshot, String> {
        check_sqlite_framing(self.snapshot.events.len(), self.snapshot.last_inherited, seeded, cut, count)?;
        Ok(self.snapshot)
    }
}

fn check_sqlite_framing(decoded: usize, marker: Option<usize>, seeded: bool, cut: u64, count: u64) -> Result<(), String> {
    if decoded as u64 != count || cut > count {
        return Err("SQLite segment is incomplete".into());
    }
    if (!seeded && cut != 0) || marker.map(|seq| seq as u64) != seeded.then_some(cut) {
        return Err("seeded header and inherited end-seed marker disagree".into());
    }
    Ok(())
}

/// A complete inline or archived SQLite read decodes every physical row before
/// checking seed framing and message attribution, then adopts the common surface.
/// Remember the first deferred error while decoding later rows in their source order.
#[derive(Default)]
pub(crate) struct CompleteSqliteRead {
    replay: Replay,
    decoded: usize,
    last_inherited: Option<usize>,
    source_error: Option<String>,
    adoption_error: Option<String>,
}

impl CompleteSqliteRead {
    pub(crate) fn logical(&mut self, row: Fields) -> Result<(), String> {
        let event = prepare_logical(row, self.decoded)?;
        if event.record.1 {
            self.last_inherited = Some(self.decoded);
        }
        self.decoded += 1;
        if event.known && self.source_error.is_none() {
            self.source_error = crate::session_generation::message_owners::source_of_accepted_row(
                &event.name, event.row.get("data").map(Box::as_ref),
            ).err();
        }
        if self.source_error.is_none() && self.adoption_error.is_none() {
            self.adoption_error = self.replay.adopt_logical(event).err();
        }
        Ok(())
    }

    pub(crate) fn finish_sqlite(self, seeded: bool, cut: u64, count: u64) -> Result<Snapshot, String> {
        check_sqlite_framing(self.decoded, self.last_inherited, seeded, cut, count)?;
        if let Some(error) = self.source_error.or(self.adoption_error) {
            return Err(error);
        }
        Ok(self.replay.snapshot)
    }
}

/// Incremental V2/V3 codec state for an already-framed historical stream.
pub(crate) struct HistoricalRows {
    version: u64,
    seeded: bool,
    events: Vec<String>,
    marker: Option<usize>,
    issue: Option<String>,
}

impl HistoricalRows {
    pub(crate) fn new(version: u64, seeded: bool) -> Self {
        Self { version, seeded, events: Vec::new(), marker: None, issue: None }
    }

    pub(crate) fn push(&mut self, row: Result<Fields, String>) -> Result<(), String> {
        let mut row = match row {
            Ok(row) => row,
            Err(error) => {
                self.issue.get_or_insert(error);
                return Ok(());
            }
        };
        let name = get::<WireText>(&row, "type")
            .map(|tag| String::from_utf16_lossy(&tag.0)).unwrap_or_default();
        let known = self.version == 2 || crate::session_generation::is_released_v3_event(&name);
        if self.version == 3 && matches!(name.as_str(), "tool/code-dispatch-start" | "tool/code-dispatch")
            && get::<bool>(&row, "ignorable") != Some(true)
        {
            return Err("V3 rejects a required retired dispatch event".into());
        }
        if let Some(issue) = &self.issue {
            return if name == "turn/end" { Err(issue.clone()) } else { Ok(()) };
        }
        match event(&mut row, self.events.len(), &name, known, physical_sources) {
            Ok((event, inherited, _)) => {
                if inherited { self.marker = Some(self.events.len()); }
                self.events.push(event.wire.get().to_owned());
            }
            Err(error) if name == "turn/end" => return Err(error),
            Err(error) => self.issue = Some(error),
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> Result<(Vec<String>, usize), String> {
        if self.seeded != self.marker.is_some() {
            return Err("Historical seeded header and inherited end-seed marker disagree".into());
        }
        Ok((self.events, self.marker.unwrap_or(0)))
    }
}

pub(crate) fn restore(
    bytes: &[u8],
    header_len: usize,
    committed: Option<usize>,
    seeded: bool,
) -> Result<Snapshot, String> {
    restore_with_cursor(bytes, header_len, committed, seeded).map(|(snapshot, _)| snapshot)
}

pub(crate) fn restore_with_cursor(
    bytes: &[u8],
    header_len: usize,
    committed: Option<usize>,
    seeded: bool,
) -> Result<(Snapshot, usize), String> {
    let mut replay = Replay::default();
    let mut issue = None;
    let mut count = 0;
    let mut has_inherited = false;
    let mut attribution_error = None;
    let mut adoption_error = None;
    let mut pos = header_len;
    let mut last_good = pos;
    for line in bytes[header_len..].split_inclusive(|&b| b == b'\n') {
        if line.last() != Some(&b'\n') {
            break;
        }
        pos += line.len();
        let source_line = String::from_utf8_lossy(line);
        let mut row: Fields = match serde_json::from_str(&source_line) {
            Ok(row) => row,
            Err(_) => {
                issue.get_or_insert_with(|| "unparsable committed event".to_string());
                continue;
            }
        };
        let tag = get::<WireText>(&row, "type");
        let name = tag
            .as_ref()
            .map(|v| String::from_utf16_lossy(&v.0))
            .unwrap_or_default();
        let turn_end = name == "turn/end";
        crate::session_generation::retired_syntax::stored_fields(&name, &row, Some(&source_line))?;
        if issue.is_some() && !turn_end {
            continue;
        }
        if turn_end {
            if let Some(err) = issue.take() {
                return Err(err);
            }
        }
        let known = tag.as_ref().is_none_or(is_known_event_type);
        match event(&mut row, count, &name, known, physical_sources) {
            Ok(record) => {
                count += 1;
                has_inherited |= record.1;
                if known && attribution_error.is_none() {
                    attribution_error = crate::session_generation::message_owners::source_of_accepted_row(
                        &name, row.get("data").map(Box::as_ref),
                    ).err();
                }
                if attribution_error.is_none() && adoption_error.is_none() {
                    adoption_error = replay.adopt(&row, &name, tag.as_ref(), record).err();
                }
                last_good = pos;
            }
            Err(e) if turn_end => return Err(e),
            Err(e) => {
                issue.get_or_insert(e);
            }
        }
    }
    if committed.is_some_and(|n| last_good < n) {
        return Err("complete Zstandard frames contain an incomplete or corrupt record".into());
    }
    if seeded != has_inherited {
        return Err("seeded header and inherited end-seed marker disagree".into());
    }
    // The released scanner finishes recovery before relationship validation.
    // Keep scanning later physical hard refusals after an adoption error.
    if let Some(error) = attribution_error.or(adoption_error) { return Err(error); }
    Ok((replay.snapshot, last_good))
}

#[cfg(test)]
mod publish_tests {
    use super::*;
    use serde_json::json;

    fn rows(values: &[serde_json::Value]) -> Vec<Fields> {
        values
            .iter()
            .map(|row| serde_json::from_value(row.clone()).unwrap())
            .collect()
    }

    /// An `image/offload` published after its image (the live append path)
    /// projects once: the image is offloaded, not refused as already
    /// offloaded; offloading it again is refused.
    #[test]
    fn published_image_offload_projects_once() {
        let image = json!({"type": "image", "attachment": {
            "attachmentId": "sha256:mock", "width": 2, "height": 3, "mediaType": "image/png"
        }});
        let mut replay = Replay::default();
        replay
            .publish(rows(&[json!({"type": "user/message", "seq": 0, "time": 1, "surfaceOp": "append",
                "data": {"role": "user", "id": "image", "source": {"kind": "user"}, "content": [image]}})]))
            .unwrap();
        let offload = json!({"type": "image/offload", "seq": 1, "time": 1,
            "data": {"targets": [{"seq": 0, "imageIndexes": [0]}]}});
        replay.publish(rows(&[offload])).unwrap();
        let projected = replay.snapshot.projected_messages.get(&0).expect("projected message");
        let message: serde_json::Value = serde_json::from_str(projected.get()).unwrap();
        assert_eq!(message["content"][0]["offloaded"], true, "{message}");
        let again = json!({"type": "image/offload", "seq": 2, "time": 1,
            "data": {"targets": [{"seq": 0, "imageIndexes": [0]}]}});
        assert!(replay.publish(rows(&[again])).is_err());
    }
}
