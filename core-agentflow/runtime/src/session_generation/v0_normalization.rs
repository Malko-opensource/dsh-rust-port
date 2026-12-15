use super::{
    is, object, read, required, set, text,
    v2_rows::fields,
    v4_admission::{child, count, nonempty},
    Fields, RawValue, WireText,
};
use crate::session_files::Header;
use std::collections::HashMap;

pub(super) struct Normalizer<'a> {
    header: &'a Header,
    cut: usize,
    message_ids: HashMap<usize, WireText>,
    retry_ids: HashMap<Vec<Option<String>>, WireText>,
    compaction_id: Option<WireText>,
}

impl<'a> Normalizer<'a> {
    pub(super) fn new(header: &'a Header, cut: usize) -> Self {
        Self {
            header,
            cut,
            message_ids: HashMap::new(),
            retry_ids: HashMap::new(),
            compaction_id: None,
        }
    }

    fn id(&self, prefix: &str, seq: usize) -> WireText {
        WireText(
            prefix
                .encode_utf16()
                .chain(self.header.id.0.iter().copied())
                .chain(format!(":{seq}").encode_utf16())
                .collect(),
        )
    }

    pub(super) fn event(
        &mut self,
        kind: &mut String,
        seq: usize,
        row: &mut Fields,
    ) -> Result<(), String> {
        let mut data = child(row, "data")?;
        let renamed = match kind.as_str() {
            "compact/start" => Some("compaction/start"),
            "compact/summary" => Some("compaction/summary"),
            "compact/end" => Some("compaction/end"),
            "compact/prune" => Some("compaction/prune"),
            "steering/message" => {
                data = self.steering(data, seq)?;
                Some("user/message")
            }
            "request/header-delta" | "mode/set" => {
                return Err(format!("Unsupported V0 event {kind} at seq {seq}"));
            }
            _ => None,
        };
        if let Some(name) = renamed {
            *kind = name.to_owned();
            set(row, "type", name)?;
        }
        match kind.as_str() {
            "turn/start" if data.contains_key("trigger") => {
                fields(&data, &["turn", "trigger"], &[], kind)?;
                if count(&data, "turn")? == 0 {
                    return Err("V0 turn must be positive".into());
                }
                nonempty(&child(&data, "trigger")?, "kind")?;
                data.shift_remove("trigger");
            }
            "turn/end" => normalize_turn_end(&mut data)?,
            "request/header" => {
                if is(&data, "reason", "fallback") {
                    return Err(format!(
                        "Unsupported V0 request/header fallback at seq {seq}"
                    ));
                }
                let mut header = child(&data, "header")?;
                if header.contains_key("messagePrefix") {
                    let _: Vec<Box<RawValue>> = read(&header, "messagePrefix")?;
                    header.shift_remove("messagePrefix");
                }
                set(&mut data, "header", header)?;
            }
            "llm/retry" => self.retry(&mut data, seq)?,
            "compaction/start" | "compaction/summary" | "compaction/end" | "session/end-seed" => {
                self.compact(kind, &mut data, seq)?;
            }
            "subagent/descriptor" if !matches!(count(&data, "version")?, 1..=3) => {
                return Err(format!("Unsupported V0 subagent descriptor at seq {seq}"));
            }
            "session-log-deepseek/delivery-accepted" => {
                let current = !data.contains_key("sessionFormatVersion")
                    || read::<Option<f64>>(&data, "sessionFormatVersion")
                        .is_ok_and(|version| version.is_none_or(|version| version == 0.0));
                let inherited = self.header.parent.is_some() && seq < self.cut;
                if current
                    && !inherited
                    && text(&data, "sessionId").as_ref() != Some(&self.header.id)
                {
                    return Err("V0 delivery marker names the wrong Session".into());
                }
                if data.contains_key("sessionFormatVersion") {
                    return Err("V0 delivery marker cannot carry a generation field".into());
                }
            }
            _ => {}
        }
        self.message(kind, row, &mut data, seq)?;
        let identity = if kind == "user/message" {
            text(&data, "id")
        } else {
            child(&data, "message")
                .ok()
                .and_then(|message| text(&message, "id"))
        };
        if let Some(identity) = identity {
            self.message_ids.insert(seq, identity);
        }
        set(row, "data", data)
    }

