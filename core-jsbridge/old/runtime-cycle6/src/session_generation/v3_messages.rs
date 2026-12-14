//! Released V3 message-source, tool-result and content conversions.
use super::{is, namespaced, object, required, set, text};
use crate::{session_history::Fields, wire::WireText};
use serde_json::value::RawValue;

type Blocks = Vec<Box<RawValue>>;
const V3_BLOCK_TYPES: &[&str] = &[
    "text",
    "reasoning",
    "image",
    "file",
    "tool-call",
    "tool-result",
];
const SAME_PRODUCERS: &[&str] = &[
    "agent-instructions",
    "session-reference",
    "team-message",
    "goal",
    "skill-invocation",
    "skill-catalog",
    "coordinator",
    "subagent-report",
    "subagent-settled",
    "webhook",
    "agent-message",
    "model-selection",
    "plan-mode",
    "time-context",
    "tmux-context",
    "user-approval",
    "repeat-tool-reminder",
    "tool-cordis",
    "cordis-host-runner",
    "tool-goal",
    "tool-jobs",
    "hooks-codex",
    "hooks-claude-code",
    "schedule",
    "dsh-session-title-llm",
];

fn array(value: &RawValue, message: String) -> Result<Blocks, String> {
    if !value.get().trim_start().starts_with('[') {
        return Err(message);
    }
    serde_json::from_str(value.get()).map_err(|error| error.to_string())
}

pub(super) fn map_messages(
    event: &str,
    data: &mut Fields,
    mut visit: impl FnMut(&mut Fields) -> Result<(), String>,
) -> Result<(), String> {
    match event {
        "user/message" => visit(data),
        "developer/message" | "system/message" | "assistant/message" | "tool/result" => {
            let mut message = object(required(data, "message")?)
                .map_err(|_| format!("{event} requires a message"))?;
            visit(&mut message)?;
            set(data, "message", message)
        }
        "agent/inbox/spliced" | "session/title-llm-request" => {
            let key = if event == "agent/inbox/spliced" {
                "inserted"
            } else {
                "messages"
            };
            let list = array(
                required(data, key)?,
                format!("{event} requires message array"),
            )?;
            let messages = list
                .into_iter()
                .map(|raw| {
                    let mut message =
                        object(&raw).map_err(|_| format!("{event} requires message objects"))?;
                    visit(&mut message)?;
                    Ok(message)
                })
                .collect::<Result<Vec<_>, String>>()?;
            set(data, key, messages)
        }
        _ => Ok(()),
    }
}

fn producer(plugin: &WireText, system: bool) -> WireText {
    let name = String::from_utf16(&plugin.0).ok();
    let current = match name.as_deref() {
        Some("compact") => "compact-checkpoint",
        Some("tools-code-mode" | "tools-ptc") => "ptc-mode",
        Some("dsh-compaction-basic") => "compact-basic",
        Some("@deepseek-ai/dsh-system-prompt") if system => "system-prompt",
        Some("@deepseek-ai/dsh-system-prompt") => "runtime-context",
        Some(name) if SAME_PRODUCERS.contains(&name) => return plugin.clone(),
        _ => return namespaced("plugin:", plugin),
    };
    WireText::from(current)
}

fn rewrite_source(message: &mut Fields, seq: usize) -> Result<(), String> {
    let Some(source) = message
        .get("source")
        .filter(|value| value.get().trim_start().starts_with('{'))
    else {
        return Ok(());
    };
    let mut source = object(source)?;
    let kind = text(&source, "kind")
        .filter(|text| !text.0.is_empty())
        .ok_or_else(|| format!("message source at seq {seq} requires a nonempty kind"))?;
    if kind == WireText::from("plugin") {
        let plugin = text(&source, "plugin").ok_or_else(|| {
            format!("plugin source at seq {seq} is not canonical: plugin requires a string")
        })?;
        let name = producer(&plugin, is(message, "role", "system"));
        source.shift_remove("plugin");
        set(&mut source, "kind", name)?;
        set(message, "source", source)?;
    }
    Ok(())
}

fn lift_tool_result(data: &mut Fields, label: &str) -> Result<(), String> {
    let message = object(required(data, "message")?)?;
    if !is(&message, "role", "user") {
        return Ok(());
    }
    let invalid =
        || format!("{label} requires exactly one tool-result wrapper matching its tool source");
    let source_raw = required(&message, "source").map_err(|_| invalid())?;
    let source = object(source_raw).map_err(|_| invalid())?;
    let id = text(&message, "id")
        .filter(|id| !id.0.is_empty())
        .ok_or_else(&invalid)?;
    let call = text(&source, "callId")
        .filter(|id| !id.0.is_empty() && is(&source, "kind", "tool"))
        .ok_or_else(&invalid)?;
    let blocks = array(
        required(&message, "content").map_err(|_| invalid())?,
        invalid(),
    )?;
    let [wrapper] = blocks.as_slice() else {
        return Err(invalid());
    };
    let wrapper = object(wrapper).map_err(|_| invalid())?;
    if !is(&wrapper, "type", "tool-result") || text(&wrapper, "toolCallId").as_ref() != Some(&call)
    {
        return Err(invalid());
    }
    let is_error = wrapper
        .get("isError")
        .map(|value| {
            serde_json::from_str::<bool>(value.get())
                .map_err(|_| format!("{label} tool-result isError must be boolean"))
        })
        .transpose()?;
    let nested = array(
        required(&wrapper, "content")?,
        format!("{label} tool-result content must be an array"),
    )?;
    if nested
        .iter()
        .any(|block| object(block).is_ok_and(|block| is(&block, "type", "tool-result")))
    {
        return Err(format!(
            "{label} contains a nested tool-result unsupported by this converter"
        ));
    }
    let mut lifted = Fields::new();
    set(&mut lifted, "role", "tool")?;
    lifted.insert("source".into(), source_raw.to_owned());
    set(&mut lifted, "toolCallId", call)?;
    set(&mut lifted, "content", nested)?;
    if let Some(is_error) = is_error {
        set(&mut lifted, "isError", is_error)?;
    }
    set(&mut lifted, "id", id)?;
    for (owner, fields, reserved) in [
        ("message", message, &["id", "role", "source", "content"][..]),
        (
            "result",
            wrapper,
            &["type", "toolCallId", "content", "isError"][..],
        ),
    ] {
        let prefix = format!("plugin:{owner}:");
        for (key, value) in fields.into_entries() {
            if !reserved.iter().any(|name| key.0.iter().copied().eq(name.encode_utf16())) {
                lifted.insert(super::namespaced(&prefix, &key), value);
            }
        }
    }
    set(data, "message", lifted)
}

