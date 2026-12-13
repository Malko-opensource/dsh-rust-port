//! `stream.ts`: the bounded output queue of one Remote stream generation. A slow follower fails explicitly; a later
//! attachment recovers from the screen.
use super::types::TerminalFrame;
use crate::plugin_host::registries::Signal;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;

pub const OVERFLOW: &str =
    "Terminal output consumer exceeded its buffer; reconnect to recover the current screen";

#[derive(Default)]
struct State {
    queue: VecDeque<(TerminalFrame, usize)>,
    bytes: usize,
    closed: bool,
    finished: bool,
    failure: Option<String>,
}

/// `TerminalFollower`.
pub struct TerminalFollower {
    max_bytes: usize,
    state: Mutex<State>,
    wake: Notify,
}

impl TerminalFollower {
    /// `new TerminalFollower(maxBytes)`: at most `max_bytes` queued UTF-8 frame bytes.
    pub fn new(max_bytes: usize) -> Arc<Self> {
        Arc::new(Self {
            max_bytes,
            state: Mutex::default(),
            wake: Notify::new(),
        })
    }

    /// Whether this attachment still accepts input and output.
    pub fn active(&self) -> bool {
        let state = self.state.lock().unwrap();
        !state.closed && !state.finished
    }

    /// Queue a frame, or fail this follower when its byte limit would be exceeded.
    pub fn push(&self, frame: TerminalFrame) {
        let overflow = {
            let mut state = self.state.lock().unwrap();
            if state.closed || state.finished {
                return;
            }
            let bytes = frame.encoded_bytes();
            if state.bytes + bytes > self.max_bytes {
                true
            } else {
                state.queue.push_back((frame, bytes));
                state.bytes += bytes;
                false
            }
        };
        if overflow {
            self.fail(OVERFLOW.into());
        } else {
            self.wake.notify_one();
        }
    }

    /// Fail this attachment without stopping its terminal; ignored after finish or close.
    pub fn fail(&self, error: String) {
        {
            let mut state = self.state.lock().unwrap();
            if state.closed || state.finished {
                return;
            }
            state.failure = Some(error);
        }
        self.close();
    }

    /// Finish after delivering every queued frame, including the final exit state.
    pub fn finish(&self) {
        self.state.lock().unwrap().finished = true;
        self.wake.notify_one();
    }

    /// Stop this follower without stopping its terminal; queued frames are discarded.
    pub fn close(&self) {
        {
            let mut state = self.state.lock().unwrap();
            state.closed = true;
            state.queue.clear();
            state.bytes = 0;
        }
        self.wake.notify_one();
    }

    /// `read(signal)`: the ordered frames until detached, finished or failed. Dropping the reader closes the follower.
    pub fn read(self: &Arc<Self>, signal: Signal) -> FollowerReader {
        if *signal.borrow() {
            self.close();
        }
        FollowerReader {
            follower: self.clone(),
            signal,
            done: false,
        }
    }
}

/// The consuming side of one follower.
pub struct FollowerReader {
    follower: Arc<TerminalFollower>,
    signal: Signal,
    done: bool,
}

impl FollowerReader {
    /// The next frame; `None` at the end; `Some(Err)` once with the failure that ended it.
    pub async fn next(&mut self) -> Option<Result<TerminalFrame, String>> {
        if self.done {
            return None;
        }
        loop {
            let notified = self.follower.wake.notified();
            {
                let mut state = self.follower.state.lock().unwrap();
                if !state.closed {
                    if let Some((frame, bytes)) = state.queue.pop_front() {
                        state.bytes -= bytes;
                        return Some(Ok(frame));
                    }
                }
                if state.closed || state.finished {
                    let failure = state.failure.clone();
                    drop(state);
                    self.done = true;
                    self.follower.close();
                    return failure.map(Err);
                }
            }
            let mut signal = self.signal.clone();
            if signal.has_changed().is_err() && !*signal.borrow() {
                // The abort sender is gone: no abort can arrive any more.
                notified.await;
                continue;
            }
            tokio::select! {
                _ = notified => {}
                aborted = signal.wait_for(|aborted| *aborted) => {
                    if aborted.is_ok() {
                        self.follower.close();
                    }
                }
            }
        }
    }
}

impl Drop for FollowerReader {
    fn drop(&mut self) {
        self.follower.close();
    }
}
