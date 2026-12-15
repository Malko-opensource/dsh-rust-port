//! One model attempt's transient frames and durable Session settlement.
use crate::{
    deepseek_messages::{
        BlockType, ContentBlock, FailureFinish, FinishReason, MessagesStream, ProviderFailure,
        ReplayEnvelope, StreamChunk, TokenUsage,
    },
    session_generation::AssistantStreamAccumulator,
    sqlite_sessions::{BufferedSessionEvents, SessionEventInput, SessionSurfaceOperation},
    wire::WireText,
};
use indexmap::IndexMap;
use serde::Serialize;
use serde_json::value::to_raw_value;
use std::fmt;
use tokio::sync::{watch, Mutex};

#[derive(Serialize)]
#[serde(
    tag = "type",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum AssistantFrame {
    Start {
        attempt_id: WireText,
        revision: u64,
        turn: u64,
        step: u64,
    },
    Chunk {
        attempt_id: WireText,
        revision: u64,
        index: usize,
        time: i64,
        chunk: StreamChunk,
    },
    End {
        attempt_id: WireText,
        revision: u64,
        index: usize,
        outcome: FrameOutcome,
    },
}

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum FrameOutcome {
    Committed { event_type: &'static str, seq: u64 },
    Abandoned,
}

pub struct AssistantSettlement {
    pub seq: u64,
    pub finish: FinishReason,
    pub content: Vec<ContentBlock>,
}

#[derive(Debug)]
pub enum AttemptFailure {
    Provider(ProviderFailure),
    Settlement(String),
    ProviderAndSettlement {
        provider: ProviderFailure,
        settlement: String,
    },
}

impl fmt::Display for AttemptFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Provider(error) => error.fmt(f),
            Self::Settlement(error) => error.fmt(f),
            Self::ProviderAndSettlement {
                provider,
                settlement,
            } => write!(f, "{provider}\nAssistant settlement failed: {settlement}"),
        }
    }
}

impl std::error::Error for AttemptFailure {}

struct Partial {
    kind: BlockType,
    text: Vec<u16>,
    tool_id: Option<WireText>,
    tool_name: Option<WireText>,
    arguments: Vec<u16>,
    closed: Option<ContentBlock>,
}

impl Partial {
    fn new(kind: BlockType) -> Self {
        Self {
            kind,
            text: Vec::new(),
            tool_id: None,
            tool_name: None,
            arguments: Vec::new(),
            closed: None,
        }
    }

    fn block(&self, index: usize) -> ContentBlock {
        if let Some(block) = &self.closed {
            return block.clone();
        }
        match self.kind {
            BlockType::Text => ContentBlock::Text {
                text: WireText(self.text.clone()),
            },
            BlockType::Reasoning => ContentBlock::Reasoning {
                text: WireText(self.text.clone()),
            },
            BlockType::ToolCall => ContentBlock::ToolCall {
                id: self
                    .tool_id
                    .clone()
                    .unwrap_or_else(|| WireText::from(format!("call-{index}").as_str())),
                name: self
                    .tool_name
                    .clone()
                    .unwrap_or_else(|| WireText(Vec::new())),
                arguments: WireText(self.arguments.clone()),
            },
        }
    }
}

#[derive(Default)]
pub(crate) struct Assembly {
    partials: IndexMap<usize, Partial>,
    usage: Option<TokenUsage>,
    finish: Option<FinishReason>,
    replay: Option<ReplayEnvelope>,
}

impl Assembly {
    fn partial(&mut self, index: usize, kind: BlockType) -> &mut Partial {
        self.partials
            .entry(index)
            .or_insert_with(|| Partial::new(kind))
    }

