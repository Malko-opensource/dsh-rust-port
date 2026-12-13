//! Reconnectable assistant preview and durable progress of a live Session.
use crate::{
    assistant_attempt::{Assembly, AssistantFrame, FrameOutcome},
    deepseek_messages::ContentBlock,
    wire::WireText,
};
use serde::Serialize;
use std::sync::Mutex;
use tokio::sync::watch;

pub struct SessionOutput {
    state: Mutex<State>,
    changed: watch::Sender<u64>,
}

struct State {
    revision: u64,
    frame_revision: u64,
    durable_cursor: i64,
    closed: bool,
    running: bool,
    active: Option<Attempt>,
}

struct Attempt {
    id: WireText,
    turn: u64,
    step: u64,
    started_after_seq: i64,
    next_index: usize,
    assembly: Assembly,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputSnapshot {
    pub revision: u64,
    durable_cursor: i64,
    pub closed: bool,
    running: bool,
    active: Option<AttemptSnapshot>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AttemptSnapshot {
    attempt_id: WireText,
    turn: u64,
    step: u64,
    started_after_seq: i64,
    blocks: Vec<ContentBlock>,
}

impl Default for SessionOutput {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                revision: 0,
                frame_revision: 0,
                durable_cursor: -1,
                closed: false,
                running: false,
                active: None,
            }),
            changed: watch::channel(0).0,
        }
    }
}

impl SessionOutput {
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.changed.subscribe()
    }

    pub fn snapshot(&self) -> OutputSnapshot {
        let state = self.state.lock().unwrap();
        OutputSnapshot {
            revision: state.revision,
            durable_cursor: state.durable_cursor,
            closed: state.closed,
            running: state.running,
            active: state.active.as_ref().map(|attempt| AttemptSnapshot {
                attempt_id: attempt.id.clone(),
                turn: attempt.turn,
                step: attempt.step,
                started_after_seq: attempt.started_after_seq,
                blocks: attempt.assembly.preview(),
            }),
        }
    }

    pub(super) fn accept(&self, frame: &AssistantFrame) {
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return;
        }
        let revision = match frame {
            AssistantFrame::Start { revision, .. }
            | AssistantFrame::Chunk { revision, .. }
            | AssistantFrame::End { revision, .. } => *revision,
        };
        if matches!(frame, AssistantFrame::Start { revision: 1, .. }) {
            state.frame_revision = 0;
            state.active = None;
        }
        let expected = state.frame_revision + 1;
        state.frame_revision = revision;
        if revision != expected {
            state.active = None;
        } else {
            match frame {
                AssistantFrame::Start {
                    attempt_id,
                    turn,
                    step,
                    ..
                } => {
                    state.active = Some(Attempt {
                        id: attempt_id.clone(),
                        turn: *turn,
                        step: *step,
                        started_after_seq: state.durable_cursor,
                        next_index: 0,
                        assembly: Assembly::default(),
                    });
                }
                AssistantFrame::Chunk {
                    attempt_id,
                    index,
                    chunk,
                    ..
                } => {
                    if let Some(active) = state
                        .active
                        .as_mut()
                        .filter(|active| active.id == *attempt_id && active.next_index == *index)
                    {
                        active.assembly.push(chunk);
                        active.next_index += 1;
                    } else {
                        state.active = None;
                    }
                }
                AssistantFrame::End { outcome, .. } => {
                    state.active = None;
                    if let FrameOutcome::Committed { seq, .. } = outcome {
                        state.durable_cursor = state.durable_cursor.max(*seq as i64);
                    }
                }
            }
        }
        self.notify(&mut state);
    }

    pub(super) fn set_running(&self, running: bool) {
        let mut state = self.state.lock().unwrap();
        if !state.closed && state.running != running {
            state.running = running;
            self.notify(&mut state);
        }
    }

    pub(super) fn committed(&self, cursor: i64) {
        let mut state = self.state.lock().unwrap();
        if !state.closed && cursor > state.durable_cursor {
            state.durable_cursor = cursor;
            self.notify(&mut state);
        }
    }

    pub(super) fn close(&self) {
        let mut state = self.state.lock().unwrap();
        if !state.closed {
            state.closed = true;
            state.active = None;
            self.notify(&mut state);
        }
    }

    fn notify(&self, state: &mut State) {
        state.revision += 1;
        self.changed.send_replace(state.revision);
    }
}
