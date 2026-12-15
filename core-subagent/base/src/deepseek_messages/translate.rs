use super::{field, object, raw, text, Object, ProviderFailure, WireText};
use crate::wire_json::WireJson;
use indexmap::IndexMap;
use serde::Serialize;

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ContentBlock {
    Text {
        text: WireText,
    },
    Reasoning {
        text: WireText,
    },
    ToolCall {
        id: WireText,
        name: WireText,
        arguments: WireText,
    },
}

#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum BlockType {
    Text,
    Reasoning,
    ToolCall,
}

impl ContentBlock {
    pub(crate) fn kind(&self) -> BlockType {
        match self {
            Self::Text { .. } => BlockType::Text,
            Self::Reasoning { .. } => BlockType::Reasoning,
            Self::ToolCall { .. } => BlockType::ToolCall,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum FinishReason {
    Stop,
    ToolCalls,
    MaxTokens,
}

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_read_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<u64>,
    #[serde(serialize_with = "crate::wire::js_number")]
    pub total_tokens: f64,
}

#[derive(Clone, Serialize)]
struct ReplayBlock {
    #[serde(rename = "type")]
    kind: BlockType,
    #[serde(skip_serializing_if = "Option::is_none")]
    signature: Option<WireText>,
}

#[derive(Clone, Serialize)]
struct ReplayResponse {
    kind: &'static str,
    version: u8,
    model: String,
}

#[derive(Clone, Serialize)]
pub struct ReplayEnvelope {
    response: ReplayResponse,
    blocks: Vec<ReplayBlock>,
}

impl ReplayEnvelope {
    pub(crate) fn retain_blocks(mut self, keep: &[bool]) -> Option<Self> {
        if self.blocks.len() != keep.len() {
            return None;
        }
        self.blocks = self
            .blocks
            .into_iter()
            .zip(keep)
            .filter_map(|(block, keep)| keep.then_some(block))
            .collect();
        Some(self)
    }
}

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum FailureFinish {
    Error { failure: ProviderFailure },
    Aborted { failure: ProviderFailure },
}

impl FailureFinish {
    pub(crate) fn from_failure(failure: ProviderFailure) -> Self {
        if failure.code == "ABORTED" {
            Self::Aborted { failure }
        } else {
            Self::Error { failure }
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum StreamChunk {
    BlockStart {
        index: usize,
        block_type: BlockType,
    },
    TextDelta {
        index: usize,
        text: WireText,
    },
    ReasoningDelta {
        index: usize,
        text: WireText,
    },
    ToolCallDelta {
        index: usize,
        id: WireText,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<WireText>,
        arguments_delta: WireText,
    },
    BlockEnd {
        index: usize,
        block: ContentBlock,
    },
    Usage {
        usage: TokenUsage,
    },
    #[serde(rename = "finish")]
    Failed {
        reason: FailureFinish,
    },
    Finish {
        reason: FinishReason,
        replay_state: ReplayEnvelope,
    },
}

struct Block {
    index: usize,
    content: ContentBlock,
    signature: Option<WireText>,
    closed: bool,
    json: Vec<u16>,
}

pub(super) struct Translator {
    model: String,
    blocks: IndexMap<u64, Block>,
    usage: TokenUsage,
    started: bool,
    reason: Option<FinishReason>,
    refused: Option<ProviderFailure>,
}

fn malformed(detail: impl std::fmt::Display) -> ProviderFailure {
    ProviderFailure::new(
        "MALFORMED_RESPONSE",
        format!("DeepSeek Messages stream: {detail}"),
    )
}

fn count(object: &Object, key: &str) -> Result<u64, ProviderFailure> {
    let number: f64 = field(object, key).ok_or_else(|| malformed(format!("invalid {key}")))?;
    if number.fract() != 0.0 || !(0.0..=9_007_199_254_740_991.0).contains(&number) {
        return Err(malformed(format!("invalid {key}")));
    }
    Ok(number as u64)
}

impl TokenUsage {
    fn update(&mut self, fields: Object) -> Result<(), ProviderFailure> {
        if fields.contains_key("input_tokens") {
            self.input_tokens = count(&fields, "input_tokens")?;
        }
        if fields.contains_key("output_tokens") {
            self.output_tokens = count(&fields, "output_tokens")?;
        }
        if fields.contains_key("cache_read_input_tokens") {
            self.cache_read_tokens = Some(count(&fields, "cache_read_input_tokens")?);
        }
        if fields.contains_key("cache_creation_input_tokens") {
            self.cache_write_tokens = Some(count(&fields, "cache_creation_input_tokens")?);
        }
        Ok(())
    }

    fn complete(&mut self) {
        self.total_tokens = self.input_tokens as f64
            + self.output_tokens as f64
            + self.cache_read_tokens.unwrap_or(0) as f64
            + self.cache_write_tokens.unwrap_or(0) as f64;
    }
}

impl Block {
    fn start(index: usize, fields: Object) -> Result<Self, ProviderFailure> {
        let kind: Option<String> = field(&fields, "type");
        let mut signature = None;
        let content = match kind.as_deref() {
            Some("text") => ContentBlock::Text {
                text: text(&fields, "text")?,
            },
            Some("thinking") => {
                signature = fields
                    .contains_key("signature")
                    .then(|| text(&fields, "signature"))
                    .transpose()?;
                ContentBlock::Reasoning {
                    text: text(&fields, "thinking")?,
                }
            }
            Some("tool_use") => {
                let id = text(&fields, "id")?;
                let name = text(&fields, "name")?;
                if id.0.is_empty() || name.0.is_empty() {
                    return Err(malformed("empty tool identity"));
                }
                let input = raw(&fields, "input");
                object(input)?;
                let input = WireJson::from_raw(input.unwrap()).map_err(malformed)?;
                let serialized = serde_json::to_string(&input).map_err(malformed)?;
                ContentBlock::ToolCall {
                    id,
                    name,
                    arguments: WireText::from(serialized.as_str()),
                }
            }
            _ => {
                return Err(ProviderFailure::new(
                    "UNSUPPORTED_CONTENT",
                    format!(
                        "DeepSeek Messages does not support response block {}",
                        kind.as_deref().unwrap_or("undefined")
                    ),
                ))
            }
        };
        Ok(Self {
            index,
            content,
            signature,
            closed: false,
            json: Vec::new(),
        })
    }

    fn initial_chunk(&self) -> Option<StreamChunk> {
        let index = self.index;
        match &self.content {
            ContentBlock::Text { text } if !text.0.is_empty() => Some(StreamChunk::TextDelta {
                index,
                text: text.clone(),
            }),
            ContentBlock::Reasoning { text } if !text.0.is_empty() => {
                Some(StreamChunk::ReasoningDelta {
                    index,
                    text: text.clone(),
                })
            }
            ContentBlock::ToolCall { id, name, .. } => Some(StreamChunk::ToolCallDelta {
                index,
                id: id.clone(),
                name: Some(name.clone()),
                arguments_delta: WireText(Vec::new()),
            }),
            _ => None,
        }
    }

    fn delta(&mut self, fields: Object) -> Result<Option<StreamChunk>, ProviderFailure> {
        let kind: Option<String> = field(&fields, "type");
        let index = self.index;
        Ok(match (&mut self.content, kind.as_deref()) {
            (ContentBlock::Text { text: content }, Some("text_delta")) => {
                let text = text(&fields, "text")?;
                content.0.extend_from_slice(&text.0);
                Some(StreamChunk::TextDelta { index, text })
            }
            (ContentBlock::Reasoning { text: content }, Some("thinking_delta")) => {
                let text = text(&fields, "thinking")?;
                content.0.extend_from_slice(&text.0);
                Some(StreamChunk::ReasoningDelta { index, text })
            }
            (ContentBlock::Reasoning { .. }, Some("signature_delta")) => {
                let signature = text(&fields, "signature")?;
                self.signature
                    .get_or_insert_with(|| WireText(Vec::new()))
                    .0
                    .extend(signature.0);
                None
            }
            (ContentBlock::ToolCall { id, .. }, Some("input_json_delta")) => {
                let delta = text(&fields, "partial_json")?;
                self.json.extend_from_slice(&delta.0);
                Some(StreamChunk::ToolCallDelta {
                    index,
                    id: id.clone(),
                    name: None,
                    arguments_delta: delta,
                })
            }
            _ => {
                return Err(malformed(format!(
                    "unsupported delta {}",
                    kind.as_deref().unwrap_or("undefined")
                )))
            }
        })
    }

    fn close(&mut self) -> StreamChunk {
        self.closed = true;
        if let ContentBlock::ToolCall { arguments, .. } = &mut self.content {
            if !self.json.is_empty() {
                *arguments = WireText(std::mem::take(&mut self.json));
            }
        }
        StreamChunk::BlockEnd {
            index: self.index,
            block: self.content.clone(),
        }
    }
}

impl Translator {
    pub(super) fn new(model: String) -> Self {
        Self {
            model,
            blocks: IndexMap::new(),
            usage: TokenUsage::default(),
            started: false,
            reason: None,
            refused: None,
        }
    }

    pub(super) fn model(&self) -> &str {
        &self.model
    }

    pub(super) fn event(
        &mut self,
        event: Object,
        kind: &str,
        emit: &mut impl FnMut(StreamChunk),
    ) -> Result<bool, ProviderFailure> {
        if kind == "message_start" {
            if self.started {
                return Err(malformed("duplicate message_start"));
            }
            let message = object(raw(&event, "message"))?;
            self.usage.update(object(raw(&message, "usage"))?)?;
            self.started = true;
            return Ok(false);
        }
        if !matches!(
            kind,
            "content_block_start"
                | "content_block_delta"
                | "content_block_stop"
                | "message_delta"
                | "message_stop"
        ) {
            return Ok(false);
        }
        if !self.started {
            return Err(malformed("event precedes message_start"));
        }
        match kind {
            "content_block_start" => {
                let wire_index = count(&event, "index")?;
                if self.blocks.contains_key(&wire_index) || self.reason.is_some() {
                    return Err(malformed(
                        "block starts after settlement or repeats an index",
                    ));
                }
                let block = Block::start(self.blocks.len(), object(raw(&event, "content_block"))?)?;
                emit(StreamChunk::BlockStart {
                    index: block.index,
                    block_type: block.content.kind(),
                });
                if let Some(chunk) = block.initial_chunk() {
                    emit(chunk);
                }
                self.blocks.insert(wire_index, block);
            }
            "content_block_delta" | "content_block_stop" => {
                let index = count(&event, "index")?;
                let block = self
                    .blocks
                    .get_mut(&index)
                    .filter(|block| !block.closed)
                    .ok_or_else(|| malformed("delta/stop without an open block"))?;
                if kind == "content_block_stop" {
                    emit(block.close());
                } else if let Some(chunk) = block.delta(object(raw(&event, "delta"))?)? {
                    emit(chunk);
                }
            }
            "message_delta" => {
                let delta = object(raw(&event, "delta"))?;
                if let Some(reason) =
                    raw(&delta, "stop_reason").filter(|reason| reason.get().trim() != "null")
                {
                    let reason: String = serde_json::from_str(reason.get()).map_err(malformed)?;
                    match reason.as_str() {
                        "refusal" => {
                            let explanation: String = object(raw(&delta, "stop_details"))
                                .ok()
                                .and_then(|details| field(&details, "explanation"))
                                .unwrap_or_default();
                            let mut message = String::from(
                                "DeepSeek refused to answer under its content safety review",
                            );
                            if !explanation.is_empty() {
                                message.push_str(": ");
                                message.push_str(&explanation);
                            }
                            self.refused = Some(ProviderFailure::new("CONTENT_REFUSED", message));
                        }
                        "end_turn" | "stop_sequence" => self.reason = Some(FinishReason::Stop),
                        "tool_use" => self.reason = Some(FinishReason::ToolCalls),
                        "max_tokens" => self.reason = Some(FinishReason::MaxTokens),
                        _ => return Err(malformed(format!("unsupported stop reason {reason}"))),
                    }
                }
                if event.contains_key("usage") {
                    self.usage.update(object(raw(&event, "usage"))?)?;
                }
            }
            "message_stop" => {
                self.finish(emit)?;
                return Ok(true);
            }
            _ => unreachable!(),
        }
        Ok(false)
    }

    fn finish(&mut self, emit: &mut impl FnMut(StreamChunk)) -> Result<(), ProviderFailure> {
        self.usage.complete();
        if let Some(refusal) = self.refused.take() {
            emit(StreamChunk::Usage {
                usage: self.usage.clone(),
            });
            return Err(refusal);
        }
        let reason = self
            .reason
            .filter(|_| self.blocks.values().all(|block| block.closed))
            .ok_or_else(|| malformed("message_stop without settled blocks and stop reason"))?;
        if self.blocks.is_empty() && reason == FinishReason::Stop {
            return Err(ProviderFailure::new(
                "EMPTY_RESPONSE",
                "DeepSeek Messages returned no content",
            ));
        }
        if reason != FinishReason::MaxTokens {
            for block in self.blocks.values() {
                if let ContentBlock::ToolCall { arguments, .. } = &block.content {
                    let input = String::from_utf16_lossy(&arguments.0);
                    let raw = serde_json::from_str::<Box<serde_json::value::RawValue>>(&input)
                        .map_err(|_| malformed("tool input is invalid JSON"))?;
                    object(Some(&raw))?;
                }
            }
        }
        let replay_state = ReplayEnvelope {
            response: ReplayResponse {
                kind: "deepseek-messages",
                version: 1,
                model: self.model.clone(),
            },
            blocks: self
                .blocks
                .values()
                .map(|block| ReplayBlock {
                    kind: block.content.kind(),
                    signature: block.signature.clone(),
                })
                .collect(),
        };
        emit(StreamChunk::Usage {
            usage: self.usage.clone(),
        });
        emit(StreamChunk::Finish {
            reason,
            replay_state,
        });
        Ok(())
    }
}