    pub(crate) fn push(&mut self, chunk: &StreamChunk) {
        match chunk {
            StreamChunk::BlockStart { index, block_type } => {
                self.partial(*index, *block_type);
            }
            StreamChunk::TextDelta { index, text }
            | StreamChunk::ReasoningDelta { index, text } => {
                let kind = if matches!(chunk, StreamChunk::TextDelta { .. }) {
                    BlockType::Text
                } else {
                    BlockType::Reasoning
                };
                let partial = self.partial(*index, kind);
                if partial.closed.is_none() {
                    partial.text.extend_from_slice(&text.0);
                }
            }
            StreamChunk::ToolCallDelta {
                index,
                id,
                name,
                arguments_delta,
            } => {
                let partial = self.partial(*index, BlockType::ToolCall);
                if partial.closed.is_none() {
                    partial.tool_id = Some(id.clone());
                    if let Some(name) = name.as_ref().filter(|name| !name.0.is_empty()) {
                        partial.tool_name = Some(name.clone());
                    }
                    partial.arguments.extend_from_slice(&arguments_delta.0);
                }
            }
            StreamChunk::BlockEnd { index, block } => {
                self.partial(*index, block.kind())
                    .closed
                    .get_or_insert_with(|| block.clone());
            }
            StreamChunk::Failed { .. } => {}
            StreamChunk::Usage { usage } => self.usage = Some(usage.clone()),
            StreamChunk::Finish {
                reason,
                replay_state,
            } => {
                self.finish = Some(*reason);
                self.replay = Some(replay_state.clone());
            }
        }
    }

    pub(crate) fn preview(&self) -> Vec<ContentBlock> {
        self.partials
            .iter()
            .map(|(&index, partial)| partial.block(index))
            .collect()
    }

    fn assemble(&self, interrupted: bool) -> (Vec<ContentBlock>, Option<ReplayEnvelope>) {
        let mut blocks = Vec::new();
        let mut keep = Vec::with_capacity(self.partials.len());
        for (&index, partial) in &self.partials {
            let block = partial.block(index);
            let retain = match &block {
                ContentBlock::ToolCall { .. } => {
                    !interrupted && self.finish != Some(FinishReason::MaxTokens)
                }
                ContentBlock::Text { text } | ContentBlock::Reasoning { text } => {
                    !interrupted || !crate::js_text::trim(&text.0).is_empty()
                }
            };
            if retain {
                blocks.push(block);
            }
            keep.push(retain);
        }
        if interrupted {
            // Source keeps the completed-attempt replay envelope. A later
            // request can degrade it if the interrupted prefix no longer aligns.
            keep = self
                .partials
                .iter()
                .map(|(&index, partial)| {
                    self.finish != Some(FinishReason::MaxTokens)
                        || partial.block(index).kind() != BlockType::ToolCall
                })
                .collect();
        }
        let replay = self
            .replay
            .clone()
            .and_then(|replay| replay.retain_blocks(&keep));
        (blocks, replay)
    }
}

#[derive(Default)]
struct Sequence {
    attempt: u64,
    revision: u64,
}

impl Sequence {
    fn start(
        &mut self,
        session: &BufferedSessionEvents,
        turn: u64,
        step: u64,
        emit: &mut impl FnMut(AssistantFrame),
    ) -> WireText {
        self.attempt += 1;
        let attempt_id = WireText(
            session
                .id()
                .0
                .iter()
                .copied()
                .chain(format!(":{}", self.attempt).encode_utf16())
                .collect(),
        );
        emit(AssistantFrame::Start {
            attempt_id: attempt_id.clone(),
            revision: self.revision(),
            turn,
            step,
        });
        attempt_id
    }

    fn revision(&mut self) -> u64 {
        self.revision += 1;
        self.revision
    }
}

pub(crate) struct AssistantAttempts {
    sequence: Mutex<Sequence>,
    stopping: watch::Sender<bool>,
}

impl Default for AssistantAttempts {
    fn default() -> Self {
        Self {
            sequence: Mutex::default(),
            stopping: watch::channel(false).0,
        }
    }
}

impl AssistantAttempts {
    pub(crate) fn shutdown_signal(&self) -> watch::Receiver<bool> {
        self.stopping.subscribe()
    }

    pub(crate) fn is_stopping(&self) -> bool {
        *self.stopping.borrow()
    }

    pub(crate) async fn stop(&self) {
        self.stopping.send_replace(true);
        // Settlement owns the Session until the last attempt writes or abandons.
        drop(self.sequence.lock().await);
    }

