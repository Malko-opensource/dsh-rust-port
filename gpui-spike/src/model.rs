//! Toolkit-free view models (gpui-migration.md section 7): the session list
//! rows from the `session/list` packet and the transcript folded from
//! `session/follow` frames. Plain Rust, tested with `cargo test`.
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct SessionRow {
    pub id: String,
    pub title: Option<String>,
    pub updated_at: f64,
    pub running: bool,
    pub blank: bool,
}

impl SessionRow {
    pub fn label(&self) -> String {
        let short: String = self.id.trim_start_matches("session-").chars().take(8).collect();
        let short = self.title.clone().unwrap_or(short);
        let state = if self.running { " (running)" } else if self.blank { " (blank)" } else { "" };
        format!("{short}{state}")
    }
}

/// Rows of a `session/list` `{ok: true, value: {items}}` packet, newest first.
pub fn session_rows(packet: &str) -> Result<Vec<SessionRow>, String> {
    let packet: Value = serde_json::from_str(packet).map_err(|e| e.to_string())?;
    let items = packet["value"]["items"].as_array().ok_or("session/list packet has no items")?;
    let mut rows: Vec<SessionRow> = items
        .iter()
        .map(|item| SessionRow {
            title: item["projections"]["values"]["title"].as_str().map(str::to_owned),
            id: item["sessionId"].as_str().unwrap_or_default().to_owned(),
            updated_at: item["updatedAt"].as_f64().unwrap_or_default(),
            running: item["running"].as_bool().unwrap_or_default(),
            blank: item["blank"].as_bool().unwrap_or_default(),
        })
        .collect();
    rows.sort_by(|a, b| b.updated_at.total_cmp(&a.updated_at));
    Ok(rows)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub role: String,
    pub text: String,
}

/// The transcript of one followed Session.
#[derive(Debug, Default, Clone)]
pub struct Transcript {
    pub entries: Vec<Entry>,
    /// The assistant text streaming in (assistant-stream frames), until its
    /// `assistant/message` event commits it.
    pub streaming: Option<String>,
    pub cursor: i64,
    /// Assistant-stream frames seen (live updates before the commit).
    pub streamed_frames: usize,
}

