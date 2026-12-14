use super::{
    is,
    legacy_dispositions::{CONTENT_KINDS, SOURCE_KINDS, SURFACE_TYPES, V2},
    object, read, required, set, text,
    v4_admission::{child, count, nonempty},
    Fields, RawValue, WireText,
};
use crate::session_files::Header;
use serde::Serialize;
use std::collections::HashSet;

pub(super) fn fields(
    value: &Fields,
    required: &[&str],
    optional: &[&str],
    subject: &str,
) -> Result<(), String> {
    if let Some(key) = required.iter().find(|key| !value.contains_key(**key)) {
        return Err(format!("{subject} lacks {key}"));
    }
    if let Some(key) = value.unexpected(required, optional) {
        return Err(format!("{subject} has unexpected field {}", String::from_utf16_lossy(&key.0)));
    }
    Ok(())
}

fn assert_content(container: &Fields, key: &str) -> Result<(), String> {
    let mut pending: Vec<Box<RawValue>> = read(container, key)?;
    while let Some(block) = pending.pop() {
        let block = object(&block)?;
        let kind: String = read(&block, "type")?;
        if !CONTENT_KINDS.contains(&kind.as_str()) {
            return Err(format!("V2 cannot safely transform content kind {kind}"));
        }
        match kind.as_str() {
            "text" | "reasoning" => {
                let _: WireText = read(&block, "text")?;
            }
            "tool-call" => {
                nonempty(&block, "id")?;
                nonempty(&block, "name")?;
                let _: WireText = read(&block, "arguments")?;
            }
            "tool-result" => {
                nonempty(&block, "toolCallId")?;
                if block.contains_key("isError") {
                    let _: bool = read(&block, "isError")?;
                }
                pending.extend(read::<Vec<Box<RawValue>>>(&block, "content")?);
            }
            "file" => {
                fields(&block, &["type", "attachment"], &[], "V2 file")?;
                let attachment = child(&block, "attachment")?;
                fields(
                    &attachment,
                    &["attachmentId", "name", "bytes"],
                    &[],
                    "V2 file attachment",
                )?;
                nonempty(&attachment, "attachmentId")?;
                let _: WireText = read(&attachment, "name")?;
                count(&attachment, "bytes")?;
            }
            "image" => {
                child(&block, "attachment")?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn assert_feedback(name: &str, data: &Fields) -> Result<(), String> {
    if name == "feedback/message-delete" {
        fields(data, &["sessionId", "messageId"], &[], name)?;
        let _: WireText = read(data, "messageId")?;
    } else {
        fields(data, &["sessionId", "item"], &[], name)?;
        let item = child(data, "item")?;
        fields(
            &item,
            &["messageId", "rating", "version", "createdAt", "updatedAt"],
            &["note"],
            name,
        )?;
        let _: WireText = read(&item, "messageId")?;
        let _: WireText = read(&item, "version")?;
        if !is(&item, "rating", "positive") && !is(&item, "rating", "negative") {
            return Err("V2 feedback rating is invalid".into());
        }
        if item.contains_key("note") {
            let _: WireText = read(&item, "note")?;
        }
        count(&item, "createdAt")?;
        count(&item, "updatedAt")?;
    }
    let _: WireText = read(data, "sessionId")?;
    Ok(())
}

fn assert_surface(row: &Fields, kind: &str, seq: usize) -> Result<(), String> {
    if !is(row, "surfaceOp", "append") {
        let replace = child(row, "surfaceOp")?;
        fields(
            &replace,
            &["op", "start", "end"],
            &[],
            "V2 surface replacement",
        )?;
        if !is(&replace, "op", "replace")
            || count(&replace, "start")? >= seq as u64
            || count(&replace, "end")? >= seq as u64
        {
            return Err("Invalid V2 replacement coordinates".into());
        }
    }
    if let Some(raw) = row.get("sourceEventSeqs") {
        if kind == "assistant/message"
            || crate::session_history::logical_sources(raw, seq)?.is_empty()
        {
            return Err("Invalid V2 surface sourceEventSeqs".into());
        }
    }
    Ok(())
}

fn assert_request(data: &Fields) -> Result<(), String> {
    let header = child(data, "header")?;
    fields(
        &header,
        &["config"],
        &["adapterDefaults", "system", "tools"],
        "V2 request header",
    )?;
    let config = child(&header, "config")?;
    fields(
        &config,
        &["provider", "model"],
        &["reasoningEffort", "temperature", "maxTokens", "stop"],
        "V2 request config",
    )?;
    nonempty(&config, "provider")?;
    nonempty(&config, "model")?;
    if config.contains_key("reasoningEffort") {
        nonempty(&config, "reasoningEffort")?;
    }
    if config.contains_key("temperature") && !read::<f64>(&config, "temperature")?.is_finite() {
        return Err("V2 request temperature must be finite".into());
    }
    if config.contains_key("maxTokens") && count(&config, "maxTokens")? == 0 {
        return Err("V2 maxTokens must be positive".into());
    }
    if config.contains_key("stop") {
        let _: Vec<WireText> = read(&config, "stop")?;
    }
    if header.contains_key("system") {
        let _: WireText = read(&header, "system")?;
    }
    if header.contains_key("adapterDefaults") {
        let defaults = child(&header, "adapterDefaults")?;
        let names = ["reasoningEffort", "maxTokens"];
        fields(&defaults, &[], &names, "V2 adapter defaults")?;
        for key in names {
            if defaults.contains_key(key) && (!config.contains_key(key) || read::<bool>(&defaults, key) != Ok(true)) {
                return Err("V2 adapter default requires a true marker and config value".into());
            }
        }
    }
    if header.contains_key("tools") {
        for raw in read::<Vec<Box<RawValue>>>(&header, "tools")? {
            let tool = object(&raw)?;
            fields(
                &tool,
                &["name", "description", "parameters"],
                &[],
                "V2 tool schema",
            )?;
            nonempty(&tool, "name")?;
            let _: WireText = read(&tool, "description")?;
            child(&tool, "parameters")?;
        }
    }
    Ok(())
}

fn assert_stream(data: &Fields) -> Result<(), String> {
    for raw in read::<Vec<Box<RawValue>>>(data, "stream")? {
        let entry = object(&raw)?;
        if !is(&entry, "type", "chunk") {
            continue;
        }
        let chunk = child(&entry, "chunk")?;
        if is(&chunk, "type", "block-start") {
            let kind: String = read(&chunk, "blockType")?;
            if !CONTENT_KINDS.contains(&kind.as_str()) {
                return Err("V2 cannot safely transform the stream content kind".into());
            }
        } else if is(&chunk, "type", "block-end") {
            let mut contents = Fields::new();
            set(&mut contents, "content", [required(&chunk, "block")?])?;
            assert_content(&contents, "content")?;
        }
    }
    Ok(())
}

fn inspect(
    row: &Fields,
    name: &str,
    data: &mut Fields,
    seq: usize,
    ids: &mut HashSet<WireText>,
) -> Result<(), String> {
    let surface = SURFACE_TYPES.contains(&name);
    fields(
        row,
        &["type", "seq", "time", "data"],
        if surface {
            &["ignorable", "sourceEventSeqs", "surfaceOp"]
        } else {
            &["ignorable"]
        },
        name,
    )?;
    if count(row, "seq")? != seq as u64 {
        return Err("V2 source events must be dense".into());
    }
    let time: f64 = read(row, "time")?;
    if crate::session_files::format_count(time.abs()).is_none()
        || (time == 0.0 && time.is_sign_negative())
    {
        return Err("V2 event time must be a safe integer".into());
    }
    if row.contains_key("ignorable") && read::<bool>(row, "ignorable") != Ok(true) {
        return Err("V2 ignorable must be true when present".into());
    }
    if surface {
        assert_surface(row, name, seq)?;
    }
    if matches!(name, "feedback/message-put" | "feedback/message-delete") {
        return assert_feedback(name, data);
    }
    let (_, required, optional) = V2
        .iter()
        .find(|(kind, _, _)| *kind == name)
        .ok_or_else(|| format!("V2 cannot safely transform unclassified event {name}"))?;
    fields(data, required, optional, name)?;
    if matches!(name, "assistant/message" | "assistant/attempt") {
        if count(data, "turn")? == 0 || count(data, "step")? == 0 {
            return Err("V2 assistant coordinates must be positive".into());
        }
        assert_stream(data)?;
    }
    super::v3_messages::map_messages(name, data, |message| {
        let source = child(message, "source")?;
        let kind: String = read(&source, "kind")?;
        if !SOURCE_KINDS.contains(&kind.as_str()) {
            return Err(format!("V2 cannot safely transform message source {kind}"));
        }
        if kind == "agent-message" {
            fields(
                &source,
                &["kind", "form", "senderSessionId"],
                &[],
                "V2 agent-message source",
            )?;
            if !is(&source, "form", "relay") {
                return Err("V2 agent-message source requires relay form".into());
            }
            nonempty(&source, "senderSessionId")?;
        }
        let _: WireText = read(message, "role")?;
        assert_content(message, "content")?;
        ids.insert(nonempty(message, "id")?);
        Ok(())
    })?;
    match name {
        "request/header" => assert_request(data)?,
        "tool/code-dispatch" => assert_content(data, "content")?,
        "team/message/queued" => assert_content(&child(data, "message")?, "content")?,
        "compaction/summary" => {
            assert_content(data, "summary")?;
            if data.contains_key("rawOutput") {
                assert_content(data, "rawOutput")?;
            }
        }
        "session/end-seed"
            if data.contains_key("inherited") && read::<bool>(data, "inherited") != Ok(true) =>
        {
            return Err("V2 session/end-seed inherited must be true".into());
        }
        _ => {}
    }
    Ok(())
}

fn event(event: &str) -> Result<(Fields, String, Fields), String> {
    let raw: Box<RawValue> = serde_json::from_str(event).map_err(|error| error.to_string())?;
    let row = object(&raw)?;
    let kind = read(&row, "type")?;
    let data = child(&row, "data")?;
    Ok((row, kind, data))
}

pub(crate) fn assert_v2_rows(events: &[String]) -> Result<(), String> {
    for (seq, raw) in events.iter().enumerate() {
        let (row, kind, mut data) = event(raw)?;
        inspect(&row, &kind, &mut data, seq, &mut HashSet::new())?;
    }
    Ok(())
}

#[derive(Default)]
struct Prompt {
    step: Option<(u64, u64)>,
    head: Option<usize>,
    text: Vec<u16>,
    generated_ids: HashSet<WireText>,
    source_ids: HashSet<WireText>,
}

impl Prompt {
    fn emit(
        &mut self,
        prompt: WireText,
        header: &Header,
        anchor: &Fields,
        kind: &str,
        source_seq: usize,
        output: &mut Vec<String>,
    ) -> Result<(), String> {
        let (turn, step) = self.step.ok_or("Changed V2 prompt outside an open step")?;
        let identity =
            serde_json::to_vec(&("session-format-v2-to-v3", &header.id, source_seq, kind))
                .map_err(|error| error.to_string())?;
        let id = format!("v2-to-v3-system-{}", crate::digest::hex_sha256(&identity));
        let id = WireText::from(id.as_str());
        if self.source_ids.contains(&id) || !self.generated_ids.insert(id.clone()) {
            return Err("Generated V2 system message identity collides".into());
        }
        #[derive(Serialize)]
        struct Block<'a> {
            #[serde(rename = "type")]
            kind: &'static str,
            text: &'a WireText,
        }
        let content = if prompt.0.is_empty() {
            Vec::new()
        } else {
            vec![Block {
                kind: "text",
                text: &prompt,
            }]
        };
        let mut message = Fields::new();
        set(&mut message, "id", id)?;
        set(&mut message, "role", "system")?;
        set(
            &mut message,
            "source",
            serde_json::json!({"kind":"plugin","plugin":"@deepseek-ai/dsh-system-prompt"}),
        )?;
        set(&mut message, "content", content)?;
        let mut data = Fields::new();
        set(&mut data, "turn", turn)?;
        set(&mut data, "step", step)?;
        set(&mut data, "message", message)?;
        let seq = output.len();
        let mut row = Fields::new();
        set(&mut row, "type", "system/message")?;
        set(&mut row, "seq", seq)?;
        set(&mut row, "time", required(anchor, "time")?)?;
        set(&mut row, "data", data)?;
        if let Some(head) = self.head {
            set(
                &mut row,
                "surfaceOp",
                serde_json::json!({"op":"replace","startSeq":head,"endSeq":head}),
            )?;
            set(&mut row, "sourceEventSeqs", [head])?;
        } else {
            set(&mut row, "surfaceOp", "append")?;
        }
        output.push(serde_json::to_string(&row).map_err(|error| error.to_string())?);
        self.head = Some(seq);
        self.text = prompt.0;
        Ok(())
    }
}

pub(crate) fn convert_v2_rows(
    header: &Header,
    source_cut: usize,
    events: &[String],
) -> Result<(Vec<String>, usize), String> {
    if header.stored_version != 2 {
        return Err("Expected a V2 Session for V3 conversion".into());
    }
    let mut output = Vec::with_capacity(events.len());
    let mut mapping = Vec::with_capacity(events.len());
    let mut prompt = Prompt::default();
    let mut cut = (!header.seeded).then_some(0);
    let mut old_cut = cut;
    let mut foreign_delivery = None;
    let mut ids = HashSet::new();

    for (seq, raw) in events.iter().enumerate() {
        let (mut row, kind, mut data) = event(raw)?;
        inspect(&row, &kind, &mut data, seq, &mut ids)?;
        if !ids.is_disjoint(&prompt.generated_ids) {
            return Err("V2 message identity collides with a generated system message".into());
        }
        prompt.source_ids.extend(ids.drain());
        if kind == "request/header" {
            let mut request = child(&data, "header")?;
            let next = text(&request, "system").unwrap_or_else(|| WireText::from(""));
            if next.0 != prompt.text {
                prompt.emit(next, header, &row, &kind, seq, &mut output)?;
            }
            request.shift_remove("system");
            if read::<Vec<Box<RawValue>>>(&request, "tools").is_ok_and(|list| list.is_empty()) {
                request.shift_remove("tools");
            }
            if child(&request, "adapterDefaults").is_ok_and(|fields| fields.is_empty()) {
                request.shift_remove("adapterDefaults");
            }
            set(&mut data, "header", request)?;
        }
        if SURFACE_TYPES.contains(&kind.as_str()) && prompt.head.is_none() {
            return Err("V2 surface before the first step cannot acquire a system head".into());
        }
        let target = output.len();
        if kind == "session/end-seed" && read::<bool>(&data, "inherited") == Ok(true) {
            if !header.seeded {
                return Err("Unseeded V2 Session contains inherited marker".into());
            }
            cut = Some(target);
            old_cut = Some(seq);
        }
        if kind == "session-log-deepseek/delivery-accepted" {
            let version = if data.contains_key("sessionFormatVersion") {
                count(&data, "sessionFormatVersion")?
            } else {
                0
            };
            if version == 3 {
                return Err("V2 delivery marker claims V3".into());
            }
            if version == 2 {
                if count(&data, "throughSeq")? >= seq as u64 {
                    return Err("V2 delivery throughSeq must precede its marker".into());
                }
                if nonempty(&data, "sessionId")? != header.id {
                    foreign_delivery = Some(seq);
                }
            }
        }
        match kind.as_str() {
            "agent-preset/selected" if is(&data, "agentPreset", "code") => {
                set(&mut data, "agentPreset", "ptc")?
            }
            "tool/code-dispatch-start" => set(&mut row, "type", "tool/ptc-dispatch-start")?,
            "tool/code-dispatch" => set(&mut row, "type", "tool/ptc-dispatch")?,
            "user/message" | "agent/inbox/spliced" | "session/title-llm-request" => {
                super::v3_messages::map_messages(&kind, &mut data, |message| {
                    let mut source = child(message, "source")?;
                    if is(&source, "kind", "plugin") && is(&source, "plugin", "tools-code-mode") {
                        set(&mut source, "plugin", "tools-ptc")?;
                        set(message, "source", source)?;
                    }
                    Ok(())
                })?;
            }
            _ => {}
        }
        if row.contains_key("surfaceOp") && !is(&row, "surfaceOp", "append") {
            let op = child(&row, "surfaceOp")?;
            set(
                &mut row,
                "surfaceOp",
                serde_json::json!({
                    "op":"replace","startSeq":count(&op,"start")?,"endSeq":count(&op,"end")?
                }),
            )?;
        }
        let step = if kind == "step/start" {
            Some((count(&data, "turn")?, count(&data, "step")?))
        } else {
            None
        };
        set(&mut row, "data", data)?;
        super::v3_rows::remap(&mut row, &kind, &mapping)?;
        set(&mut row, "seq", target)?;
        mapping.push(target);
        output.push(serde_json::to_string(&row).map_err(|error| error.to_string())?);
        if let Some(step) = step {
            prompt.step = Some(step);
            if prompt.head.is_none() {
                prompt.emit(WireText::from(""), header, &row, &kind, seq, &mut output)?;
            }
        } else if matches!(kind.as_str(), "step/end" | "turn/end") {
            prompt.step = None;
        }
    }
    if old_cut != Some(source_cut) {
        return Err("V2 inherited marker disagrees with source cut".into());
    }
    if foreign_delivery.is_some_and(|seq| header.parent.is_none() || seq >= source_cut) {
        return Err("V2 delivery marker names the wrong Session".into());
    }
    Ok((output, cut.ok_or("Missing V3 inherited cut")?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn promotes_prompt_with_released_id_and_keeps_generation_qualified_watermarks() {
        let header = Header {
            version: 4,
            stored_version: 2,
            id: WireText::from("example"),
            created_at: 1,
            cwd: None,
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let input = [
            json!({"type":"turn/start","seq":0,"time":1,"data":{"turn":1}}),
            json!({"type":"step/start","seq":1,"time":2,"data":{"turn":1,"step":1}}),
            json!({"type":"request/header","seq":2,"time":3,"data":{
                "header":{"config":{"provider":"mock","model":"mock"},"system":"Example","tools":[]},"reason":"initial"
            }}),
            json!({"type":"command/run","seq":3,"time":3,"data":{
                "commandId":"cmd","name":"command","source":{"kind":"user"}
            }}),
            json!({"type":"command/done","seq":4,"time":3,"data":{
                "commandId":"cmd","kind":"success","sourceEventSeq":2
            }}),
            json!({"type":"session-log-deepseek/delivery-accepted","seq":5,"time":3,"data":{
                "sessionId":"example","throughSeq":2,"sessionFormatVersion":2
            }}),
        ].map(|event| event.to_string());
        let (rows, cut) = convert_v2_rows(&header, 0, &input).unwrap();
        let parsed: Vec<Value> = rows
            .iter()
            .map(|row| serde_json::from_str(row).unwrap())
            .collect();
        assert_eq!(
            parsed[3]["data"]["message"]["id"],
            "v2-to-v3-system-da92081708cb5af928182cd29c381aee3eb40f3a058c354c580bbc5fcd714df7"
        );
        assert_eq!(
            parsed[3]["surfaceOp"],
            json!({"op":"replace","startSeq":2,"endSeq":2})
        );
        assert_eq!(
            parsed[4]["data"]["header"],
            json!({"config":{"provider":"mock","model":"mock"}})
        );
        assert_eq!(parsed[6]["data"]["sourceEventSeq"], 4);
        assert_eq!(parsed[7]["data"]["throughSeq"], 2);
        let v3 = Header {
            stored_version: 3,
            ..header.clone()
        };
        let v4 = super::super::convert_v3_rows(&v3, Some(cut), &rows, &[]).unwrap();
        super::super::restore_v4_log(&header, v4.inherited_event_count, &v4.events).unwrap();
    }
}