    fn steering(&self, mut data: Fields, seq: usize) -> Result<Fields, String> {
        count(&data, "turn")?;
        if data.contains_key("message") {
            fields(&data, &["turn", "message"], &[], "V0 steering message")?;
            return child(&data, "message");
        }
        fields(
            &data,
            &["turn", "content", "source"],
            &[],
            "V0 steering message",
        )?;
        data.shift_remove("turn");
        set(&mut data, "id", self.id("legacy-message:", seq))?;
        set(&mut data, "role", "user")?;
        Ok(data)
    }

    fn retry(&mut self, data: &mut Fields, seq: usize) -> Result<(), String> {
        let chain = ["turn", "step", "provider", "policyKey"]
            .into_iter()
            .map(|key| normalize_retry_key(data.get(key).map(Box::as_ref)))
            .collect::<Result<Vec<_>, String>>()?;
        if let Some(id) = text(data, "retryId").filter(|id| !id.0.is_empty()) {
            self.retry_ids.insert(chain, id);
        } else if !data.contains_key("retryId") {
            let id = self
                .retry_ids
                .get(&chain)
                .cloned()
                .unwrap_or_else(|| self.id("legacy-retry:", seq));
            set(data, "retryId", &id)?;
            self.retry_ids.insert(chain, id);
        }
        Ok(())
    }

    fn compact(&mut self, kind: &str, data: &mut Fields, seq: usize) -> Result<(), String> {
        match kind {
            "compaction/start" => {
                if let Some(id) = text(data, "compactionId").filter(|id| !id.0.is_empty()) {
                    self.compaction_id = Some(id);
                } else if !data.contains_key("compactionId") {
                    let id = self.id("legacy-compaction:", seq);
                    set(data, "compactionId", &id)?;
                    self.compaction_id = Some(id);
                }
            }
            "compaction/summary" | "compaction/end" => {
                if let Some(id) = &self.compaction_id {
                    if !data.contains_key("compactionId") {
                        set(data, "compactionId", id)?;
                    }
                }
                if kind == "compaction/end" {
                    self.compaction_id = None;
                }
            }
            "session/end-seed" => self.compaction_id = None,
            _ => {}
        }
        Ok(())
    }

    fn message(
        &self,
        kind: &str,
        row: &Fields,
        data: &mut Fields,
        seq: usize,
    ) -> Result<(), String> {
        match kind {
            "user/message" => {
                if let Some(id) = &self.compaction_id {
                    if let Ok(mut source) = child(data, "source") {
                        if is(&source, "kind", "plugin")
                            && is(&source, "plugin", "compact")
                            && !source.contains_key("compactionId")
                        {
                            set(&mut source, "compactionId", id)?;
                            set(data, "source", source)?;
                        }
                    }
                }
                if !["id", "role", "message"]
                    .iter()
                    .any(|key| data.contains_key(*key))
                    && data.contains_key("content")
                    && data.contains_key("source")
                {
                    set(data, "id", self.id("legacy-message:", seq))?;
                    set(data, "role", "user")?;
                }
            }
            "assistant/message"
                if !data.contains_key("message")
                    && data.contains_key("content")
                    && data.contains_key("provenance") =>
            {
                let mut source = child(data, "provenance")?;
                set(&mut source, "kind", "model")?;
                let mut message = Fields::new();
                set(&mut message, "id", self.id("legacy-message:", seq))?;
                set(&mut message, "role", "assistant")?;
                set(&mut message, "content", required(data, "content")?)?;
                set(&mut message, "source", source)?;
                data.shift_remove("content");
                data.shift_remove("provenance");
                set(data, "message", message)?;
            }
            "tool/result"
                if !data.contains_key("message")
                    && ["callId", "content", "isError"]
                        .iter()
                        .all(|key| data.contains_key(*key)) =>
            {
                let call: WireText = read(data, "callId")?;
                let error: bool = read(data, "isError")?;
                let id = match child(row, "surfaceOp")
                    .ok()
                    .filter(|op| is(op, "op", "replace"))
                {
                    Some(op) => {
                        let start = usize::try_from(count(&op, "start")?)
                            .map_err(|error| error.to_string())?;
                        self.message_ids
                            .get(&start)
                            .cloned()
                            .ok_or("V0 replacement cites a message without identity")?
                    }
                    None => self.id("legacy-message:", seq),
                };
                let mut block = Fields::new();
                set(&mut block, "type", "tool-result")?;
                set(&mut block, "toolCallId", &call)?;
                set(&mut block, "content", required(data, "content")?)?;
                set(&mut block, "isError", error)?;
                let mut source = Fields::new();
                set(&mut source, "kind", "tool")?;
                set(&mut source, "callId", call)?;
                let mut message = Fields::new();
                set(&mut message, "id", id)?;
                set(&mut message, "role", "user")?;
                set(&mut message, "content", [block])?;
                set(&mut message, "source", source)?;
                for field in ["callId", "content", "isError"] {
                    data.shift_remove(field);
                }
                set(data, "message", message)?;
            }
            _ => {}
        }
        Ok(())
    }
}