    pub(crate) async fn reject_before_transport(
        &self,
        session: &BufferedSessionEvents,
        (turn, step): (u64, u64),
        failure: ProviderFailure,
        mut emit: impl FnMut(AssistantFrame),
    ) -> Result<(), AttemptFailure> {
        let mut sequence = self.sequence.try_lock().map_err(|_| {
            AttemptFailure::Settlement("An assistant attempt is already active".into())
        })?;
        if self.is_stopping() {
            return Err(AttemptFailure::Provider(ProviderFailure::new(
                "ABORTED",
                "Assistant request stopped",
            )));
        }
        let attempt_id = sequence.start(session, turn, step, &mut emit);
        let time = chrono::Utc::now().timestamp_millis();
        let chunk = StreamChunk::Failed {
            reason: FailureFinish::from_failure(failure),
        };
        let mut accumulator = AssistantStreamAccumulator::default();
        let mut index = 0;
        let settled: Result<u64, String> = async {
            let raw = to_raw_value(&chunk).map_err(|error| error.to_string())?;
            accumulator.chunk(time, &raw)?;
            emit(AssistantFrame::Chunk {
                attempt_id: attempt_id.clone(),
                revision: sequence.revision(),
                index: 0,
                time,
                chunk,
            });
            index += 1;
            let input = failed_attempt_input(turn, step, accumulator.serialize()?)?;
            let events = session.append(vec![input])?;
            let event = events.first().ok_or("Missing assistant settlement event")?;
            let seq = serde_json::from_str::<CommittedSequence>(event.get())
                .map_err(|error| error.to_string())?
                .seq;
            session.flush(None).await?;
            Ok(seq)
        }
        .await;
        let outcome = match &settled {
            Ok(seq) => FrameOutcome::Committed {
                event_type: "assistant/attempt",
                seq: *seq,
            },
            Err(_) => FrameOutcome::Abandoned,
        };
        emit(AssistantFrame::End {
            attempt_id,
            revision: sequence.revision(),
            index,
            outcome,
        });
        settled.map(|_| ()).map_err(AttemptFailure::Settlement)
    }

