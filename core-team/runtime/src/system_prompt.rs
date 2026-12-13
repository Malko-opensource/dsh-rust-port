//! Profile prompt assembly and committed system-message admission.
use crate::{
    data_values::Value as Literal,
    sqlite_sessions::{SessionEventInput, SessionSurfaceOperation},
    wire::WireText,
    wire_records::port_call_config_36dc490ab4d6::T_LlmCallConfig,
};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Config {
    #[serde(default = "default_identity")]
    include_harness_identity: bool,
    #[serde(default)]
    persona_prefix: String,
    #[serde(default)]
    persona_suffix: String,
}

fn default_identity() -> bool {
    true
}

#[derive(Clone)]
struct Section {
    name: WireText,
    order: f64,
    text: WireText,
}

pub struct Presentation(Vec<Section>);

impl Presentation {
    /// A presentation of already rendered sections (name, order, trimmed text).
    pub(crate) fn from_sections(sections: impl IntoIterator<Item = (String, f64, String)>) -> Self {
        Self(
            sections
                .into_iter()
                .map(|(name, order, text)| Section {
                    name: name.as_str().into(),
                    order,
                    text: text.as_str().into(),
                })
                .collect(),
        )
    }
}

fn interpolate(text: &str, name: &str, selection: &T_LlmCallConfig) -> Result<WireText, String> {
    let mut result = Vec::new();
    let mut remaining = text;
    while let Some(open) = remaining.find("{{") {
        result.extend(remaining[..open].encode_utf16());
        let tail = &remaining[open + 2..];
        let Some(close) = tail.find("}}") else {
            remaining = &remaining[open..];
            break;
        };
        let variable = &tail[..close];
        if variable.contains(['{', '}']) {
            let fragment = String::from_utf16_lossy(
                &remaining[open..]
                    .encode_utf16()
                    .take(16)
                    .collect::<Vec<_>>(),
            );
            return Err(format!(
                "malformed prompt variable reference at \"{fragment}…\" in section \"{name}\" (references are complete simple {{{{name}}}} groups)"
            ));
        }
        let mut bytes = variable.bytes();
        if !bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
            || !bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        {
            return Err(format!(
                "malformed prompt variable reference \"{{{{{variable}}}}}\" in section \"{name}\" (variable names match /^[a-z][a-z0-9_]*$/)"
            ));
        }
        let value = match variable {
            "provider" => &selection.f_provider,
            "model" => &selection.f_model,
            _ => {
                return Err(format!(
                    "unknown prompt variable \"{{{{{variable}}}}}\" in section \"{name}\"; registered variables: provider, model"
                ));
            }
        };
        result.extend_from_slice(&value.0);
        remaining = &tail[close + 2..];
    }
    result.extend(remaining.encode_utf16());
    Ok(WireText(crate::scalar_ops::trim(&result).to_vec()))
}

impl Config {
    pub(crate) fn assemble(
        &self,
        selection: &T_LlmCallConfig,
        read_guidance: Option<&str>,
    ) -> Result<Presentation, String> {
        use crate::literal_initializers::port_index_e2798c556958::init_SECTION_ORDERS;
        let Literal::Object(orders) = init_SECTION_ORDERS() else {
            return Err("Missing system prompt section orders".into());
        };
        let orders = orders.borrow();
        let mut sections = Vec::with_capacity(4);
        for (enabled, name, key, text, substitute) in [
            (
                self.include_harness_identity,
                "harness:identity",
                "HARNESS_IDENTITY",
                "You are an AI agent powered by DeepSeek Harness.",
                true,
            ),
            (
                true,
                "deployment:persona-prefix",
                "DEPLOYMENT_PERSONA_PREFIX",
                self.persona_prefix.as_str(),
                true,
            ),
            (
                read_guidance.is_some(),
                "tool:read",
                "TOOL_READ",
                read_guidance.unwrap_or_default(),
                false,
            ),
            (
                true,
                "deployment:persona-suffix",
                "DEPLOYMENT_PERSONA_SUFFIX",
                self.persona_suffix.as_str(),
                true,
            ),
        ] {
            if enabled {
                let key: Vec<_> = key.encode_utf16().collect();
                let Some(Literal::Number(order)) = orders.get(&key) else {
                    return Err(format!("Missing prompt order for {name}"));
                };
                sections.push(Section {
                    name: name.into(),
                    order: *order,
                    text: if substitute {
                        interpolate(text, name, selection)?
                    } else {
                        let units: Vec<u16> = text.encode_utf16().collect();
                        WireText(crate::scalar_ops::trim(&units).to_vec())
                    },
                });
            }
        }
        Ok(Presentation(sections))
    }
}