fn normalize_retry_key(value: Option<&RawValue>) -> Result<Option<String>, String> {
    // Retry ownership coordinates are scalars. Reserialize them so equivalent JSON
    // string escapes and number spellings identify the same policy chain.
    value
        .map(|raw| {
            let json = crate::wire_json::WireJson::from_raw(raw)?;
            let root = json.root();
            if let Some(number) = root.number() {
                return Ok(if number == 0.0 {
                    "0".into()
                } else {
                    number.to_string()
                });
            }
            if let Some(text) = root.text() {
                return Ok(crate::js_text::to_json(&text.0)
                    .map_err(|error| error.to_string())?
                    .get()
                    .to_owned());
            }
            Ok(raw.get().to_owned())
        })
        .transpose()
}

fn normalize_turn_end(data: &mut Fields) -> Result<(), String> {
    fields(data, &["turn", "reason"], &[], "V0 turn/end")?;
    if count(data, "turn")? == 0 {
        return Err("V0 turn must be positive".into());
    }
    let reason = child(data, "reason")?;
    let kind: String = read(&reason, "kind")?;
    match kind.as_str() {
        "completed" | "blocked" | "max-tokens" | "interrupted" => {
            fields(&reason, &["kind"], &[], "V0 turn/end reason")?
        }
        "aborted" | "disposed" if !reason.contains_key("reason") || kind == "disposed" => {
            fields(&reason, &["kind"], &[], "V0 turn/end reason")?;
            let next = if kind == "disposed" {
                "disposed"
            } else {
                "legacy"
            };
            set(
                data,
                "reason",
                serde_json::json!({"kind":"aborted","reason":{"kind":next}}),
            )?;
        }
        "error" if !reason.contains_key("error") => {
            count(&reason, "step")?;
            let failure = if let Some(raw) = reason.get("failure") {
                fields(&reason, &["kind", "step", "failure"], &[], "V0 turn error")?;
                let failure = object(raw)?;
                fields(
                    &failure,
                    &["message", "code"],
                    &["status", "providerRetryAfterMs", "requestId"],
                    "V0 failure",
                )?;
                let _: WireText = read(&failure, "message")?;
                let _: WireText = read(&failure, "code")?;
                failure
            } else {
                fields(
                    &reason,
                    &["kind", "step", "message"],
                    &["code"],
                    "V0 turn error",
                )?;
                let mut failure = Fields::new();
                set(
                    &mut failure,
                    "message",
                    read::<WireText>(&reason, "message")?,
                )?;
                let code = if reason.contains_key("code") {
                    read(&reason, "code")?
                } else {
                    WireText::from("UNKNOWN")
                };
                set(&mut failure, "code", code)?;
                failure
            };
            let mut normalized = Fields::new();
            set(&mut normalized, "kind", "error")?;
            set(&mut normalized, "error", failure)?;
            set(data, "reason", normalized)?;
        }
        _ => {}
    }
    Ok(())
}
