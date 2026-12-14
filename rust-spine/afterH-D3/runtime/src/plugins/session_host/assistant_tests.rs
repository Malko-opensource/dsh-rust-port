//! The follow `assistantStream` fold and opening cut against values recorded
//! from the original `SessionAssistantStreamsListener` / `SessionAssistantStreamAccumulator`
//! (`recorder/record-assistant.mjs` → `testdata/assistant_stream.json`).
use crate::{
    assistant_attempt::{AssistantFrame, FrameOutcome},
    deepseek_messages::{BlockType, StreamChunk},
    session_events::{SessionSignal, SessionSignals},
    wire::WireText,
};
use serde_json::Value;

fn text(value: &Value) -> WireText {
    WireText::from(value.as_str().unwrap())
}

fn stream_chunk(chunk: &Value) -> StreamChunk {
    let index = chunk["index"].as_u64().unwrap() as usize;
    match chunk["type"].as_str().unwrap() {
        "text-delta" => StreamChunk::TextDelta { index, text: text(&chunk["text"]) },
        "reasoning-delta" => StreamChunk::ReasoningDelta { index, text: text(&chunk["text"]) },
        "tool-call-delta" => StreamChunk::ToolCallDelta {
            index,
            id: text(&chunk["id"]),
            name: chunk.get("name").map(text),
            arguments_delta: text(&chunk["argumentsDelta"]),
        },
        "block-start" => StreamChunk::BlockStart {
            index,
            block_type: match chunk["blockType"].as_str().unwrap() {
                "text" => BlockType::Text,
                "reasoning" => BlockType::Reasoning,
                _ => BlockType::ToolCall,
            },
        },
        other => panic!("unrecorded chunk type {other}"),
    }
}

fn frame(frame: &Value) -> AssistantFrame {
    let attempt_id = text(&frame["attemptId"]);
    let revision = frame["revision"].as_u64().unwrap();
    match frame["type"].as_str().unwrap() {
        "start" => AssistantFrame::Start {
            attempt_id,
            revision,
            turn: frame["turn"].as_u64().unwrap(),
            step: frame["step"].as_u64().unwrap(),
        },
        "chunk" => AssistantFrame::Chunk {
            attempt_id,
            revision,
            index: frame["index"].as_u64().unwrap() as usize,
            time: frame["time"].as_i64().unwrap(),
            chunk: stream_chunk(&frame["chunk"]),
        },
        _ => AssistantFrame::End {
            attempt_id,
            revision,
            index: frame["index"].as_u64().unwrap() as usize,
            outcome: match frame["outcome"]["kind"].as_str().unwrap() {
                "committed" => FrameOutcome::Committed {
                    event_type: "assistant/message",
                    seq: frame["outcome"]["seq"].as_u64().unwrap(),
                },
                _ => FrameOutcome::Abandoned,
            },
        },
    }
}

/// `agent.session.seq === 0 ? -1 : seq - 1`: the last committed seq at emission.
fn cursor(step: &Value) -> i64 {
    step["seq"].as_i64().unwrap() - 1
}

#[test]
fn assistant_baselines_fold_every_recorded_frame_like_the_original() {
    let data: Value = serde_json::from_str(include_str!("testdata/assistant_stream.json")).unwrap();
    let hub = SessionSignals::default();
    let id = WireText::from("s");
    let steps = data["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 22);
    for (index, (step, expected)) in steps.iter().zip(data["folds"].as_array().unwrap()).enumerate() {
        hub.publish_assistant(&id, &frame(&step["frame"]), cursor(step));
        let (baseline, _) = hub.assistant_baseline(&id);
        assert_eq!(serde_json::from_str::<Value>(&baseline).unwrap(), *expected, "fold {index}: {}", step["frame"]);
    }
}

#[test]
fn a_follow_opening_cut_queues_exactly_the_later_frames() {
    let data: Value = serde_json::from_str(include_str!("testdata/assistant_stream.json")).unwrap();
    let hub = SessionSignals::default();
    let id = WireText::from("s");
    let cut = data["cut"].as_u64().unwrap() as usize;
    let steps = data["steps"].as_array().unwrap();
    // The follower subscribes first, then snapshots the accumulator after its
    // history opening; frames queued up to the cut are already folded.
    let subscription = hub.subscribe();
    for step in &steps[..cut] {
        hub.publish_assistant(&id, &frame(&step["frame"]), cursor(step));
    }
    let (baseline, ordinal_cut) = hub.assistant_baseline(&id);
    assert_eq!(serde_json::from_str::<Value>(&baseline).unwrap(), data["opening"]);
    // Another Session's frames never reach this follower's stream.
    hub.publish_assistant(&WireText::from("t"), &frame(&steps[0]["frame"]), -1);
    for step in &steps[cut..] {
        hub.publish_assistant(&id, &frame(&step["frame"]), cursor(step));
    }
    let mut frames = Vec::new();
    while let Some(signal) = subscription.try_next() {
        if let SessionSignal::Assistant { id: from, frame, ordinal } = signal {
            if from == id && ordinal > ordinal_cut {
                frames.push(serde_json::from_str::<Value>(&format!(r#"{{"type":"assistant-stream","frame":{frame}}}"#)).unwrap());
            }
        }
    }
    assert_eq!(frames.len(), data["frames"].as_array().unwrap().len());
    for (index, (actual, expected)) in frames.iter().zip(data["frames"].as_array().unwrap()).enumerate() {
        assert_eq!(actual, expected, "frame {index}");
    }
}