#[derive(Default)]
pub(crate) struct Committed {
    sections: IndexMap<WireText, Section>,
    complete: bool,
    needs_rebuild: bool,
}

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
enum SectionState {
    Active {
        name: WireText,
        order: f64,
        #[serde(rename = "contentIndex")]
        content_index: usize,
        #[serde(rename = "noticeIndex", skip_serializing_if = "Option::is_none")]
        notice_index: Option<Vec<usize>>,
    },
    Retired {
        name: WireText,
    },
}

// Internally tagged enums buffer their input, and `WireText` reads a
// `RawValue`, which cannot come from a buffer: read a flat record instead.
impl<'de> Deserialize<'de> for SectionState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        #[derive(Deserialize)]
        struct Flat {
            state: String,
            name: WireText,
            order: Option<f64>,
            #[serde(rename = "contentIndex")]
            content_index: Option<usize>,
            #[serde(rename = "noticeIndex")]
            notice_index: Option<Vec<usize>>,
        }
        let flat = Flat::deserialize(deserializer)?;
        match flat.state.as_str() {
            "active" => Ok(Self::Active {
                name: flat.name,
                order: flat.order.ok_or_else(|| D::Error::missing_field("order"))?,
                content_index: flat.content_index.ok_or_else(|| D::Error::missing_field("contentIndex"))?,
                notice_index: flat.notice_index,
            }),
            "retired" => Ok(Self::Retired { name: flat.name }),
            other => Err(D::Error::unknown_variant(other, &["active", "retired"])),
        }
    }
}

#[derive(Deserialize)]
struct SavedMessage {
    content: Vec<Box<serde_json::value::RawValue>>,
    source: SavedSource,
}

#[derive(Deserialize)]
struct SavedSource {
    #[serde(default)]
    complete: bool,
    #[serde(default)]
    reset: bool,
    sections: Option<Vec<SectionState>>,
}

impl Committed {
    pub(crate) fn needs_rebuild(&self) -> bool {
        self.needs_rebuild
    }

    pub(crate) fn observe(&mut self, event: &str, row: &crate::session_history::Fields) {
        if event == "compaction/summary" {
            self.needs_rebuild = true;
        } else if event == "system/message" {
            let message = row.get("data").and_then(|raw| {
                #[derive(Deserialize)]
                struct Data {
                    message: SavedMessage,
                }
                serde_json::from_str::<Data>(raw.get())
                    .ok()
                    .map(|data| data.message)
            });
            if let Some(message) = message {
                self.fold(message);
            } else {
                self.clear_for_rebuild();
            }
        }
    }

    fn clear_for_rebuild(&mut self) {
        *self = Self {
            needs_rebuild: true,
            ..Self::default()
        };
    }

    fn fold(&mut self, message: SavedMessage) {
        let SavedSource {
            complete,
            reset,
            sections,
        } = message.source;
        let Some(sections) = sections else {
            self.clear_for_rebuild();
            return;
        };
        if !reset && sections.is_empty() {
            return;
        }
        if reset {
            self.sections.clear();
            self.needs_rebuild = false;
        }
        self.complete = complete;
        for section in sections {
            match section {
                SectionState::Retired { name } => {
                    self.sections.shift_remove(&name);
                }
                SectionState::Active {
                    name,
                    order,
                    content_index,
                    ..
                } => {
                    #[derive(Deserialize)]
                    struct Text {
                        text: WireText,
                    }
                    let Some(text) = message
                        .content
                        .get(content_index)
                        .and_then(|block| serde_json::from_str::<Text>(block.get()).ok())
                    else {
                        self.clear_for_rebuild();
                        return;
                    };
                    self.sections.insert(
                        name.clone(),
                        Section {
                            name,
                            order,
                            text: text.text,
                        },
                    );
                }
            }
        }
    }

