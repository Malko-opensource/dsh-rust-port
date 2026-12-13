//! Read-time validation of append and replace markers. A replacement shadows model input;
//! the original append events remain available to the human transcript.
use super::{get, uint, Fields};
use crate::wire::WireText;
use serde_json::value::RawValue;
use std::collections::HashSet;

fn text(row: &Fields, key: &str) -> Option<WireText> {
    get::<WireText>(row, key).filter(|s| !s.0.is_empty())
}
fn number(row: &Fields, key: &str) -> Option<u64> {
    row.get(key).and_then(|n| uint(n))
}
pub(super) fn role(name: &str) -> Option<&'static str> {
    match name {
        "system/message" => Some("system"),
        "developer/message" => Some("developer"),
        "user/message" => Some("user"),
        "assistant/message" => Some("assistant"),
        "tool/result" => Some("tool"),
        _ => None,
    }
}
fn inspect_blocks(message: &Fields, role: &str) -> Result<(), String> {
    let blocks: Vec<Box<RawValue>> =
        get(message, "content").ok_or("message requires content array")?;
    for block in blocks {
        let Ok(fields) = serde_json::from_str::<Fields>(block.get()) else {
            continue;
        };
        match get::<String>(&fields, "type").as_deref() {
            Some("tool-result") => {
                return Err("retired tool-result wrapper in current session".into())
            }
            Some("tool-addition" | "tool-removal") if role != "developer" => {
                return Err("tool changes require a developer message".into())
            }
            Some("tool-addition" | "tool-removal") if text(&fields, "toolName").is_none() => {
                return Err("missing tool change name".into())
            }
            _ => {}
        }
    }
    Ok(())
}
pub(super) fn validate_live_data(name: &str, row: &Fields) -> Result<(), String> {
    match name {
        "request/header" => {
            let header = get::<Fields>(row, "data").and_then(|data| get::<Fields>(&data, "header"))
                .ok_or("request/header requires a header object")?;
            if get::<Vec<Box<RawValue>>>(&header, "tools").is_some_and(|tools| tools.is_empty()) {
                return Err("request/header must omit empty tools".into());
            }
            if get::<Fields>(&header, "adapterDefaults").is_some_and(|defaults| defaults.is_empty()) {
                return Err("request/header must omit empty adapterDefaults".into());
            }
        }
        "tool/result" => {
            let data = get::<Fields>(row, "data").ok_or("tool/result requires a data object")?;
            if data.contains_key("error")
                && get::<Fields>(&data, "message").and_then(|message| get::<bool>(&message, "isError"))
                    != Some(true)
            {
                return Err("tool/result error requires message.isError".into());
            }
        }
        "developer/message" => {
            let data = get::<Fields>(row, "data").ok_or("developer/message requires data")?;
            let message = get::<Fields>(&data, "message").ok_or("developer/message requires a message")?;
            let blocks = get::<Vec<Box<RawValue>>>(&message, "content")
                .ok_or("developer/message requires content")?;
            let mut has_additions = false;
            for item in blocks {
                let Ok(block) = serde_json::from_str::<Fields>(item.get()) else { continue };
                let tag = get::<String>(&block, "type");
                if !matches!(tag.as_deref(), Some("tool-addition" | "tool-removal")) {
                    continue;
                }
                if tag.as_deref() == Some("tool-addition") {
                    has_additions = true;
                    if block.contains_key("tool") {
                        return Err("tool-addition must omit inline tool definitions".into());
                    }
                }
            }
            let header_matches = if has_additions {
                number(&data, "headerSeq").is_some()
            } else {
                !data.contains_key("headerSeq")
            };
            if !header_matches {
                return Err("developer/message requires headerSeq exactly for tool additions".into());
            }
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn message(name: &str, role: &str, row: &Fields) -> Result<(), String> {
    let data: Fields = get(row, "data").ok_or("message requires data")?;
    let nested;
    let msg = if role == "user" {
        &data
    } else {
        nested = get::<Fields>(&data, "message").ok_or("missing message")?;
        &nested
    };
    let source: Fields = get(msg, "source").ok_or("message requires source")?;
    let source_kind = text(&source, "kind").ok_or("message requires a producer-owned source")?;
    let kind = String::from_utf16_lossy(&source_kind.0);
    if text(msg, "id").is_none()
        || get::<String>(msg, "role").as_deref() != Some(role)
        || kind == "plugin"
    {
        return Err(format!("invalid {name} message id, role or source"));
    }
    match role {
        "system" if kind != "system-prompt" => {
            return Err("system message requires system-prompt source".into())
        }
        "assistant"
            if kind != "model"
                || text(&source, "provider").is_none()
                || text(&source, "model").is_none()
                || number(&data, "turn").is_none()
                || number(&data, "step").is_none()
                || !data.get("stream").is_some_and(|v| v.get().starts_with('[')) =>
        {
            return Err("invalid assistant settlement or model source".into())
        }
        "tool"
            if kind != "tool"
                || text(&source, "callId").is_none()
                || text(&source, "callId") != text(msg, "toolCallId") =>
        {
            return Err("invalid tool message call id".into())
        }
        _ => {}
    }
    inspect_blocks(msg, role)
}

pub(super) fn apply(
    nodes: &mut Vec<usize>,
    row: &Fields,
    name: &str,
    known: bool,
    seq: usize,
    sources: Option<&[usize]>,
) -> Result<(), String> {
    let Some(role) = role(name) else {
        if known && (row.contains_key("surfaceOp") || sources.is_some()) {
            return Err("unexpected surface marker".into());
        }
        return Ok(());
    };
    message(name, role, row)?;
    if sources.is_some_and(|s| s.is_empty() || role == "assistant") {
        return Err("invalid message sourceEventSeqs".into());
    }
    if get::<String>(row, "surfaceOp").as_deref() == Some("append") {
        nodes.push(seq);
        return Ok(());
    }
    let op: Fields = get(row, "surfaceOp").ok_or("message requires a surface operation")?;
    if op.len() != 3 || get::<String>(&op, "op").as_deref() != Some("replace") {
        return Err("invalid replacement operation".into());
    }
    let find = |k| {
        number(&op, k)
            .and_then(|n| nodes.iter().position(|i| *i as u64 == n))
            .ok_or("replacement refers to a missing surface node")
    };
    let (first, last) = (find("startSeq")?, find("endSeq")?);
    let supplied: HashSet<_> = sources.unwrap_or_default().iter().copied().collect();
    if first > last || !nodes[first..=last].iter().all(|n| supplied.contains(n)) {
        return Err("replacement does not cover the shadowed surface range".into());
    }
    nodes.splice(first..=last, std::iter::once(seq));
    Ok(())
}