impl Transcript {
    /// Fold one follow frame in. `Ok(true)` when a turn settled (the
    /// assistant message was committed), so the owner can refresh its list.
    pub fn apply(&mut self, frame: &str) -> Result<bool, String> {
        let frame: Value = serde_json::from_str(frame).map_err(|e| e.to_string())?;
        match frame["type"].as_str() {
            Some("snapshot") => {
                self.entries.clear();
                self.streaming = None;
                self.streamed_frames = 0;
                self.cursor = frame["cursor"].as_i64().unwrap_or(-1);
                for record in frame["records"].as_array().into_iter().flatten() {
                    if record["type"] == "event" {
                        self.event(&record["event"]);
                    }
                }
                Ok(false)
            }
            Some("event") => {
                // Events at or below the cursor are already covered (replay/overlap).
                let seq = frame["event"]["seq"].as_i64();
                if let Some(seq) = seq {
                    if seq <= self.cursor {
                        return Ok(false);
                    }
                    self.cursor = seq;
                }
                Ok(self.event(&frame["event"]))
            }
            Some("assistant-stream") => {
                self.streamed_frames += 1;
                self.stream(&frame["frame"]);
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    /// Returns whether the event committed an assistant message.
    fn event(&mut self, event: &Value) -> bool {
        let kind = event["type"].as_str().unwrap_or_default();
        match kind {
            // Owner prompts only; runtime-context reminders are model input.
            "user/message" if event["data"]["source"]["kind"] == "user" => {
                self.entries.push(Entry { role: "user".into(), text: content_text(&event["data"]["content"]) });
                false
            }
            "assistant/message" => {
                let data = &event["data"];
                let content = if data["content"].is_null() { &data["message"]["content"] } else { &data["content"] };
                self.entries.push(Entry { role: "assistant".into(), text: content_text(content) });
                self.streaming = None;
                true
            }
            _ => false,
        }
    }

    /// An assistant stream frame: text deltas accumulate; anything else is ignored here.
    fn stream(&mut self, frame: &Value) {
        let delta = &frame["chunk"];
        let delta = if delta.is_null() { frame } else { delta };
        if delta["type"] == "text-delta" {
            if let Some(text) = delta["text"].as_str() {
                self.streaming.get_or_insert_with(String::new).push_str(text);
            }
        }
    }
}

/// The text parts of a content array (or a plain string).
fn content_text(content: &Value) -> String {
    match content {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter(|part| part["type"] == "text")
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frames as `session/follow` emitted them for one loopback turn
    /// (tests/frames_probe.rs), trimmed.
    const FRAMES: &[&str] = &[
        r#"{"type":"snapshot","header":{"id":"s1"},"projections":{},"cursor":2,"records":[{"type":"event","event":{"type":"permission/preset","data":{"preset":"workspace-write"},"seq":0}}],"hasMore":false,"assistantStream":{"revision":0}}"#,
        r#"{"type":"event","event":{"type":"user/message","data":{"content":[{"type":"text","text":"안녕"}],"source":{"kind":"user","rpcId":"r1"},"role":"user"},"seq":8}}"#,
        r#"{"type":"event","event":{"type":"user/message","data":{"role":"user","content":[{"type":"text","text":"<system-reminder>x</system-reminder>"}],"source":{"kind":"runtime-context"}},"seq":9}}"#,
        r#"{"type":"assistant-stream","frame":{"type":"start","turn":1,"step":1,"revision":1}}"#,
        r#"{"type":"assistant-stream","frame":{"type":"chunk","index":0,"chunk":{"type":"block-start","index":0,"blockType":"text"},"revision":2}}"#,
        r#"{"type":"assistant-stream","frame":{"type":"chunk","index":1,"chunk":{"type":"text-delta","index":0,"text":"Echo: "},"revision":3}}"#,
        r#"{"type":"assistant-stream","frame":{"type":"chunk","index":2,"chunk":{"type":"text-delta","index":0,"text":"안녕"},"revision":4}}"#,
        r#"{"type":"event","event":{"type":"assistant/message","data":{"turn":1,"step":1,"message":{"role":"assistant","content":[{"type":"text","text":"Echo: 안녕"}]}},"seq":14}}"#,
    ];

    #[test]
    fn follow_frames_fold_into_a_transcript() {
        let mut transcript = Transcript::default();
        let mut settled = vec![];
        for (index, frame) in FRAMES.iter().enumerate() {
            settled.push(transcript.apply(frame).unwrap());
            if index == 6 {
                assert_eq!(transcript.streaming.as_deref(), Some("Echo: 안녕"), "live text before the commit");
            }
        }
        assert_eq!(settled, [false, false, false, false, false, false, false, true]);
        assert_eq!(
            transcript.entries,
            [
                Entry { role: "user".into(), text: "안녕".into() },
                Entry { role: "assistant".into(), text: "Echo: 안녕".into() },
            ]
        );
        assert_eq!(transcript.streaming, None);
        assert_eq!(transcript.streamed_frames, 4);
        // A replayed event (seq at or below the cursor) is not added twice.
        assert!(!transcript.apply(FRAMES[7]).unwrap());
        assert_eq!(transcript.entries.len(), 2);
        // A new snapshot (re-follow) replaces the transcript.
        transcript.apply(FRAMES[0]).unwrap();
        assert!(transcript.entries.is_empty());
        assert_eq!(transcript.streamed_frames, 0);
    }

    #[test]
    fn list_rows_are_newest_first_with_titles() {
        let packet = r#"{"ok":true,"value":{"items":[
            {"sessionId":"session-aaaaaaaa-1","updatedAt":1.0,"running":false,"blank":true},
            {"sessionId":"session-bbbbbbbb-2","updatedAt":2.0,"running":true,"blank":false,"projections":{"values":{"title":"안녕"}}}]}}"#;
        let rows = session_rows(packet).unwrap();
        assert_eq!(rows.iter().map(SessionRow::label).collect::<Vec<_>>(), ["안녕 (running)", "aaaaaaaa (blank)"]);
        assert!(session_rows(r#"{"ok":true,"value":{}}"#).is_err());
    }
}