    pub(crate) async fn run(
        &self,
        session: &BufferedSessionEvents,
        turn: u64,
        step: u64,
        provider: &WireText,
        mut stream: MessagesStream,
        mut emit: impl FnMut(AssistantFrame),
    ) -> Result<AssistantSettlement, AttemptFailure> {
        let mut stopping = self.stopping.subscribe();
        let mut sequence = self.sequence.try_lock().map_err(|_| {
            AttemptFailure::Settlement("An assistant attempt is already active".into())
        })?;
        if turn == 0 || step == 0 || *stopping.borrow() {
            return Err(AttemptFailure::Settlement(
                "Assistant attempt requires an active Session step".into(),
            ));
        }
        let model = WireText::from(stream.model());
        let attempt_id = sequence.start(session, turn, step, &mut emit);

        let mut assembly = Assembly::default();
        let mut accumulator = AssistantStreamAccumulator::default();
        let mut index = 0;
        let outcome = loop {
            let next = tokio::select! {
                biased;
                _ = stopping.wait_for(|value| *value) => break Err(ProviderFailure::new("ABORTED", "Assistant attempt stopped")),
                next = stream.next_chunk() => next,
            };
            match next {
                Ok(Some(chunk)) => {
                    let time = chrono::Utc::now().timestamp_millis();
                    let raw = to_raw_value(&chunk)
                        .map_err(|error| error.to_string())
                        .and_then(|raw| accumulator.chunk(time, &raw));
                    if let Err(error) = raw {
                        emit(AssistantFrame::End {
                            attempt_id,
                            revision: sequence.revision(),
                            index,
                            outcome: FrameOutcome::Abandoned,
                        });
                        return Err(AttemptFailure::Settlement(error));
                    }
                    assembly.push(&chunk);
                    emit(AssistantFrame::Chunk {
                        attempt_id: attempt_id.clone(),
                        revision: sequence.revision(),
                        index,
                        time,
                        chunk,
                    });
                    index += 1;
                }
                Ok(None) if *stopping.borrow() || stream.caller_aborted() => {
                    break Err(ProviderFailure::new("ABORTED", "Assistant attempt stopped"));
                }
                Ok(None) => break Ok(()),
                Err(error) => break Err(error),
            }
        };
        let interrupted = outcome.is_err() && (*stopping.borrow() || stream.caller_aborted());
        drop(stream);
        let (content, replay) = assembly.assemble(interrupted);
        let has_message = outcome.is_ok() || interrupted && !content.is_empty();
        let finish = assembly.finish.unwrap_or(FinishReason::Stop);
        let event_type = if has_message {
            "assistant/message"
        } else {
            "assistant/attempt"
        };
        let settled = async {
            if let Err(failure) = &outcome {
                if !interrupted {
                    let time = chrono::Utc::now().timestamp_millis();
                    let chunk = StreamChunk::Failed {
                        reason: FailureFinish::from_failure(failure.clone()),
                    };
                    let raw = to_raw_value(&chunk).map_err(|error| error.to_string())?;
                    accumulator.chunk(time, &raw)?;
                    emit(AssistantFrame::Chunk {
                        attempt_id: attempt_id.clone(), revision: sequence.revision(), index, time, chunk,
                    });
                    index += 1;
                }
            }
            let records = accumulator.serialize()?;
            let input = settlement_input(
                turn,
                step,
                has_message.then_some(content.as_slice()),
                provider,
                &model,
                interrupted,
                replay,
                assembly.usage,
                records,
            )?;
            let mut events = session.append(vec![input])?;
            let seq = serde_json::from_str::<CommittedSequence>(
                events
                    .pop()
                    .ok_or("Missing assistant settlement event")?
                    .get(),
            )
            .map_err(|error| error.to_string())?
            .seq;
            session.flush(None).await?;
            Ok::<u64, String>(seq)
        }
        .await;
        let frame = match &settled {
            Ok(seq) => FrameOutcome::Committed {
                event_type,
                seq: *seq,
            },
            Err(_) => FrameOutcome::Abandoned,
        };
        emit(AssistantFrame::End {
            attempt_id,
            revision: sequence.revision(),
            index,
            outcome: frame,
        });
        match (outcome, settled) {
            (Ok(()), Ok(seq)) => Ok(AssistantSettlement {
                seq,
                finish,
                content,
            }),
            (Err(error), Ok(_)) => Err(AttemptFailure::Provider(error)),
            (Ok(()), Err(error)) => Err(AttemptFailure::Settlement(error)),
            (Err(provider), Err(settlement)) => Err(AttemptFailure::ProviderAndSettlement {
                provider,
                settlement,
            }),
        }
    }
}

#[derive(serde::Deserialize)]
struct CommittedSequence {
    seq: u64,
}

#[derive(Serialize)]
struct Attempt {
    turn: u64,
    step: u64,
    stream: Vec<crate::session_history::Fields>,
}

fn failed_attempt_input(
    turn: u64,
    step: u64,
    stream: Vec<crate::session_history::Fields>,
) -> Result<SessionEventInput, String> {
    SessionEventInput::from_payload(
        WireText::from("assistant/attempt"),
        &Attempt { turn, step, stream },
    )
}