    pub(crate) fn updates(
        &self,
        presentation: &Presentation,
        position: (u64, u64),
        reserve_head: bool,
        system_nodes: impl IntoIterator<Item = (u64, bool)>,
    ) -> Result<Vec<SessionEventInput>, String> {
        let mut parts = Parts::default();
        if self.needs_rebuild {
            for section in &presentation.0 {
                if !section.text.0.is_empty() || self.sections.contains_key(&section.name) {
                    parts.section(section, None);
                }
            }
            let mut nodes = system_nodes.into_iter();
            let head = nodes.next().map(|(seq, _)| seq);
            let mut updates = Vec::new();
            for (seq, empty) in nodes {
                if !empty {
                    updates.push(Parts::default().event(position, false, Some(seq))?);
                }
            }
            // The reset of the protected head is the last write of the rebuild.
            updates.push(parts.event(position, true, head)?);
            return Ok(updates);
        }
        if self.complete {
            if !self.sections.is_empty() {
                let notice = if presentation
                    .0
                    .iter()
                    .any(|section| !section.text.0.is_empty())
                {
                    "From this point onward, the following system-prompt sections replace all earlier system-prompt sections."
                } else {
                    "From this point onward, none of the earlier system-prompt sections apply."
                };
                parts.text(notice.into());
            }
            for section in &presentation.0 {
                if !section.text.0.is_empty() {
                    parts.section(section, None);
                }
            }
            return Ok(vec![parts.event(position, true, None)?]);
        }
        for section in &presentation.0 {
            let Some(previous) = self.sections.get(&section.name) else {
                if !section.text.0.is_empty() {
                    parts.section(section, None);
                }
                continue;
            };
            if previous.text != section.text {
                let name = String::from_utf16_lossy(&section.name.0);
                let notice = if section.text.0.is_empty() {
                    format!("The earlier instructions from {name} no longer apply.")
                } else {
                    format!("The following replaces the earlier instructions from {name}.")
                };
                parts.section(section, Some(notice.as_str().into()));
            } else if previous.order != section.order {
                parts.section(section, None);
            }
        }
        if parts.content.is_empty() && !reserve_head {
            return Ok(Vec::new());
        }
        Ok(vec![parts.event(position, false, None)?])
    }
}

#[derive(Serialize)]
struct TextBlock {
    #[serde(rename = "type")]
    kind: &'static str,
    text: WireText,
}

#[derive(Default)]
struct Parts {
    content: Vec<TextBlock>,
    sections: Vec<SectionState>,
}

impl Parts {
    fn text(&mut self, text: WireText) -> usize {
        let index = self.content.len();
        self.content.push(TextBlock { kind: "text", text });
        index
    }

    fn section(&mut self, section: &Section, notice: Option<WireText>) {
        let notice_index = notice.map(|notice| vec![self.text(notice)]);
        let content_index = self.text(section.text.clone());
        self.sections.push(SectionState::Active {
            name: section.name.clone(),
            order: section.order,
            content_index,
            notice_index,
        });
    }

    fn event(
        self,
        (turn, step): (u64, u64),
        reset: bool,
        replace: Option<u64>,
    ) -> Result<SessionEventInput, String> {
        #[derive(Serialize)]
        struct Source {
            kind: &'static str,
            sections: Vec<SectionState>,
            #[serde(skip_serializing_if = "Option::is_none")]
            reset: Option<bool>,
        }
        #[derive(Serialize)]
        struct Message {
            role: &'static str,
            content: Vec<TextBlock>,
            source: Source,
            id: String,
        }
        #[derive(Serialize)]
        struct Data {
            turn: u64,
            step: u64,
            message: Message,
        }
        let message = Message {
            role: "system",
            content: self.content,
            source: Source {
                kind: "system-prompt",
                sections: self.sections,
                reset: reset.then_some(true),
            },
            id: uuid::Uuid::new_v4().to_string(),
        };
        let mut input = SessionEventInput::from_payload(
            "system/message".into(),
            &Data {
                turn,
                step,
                message,
            },
        )?;
        input.surface_op = Some(match replace {
            Some(seq) => {
                input.source_event_seqs = Some(vec![seq]);
                SessionSurfaceOperation::Replace {
                    start_seq: seq,
                    end_seq: seq,
                }
            }
            None => SessionSurfaceOperation::Append,
        });
        Ok(input)
    }
}