fn block_kind(value: WireText) -> WireText {
    let builtin =
        String::from_utf16(&value.0).is_ok_and(|tag| V3_BLOCK_TYPES.contains(&tag.as_str()));
    if builtin {
        value
    } else {
        namespaced("plugin:", &value)
    }
}

fn migrate_block(raw: &RawValue, label: &str) -> Result<Fields, String> {
    let invalid = || format!("{label} requires content blocks with string type tags");
    let mut block = object(raw).map_err(|_| invalid())?;
    let tag = text(&block, "type").ok_or_else(invalid)?;
    set(&mut block, "type", block_kind(tag))?;
    Ok(block)
}

fn content(fields: &mut Fields, key: &str, label: &str) -> Result<(), String> {
    let items = array(
        required(fields, key)?,
        format!("{label} content must be an array"),
    )?;
    let blocks = items
        .into_iter()
        .enumerate()
        .map(|(index, raw)| migrate_block(&raw, &format!("{label}[{index}]")))
        .collect::<Result<Vec<_>, _>>()?;
    set(fields, key, blocks)
}

fn stream(data: &mut Fields, label: &str) -> Result<(), String> {
    let Some(stream) = data
        .get("stream")
        .filter(|value| value.get().trim_start().starts_with('['))
    else {
        return Ok(());
    };
    let mut entries = array(stream, format!("{label}.stream must be an array"))?;
    for (index, entry) in entries.iter_mut().enumerate() {
        let Ok(mut entry_object) = object(entry) else {
            continue;
        };
        if !is(&entry_object, "type", "chunk") {
            continue;
        }
        let Some(mut chunk) = entry_object
            .get("chunk")
            .and_then(|value| object(value).ok())
        else {
            continue;
        };
        let label = format!("{label}.stream[{index}]");
        if is(&chunk, "type", "block-end") {
            let block = migrate_block(required(&chunk, "block")?, &format!("{label}.block"))?;
            set(&mut chunk, "block", block)?;
        } else if is(&chunk, "type", "block-start") {
            let kind = text(&chunk, "blockType")
                .ok_or_else(|| format!("{label} blockType must be a string"))?;
            set(&mut chunk, "blockType", block_kind(kind))?;
        } else {
            continue;
        }
        set(&mut entry_object, "chunk", chunk)?;
        *entry =
            serde_json::value::to_raw_value(&entry_object).map_err(|error| error.to_string())?;
    }
    set(data, "stream", entries)
}

pub(super) fn convert_messages(
    row: &mut Fields,
    event: &str,
    source_seq: usize,
    target_seq: usize,
) -> Result<(), String> {
    let data = required(row, "data")?;
    if !data.get().trim_start().starts_with('{') {
        return Ok(());
    }
    let mut data = object(data)?;
    let label = format!("format v3 {event} at seq {target_seq}");
    map_messages(event, &mut data, |message| {
        rewrite_source(message, source_seq)
    })?;
    if event == "tool/result" {
        lift_tool_result(&mut data, &label)?;
    }
    map_messages(event, &mut data, |message| {
        content(message, "content", &label)
    })?;
    match event {
        "compaction/summary" => {
            content(&mut data, "summary", &format!("{label}.summary"))?;
            if data.contains_key("rawOutput") {
                content(&mut data, "rawOutput", &format!("{label}.rawOutput"))?;
            }
        }
        "tool/ptc-dispatch" => content(&mut data, "content", &format!("{label}.content"))?,
        "team/message/queued" => {
            if let Some(mut message) = data.get("message").and_then(|value| object(value).ok()) {
                content(&mut message, "content", &label)?;
                set(&mut data, "message", message)?;
            }
        }
        "request/header" => {
            if let Some(header) = data.get("header").and_then(|value| object(value).ok()) {
                if let Some(tools) = header
                    .get("tools")
                    .filter(|value| value.get().trim_start().starts_with('['))
                {
                    for (index, tool) in
                        array(tools, format!("{label}.header.tools must be an array"))?
                            .into_iter()
                            .enumerate()
                    {
                        if object(&tool).is_ok_and(|tool| tool.contains_key("deferLoading")) {
                            return Err(format!("{label}.header.tools[{index}] contains deferLoading, which is only defined in V4"));
                        }
                    }
                }
            }
        }
        "assistant/message" | "assistant/attempt" => stream(&mut data, &label)?,
        _ => {}
    }
    set(row, "data", data)
}
