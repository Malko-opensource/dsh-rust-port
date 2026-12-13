//! Semantic search documents of one Session log (`session-query`
//! `extraction.ts`, `documents.ts`) and the SQLite text helpers of
//! `session-query-sqlite/src/query.ts` (`sanitizeFtsText`, `quoteFtsData`,
//! `makeSnippet`, `normalizeMarkedText`).
use crate::wire::{json_kind, JsonKind};
use serde::Deserialize;
use serde_json::value::RawValue;
use std::collections::{HashMap, HashSet};

/// Collision-free marker inserted before an FTS5 match by `highlight()`.
pub const FTS_HIGHLIGHT_START: char = '\u{FDD0}';
/// Collision-free marker inserted after an FTS5 match by `highlight()`.
pub const FTS_HIGHLIGHT_END: char = '\u{FDD1}';

/// One searchable event (`SessionEventSearchDocument`).
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub seq: u64,
    pub event_type: String,
    pub time: f64,
    pub surface: &'static str,
    pub text: String,
}

/// JavaScript `String.prototype.trim` / `\s` whitespace.
pub fn js_space(c: char) -> bool {
    matches!(c, '\u{9}' | '\u{a}' | '\u{b}' | '\u{c}' | '\u{d}' | ' ' | '\u{a0}' | '\u{1680}'
        | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

type Raw = Option<Box<RawValue>>;

#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type")]
    kind: Box<RawValue>,
    seq: f64,
    time: f64,
    #[serde(default)]
    data: Raw,
    #[serde(default, rename = "surfaceOp")]
    surface_op: Raw,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Block {
    #[serde(rename = "type")]
    kind: Raw,
    text: Raw,
    name: Raw,
    arguments: Raw,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Message {
    content: Vec<Block>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Failure {
    name: Raw,
    code: Raw,
    message: Raw,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Todo {
    status: Raw,
    content: Raw,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Reason {
    kind: Raw,
    error: Option<Failure>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Data {
    content: Raw,
    message: Raw,
    name: Raw,
    arguments: Raw,
    error: Raw,
    todos: Raw,
    reason: Raw,
}

/// Decode an optional nested value leniently; a shape the extractor does not know contributes nothing.
fn nested<T: serde::de::DeserializeOwned + Default>(raw: &Raw) -> T {
    raw.as_ref().and_then(|raw| serde_json::from_str(raw.get()).ok()).unwrap_or_default()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Replace {
    op: String,
    start_seq: f64,
    end_seq: f64,
}

/// A JSON string value as text (unpaired UTF-16 becomes U+FFFD); anything else is empty.
fn text(raw: &Raw) -> String {
    match raw {
        Some(raw) if json_kind(raw) == JsonKind::Text => crate::js_text::from_json(raw)
            .map(|units| String::from_utf16_lossy(&units))
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn js_trim(value: &str) -> &str {
    value.trim_matches(js_space)
}

/// `joinText`.
fn join(parts: impl IntoIterator<Item = String>) -> String {
    parts
        .into_iter()
        .filter_map(|part| {
            let trimmed = js_trim(&part);
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `contentText` / `blockText`: reasoning and unknown blocks contribute nothing.
fn content_text(blocks: &[Block]) -> String {
    join(blocks.iter().flat_map(|block| match text(&block.kind).as_str() {
        "text" => vec![text(&block.text)],
        "tool-call" => vec![text(&block.name), text(&block.arguments)],
        _ => Vec::new(),
    }))
}

/// `extractSessionEventText`.
fn extract(kind: &str, data: &Data) -> String {
    let blocks = |raw: &Raw| nested::<Vec<Block>>(raw);
    match kind {
        "user/message" => content_text(&blocks(&data.content)),
        "assistant/message" => content_text(&nested::<Message>(&data.message).content),
        "tool/call" => join([text(&data.name), text(&data.arguments)]),
        "tool/result" => {
            let error: Failure = nested(&data.error);
            join([
                content_text(&nested::<Message>(&data.message).content),
                text(&error.name),
                text(&error.code),
            ])
        }
        "todo/write" => join(nested::<Vec<Todo>>(&data.todos).iter().flat_map(|todo| [text(&todo.status), text(&todo.content)])),
        "turn/end" => {
            let reason: Reason = nested(&data.reason);
            match text(&reason.kind).as_str() {
                "error" => join(["error".to_string(), reason.error.map(|e| text(&e.message)).unwrap_or_default()]),
                kind @ ("aborted" | "max-tokens" | "interrupted") => kind.to_string(),
                _ => String::new(),
            }
        }
        _ => String::new(),
    }
}

/// Message events that occupy the conversation surface.
fn is_surface_message(kind: &str) -> bool {
    matches!(
        kind,
        "system/message" | "developer/message" | "user/message" | "assistant/message" | "tool/result"
    )
}

/// `buildSessionEventSearchDocuments`: searchable documents in seq order,
/// each classified `current`, `shadowed` or `log-only` (`classifySurface`).
pub fn build<'a>(events: impl IntoIterator<Item = &'a RawValue>) -> Result<Vec<Document>, String> {
    let mut nodes: Vec<u64> = Vec::new();
    let mut shadowed: HashSet<u64> = HashSet::new();
    let mut parsed = Vec::new();
    for raw in events {
        let event: Event = serde_json::from_str(raw.get()).map_err(|e| e.to_string())?;
        let kind = text(&Some(event.kind.clone()));
        let seq = event.seq as u64;
        if is_surface_message(&kind) {
            match &event.surface_op {
                Some(op) if json_kind(op) == JsonKind::Text => {
                    if text(&event.surface_op) == "append" {
                        nodes.push(seq);
                    }
                }
                Some(op) if json_kind(op) == JsonKind::Object => {
                    let replace: Replace = serde_json::from_str(op.get()).map_err(|e| e.to_string())?;
                    let position = |n: f64| nodes.iter().position(|node| *node as f64 == n);
                    match (replace.op.as_str(), position(replace.start_seq), position(replace.end_seq)) {
                        ("replace", Some(first), Some(last)) if first <= last => {
                            shadowed.extend(nodes.splice(first..=last, std::iter::once(seq)));
                        }
                        _ => {
                            return Err("invalid session surface: replacement refers to a missing surface node".into())
                        }
                    }
                }
                _ => {}
            }
        }
        parsed.push((event, kind, seq));
    }
    let current: HashMap<u64, ()> = nodes.into_iter().map(|seq| (seq, ())).collect();
    let mut documents = Vec::new();
    for (event, kind, seq) in parsed {
        let data: Data = nested(&event.data);
        let text = extract(&kind, &data);
        if text.is_empty() {
            continue;
        }
        let surface = if shadowed.contains(&seq) {
            "shadowed"
        } else if current.contains_key(&seq) {
            "current"
        } else {
            "log-only"
        };
        documents.push(Document { seq, event_type: kind, time: event.time, surface, text });
    }
    Ok(documents)
}

/// `sanitizeFtsText`.
pub fn sanitize(text: &str) -> String {
    text.chars()
        .map(|c| if c == '\0' || c == FTS_HIGHLIGHT_START || c == FTS_HIGHLIGHT_END { '\u{FFFD}' } else { c })
        .collect()
}

/// `quoteFtsData`.
pub fn quote(query: &str) -> String {
    format!("\"{}\"", query.replace('"', "\"\""))
}

/// `normalizeMarkedText`.
fn normalize_marked(marked: &str) -> (Vec<char>, usize) {
    let mut characters: Vec<char> = Vec::new();
    let mut match_start = None;
    for c in marked.chars() {
        if c == FTS_HIGHLIGHT_START {
            match_start.get_or_insert(characters.len());
            continue;
        }
        if c == FTS_HIGHLIGHT_END {
            continue;
        }
        if js_space(c) {
            if characters.last().is_some_and(|last| *last != ' ') {
                characters.push(' ');
            }
        } else {
            characters.push(c);
        }
    }
    if characters.last() == Some(&' ') {
        characters.pop();
    }
    (characters, match_start.unwrap_or(0))
}

/// `makeSnippet`: a whitespace-normalized excerpt of at most `max_chars` code points.
pub fn snippet(marked: &str, max_chars: usize) -> String {
    let (characters, match_start) = normalize_marked(marked);
    if characters.len() <= max_chars {
        return characters.into_iter().collect();
    }
    if max_chars == 1 {
        return "…".into();
    }
    let matched = match_start.min(characters.len() - 1);
    let mut start = matched.saturating_sub(max_chars / 3);
    let prefix = if start > 0 { 1 } else { 0 };
    let mut suffix = 1;
    let mut content = max_chars as isize - prefix - suffix;
    if content < 1 {
        start = matched;
        suffix = 0;
        content = max_chars as isize - prefix - suffix;
    } else if matched as isize >= start as isize + content {
        start = (matched as isize - content + 1) as usize;
    }
    let content = content.max(0) as usize;
    let mut end = characters.len().min(start + content);
    let mut content = content;
    if end == characters.len() {
        suffix = 0;
        content = max_chars - prefix as usize;
        start = end.saturating_sub(content);
    }
    end = characters.len().min(start + content);
    let mut out = String::new();
    if prefix > 0 {
        out.push('…');
    }
    out.extend(&characters[start..end]);
    if suffix > 0 {
        out.push('…');
    }
    out
}