fn settlement_input(
    turn: u64,
    step: u64,
    content: Option<&[ContentBlock]>,
    provider: &WireText,
    model: &WireText,
    interrupted: bool,
    replay: Option<ReplayEnvelope>,
    usage: Option<TokenUsage>,
    stream: Vec<crate::session_history::Fields>,
) -> Result<SessionEventInput, String> {
    let Some(content) = content else {
        return failed_attempt_input(turn, step, stream);
    };
    let attempt = Attempt { turn, step, stream };
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Source<'a> {
        kind: &'static str,
        provider: &'a WireText,
        model: &'a WireText,
        #[serde(skip_serializing_if = "Option::is_none")]
        replay_state: Option<ReplayEnvelope>,
    }
    #[derive(Serialize)]
    struct Message<'a> {
        id: String,
        role: &'static str,
        source: Source<'a>,
        content: &'a [ContentBlock],
    }
    #[derive(Serialize)]
    struct Full<'a> {
        #[serde(flatten)]
        attempt: Attempt,
        message: Message<'a>,
        #[serde(skip_serializing_if = "Option::is_none")]
        interrupted: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        usage: Option<TokenUsage>,
    }
    let message = Message {
        id: uuid::Uuid::new_v4().to_string(),
        role: "assistant",
        content,
        source: Source {
            kind: "model",
            provider,
            model,
            replay_state: replay,
        },
    };
    let mut input = SessionEventInput::from_payload(
        WireText::from("assistant/message"),
        &Full {
            attempt,
            message,
            interrupted: interrupted.then_some(true),
            usage,
        },
    )?;
    input.surface_op = Some(SessionSurfaceOperation::Append);
    Ok(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deepseek_messages::MessagesDecoder;
    use serde_json::{json, Value};

    #[test]
    fn prunes_truncated_tool_and_its_matching_replay_entry() {
        let mut decoder = MessagesDecoder::new("mock".into());
        let mut assembly = Assembly::default();
        let mut stream = AssistantStreamAccumulator::default();
        let events = [
            json!({"type":"message_start","message":{"usage":{"input_tokens":2}}}),
            json!({"type":"content_block_start","index":3,"content_block":{"type":"text","text":"visible"}}),
            json!({"type":"content_block_stop","index":3}),
            json!({"type":"content_block_start","index":4,"content_block":{"type":"tool_use","id":"tool","name":"run","input":{}}}),
            json!({"type":"content_block_delta","index":4,"delta":{"type":"input_json_delta","partial_json":"{"}}),
            json!({"type":"content_block_stop","index":4}),
            json!({"type":"message_delta","delta":{"stop_reason":"max_tokens"},"usage":{"output_tokens":1}}),
            json!({"type":"message_stop"}),
        ];
        for event in events {
            decoder
                .push(
                    format!("data: {event}\n\n").as_bytes(),
                    || {},
                    |chunk| {
                        let raw = to_raw_value(&chunk).unwrap();
                        stream.chunk(1, &raw).unwrap();
                        assembly.push(&chunk);
                    },
                )
                .unwrap();
        }
        let (content, replay) = assembly.assemble(false);
        let input = settlement_input(
            1,
            1,
            Some(&content),
            &WireText::from("deepseek"),
            &WireText::from("mock"),
            false,
            replay,
            assembly.usage,
            stream.serialize().unwrap(),
        )
        .unwrap();
        let data: Value = serde_json::from_str(input.data.get()).unwrap();
        assert_eq!(
            data["message"]["content"],
            json!([{"type":"text","text":"visible"}])
        );
        assert_eq!(
            data["message"]["source"]["replayState"]["blocks"],
            json!([{"type":"text"}])
        );
        assert_eq!(data["usage"]["totalTokens"], 3);
        assert!(data["stream"]
            .as_array()
            .unwrap()
            .iter()
            .any(|chunk| chunk["type"] == "tool-call-chunks"));
    }

    #[test]
    fn interrupted_prefix_keeps_visible_deltas_and_ignores_late_updates() {
        let mut assembly = Assembly::default();
        assembly.push(&StreamChunk::BlockEnd {
            index: 1,
            block: ContentBlock::Text {
                text: WireText::from("closed"),
            },
        });
        assembly.push(&StreamChunk::TextDelta {
            index: 1,
            text: WireText::from("late"),
        });
        assembly.push(&StreamChunk::ToolCallDelta {
            index: 2,
            id: WireText::from("tool"),
            name: Some(WireText::from("run")),
            arguments_delta: WireText::from("{"),
        });
        assembly.push(&StreamChunk::ReasoningDelta {
            index: 3,
            text: WireText::from("  "),
        });
        assembly.push(&StreamChunk::TextDelta {
            index: 4,
            text: WireText::from("partial"),
        });
        let (content, _) = assembly.assemble(true);
        assert_eq!(
            serde_json::to_value(content).unwrap(),
            json!([{"type":"text","text":"closed"},{"type":"text","text":"partial"}])
        );
    }
}
