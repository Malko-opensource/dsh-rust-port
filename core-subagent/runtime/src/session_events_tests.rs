//! Port of session-controller tests/assistant-stream.host.spec.ts plus the
//! delivery guarantees the original's synchronous emit gives listeners.
use super::*;
use crate::{assistant_attempt::FrameOutcome, deepseek_messages::StreamChunk};

fn text(s: &str) -> WireText {
    WireText(s.encode_utf16().collect())
}
fn start(id: &str, revision: u64, turn: u64, step: u64) -> AssistantFrame {
    AssistantFrame::Start { attempt_id: text(id), revision, turn, step }
}
fn chunk(id: &str, revision: u64, index: usize, time: i64, delta: &str) -> AssistantFrame {
    AssistantFrame::Chunk {
        attempt_id: text(id),
        revision,
        index,
        time,
        chunk: StreamChunk::TextDelta { index: 0, text: text(delta) },
    }
}

impl StreamState {
    fn accept_frame(&mut self, frame: &AssistantFrame, durable_cursor: i64) {
        self.accept(Incoming::from_frame(frame), durable_cursor);
    }
}

#[test]
fn replaces_stale_lifecycles_rejects_frame_gaps_and_caches_each_baseline() {
    let mut s = StreamState::default();
    assert_eq!(s.baseline(), r#"{"revision":0}"#);
    s.accept_frame(&start("stale", 2, 1, 1), -1);
    assert_eq!(s.baseline(), r#"{"revision":2}"#);
    s.accept_frame(&start("current", 1, 2, 3), 5);
    assert_eq!(
        s.baseline(),
        r#"{"revision":1,"activeAttempt":{"attemptId":"current","startedAfterSeq":5,"turn":2,"step":3,"nextIndex":0,"stream":[]}}"#
    );
    s.accept_frame(&chunk("other", 2, 0, 4, "lost"), 5);
    assert_eq!(s.baseline(), r#"{"revision":2}"#);
    s.accept_frame(&start("settled", 3, 2, 4), 8);
    s.accept_frame(&chunk("settled", 4, 0, 5, "ok"), 8);
    assert_eq!(
        s.baseline(),
        r#"{"revision":4,"activeAttempt":{"attemptId":"settled","startedAfterSeq":8,"turn":2,"step":4,"nextIndex":1,"stream":[{"type":"text-chunks","time0":5,"index":0,"dt":[],"texts":["ok"]}]}}"#
    );
    s.accept_frame(
        &AssistantFrame::End {
            attempt_id: text("settled"),
            revision: 5,
            index: 1,
            outcome: FrameOutcome::Abandoned,
        },
        9,
    );
    assert_eq!(s.baseline(), r#"{"revision":5}"#);
}

#[test]
fn packs_consecutive_deltas_like_the_original_accumulator() {
    let mut s = StreamState::default();
    s.accept_frame(&start("a", 1, 1, 1), 3);
    s.accept_frame(&chunk("a", 2, 0, 10, "he"), 3);
    s.accept_frame(&chunk("a", 3, 1, 12, "llo"), 3);
    assert!(s.baseline().contains(r#""stream":[{"type":"text-chunks","time0":10,"index":0,"dt":[2],"texts":["he","llo"]}]"#));
}

#[test]
fn baseline_and_ordinal_cut_cover_the_frames_queued_before_it() {
    let hub = SessionSignals::default();
    let id = text("s");
    // The follower subscribes first; frames published before its baseline
    // are queued and then covered by the cut.
    let sub = hub.subscribe();
    hub.publish_assistant(&id, &start("a", 1, 1, 1), 2);
    let (baseline, cut) = hub.assistant_baseline(&id);
    assert!(baseline.contains(r#""attemptId":"a""#));
    match sub.try_next() {
        Some(SessionSignal::Assistant { ordinal, .. }) => assert!(ordinal <= cut, "folded into the baseline"),
        other => panic!("{other:?}"),
    }
    hub.publish_assistant(&id, &chunk("a", 2, 0, 1, "x"), 2);
    match sub.try_next() {
        Some(SessionSignal::Assistant { frame, ordinal, .. }) => {
            assert!(ordinal > cut);
            assert_eq!(
                &*frame,
                r#"{"type":"chunk","attemptId":"a","revision":2,"index":0,"time":1,"chunk":{"type":"text-delta","index":0,"text":"x"}}"#
            )
        }
        other => panic!("{other:?}"),
    }
    // Start frames carry the observed durable cursor.
    hub.publish_assistant(&id, &start("b", 3, 1, 2), 7);
    match sub.try_next() {
        Some(SessionSignal::Assistant { frame, .. }) => assert_eq!(
            &*frame,
            r#"{"type":"start","attemptId":"b","revision":3,"turn":1,"step":2,"startedAfterSeq":7}"#
        ),
        other => panic!("{other:?}"),
    }
    // agent/disposed drops the accumulator; ordinals keep growing.
    hub.publish(SessionSignal::AgentDisposed { id: id.clone(), session: None });
    let (baseline, later) = hub.assistant_baseline(&id);
    assert_eq!(baseline, r#"{"revision":0}"#);
    assert_eq!(later, 3);
}

#[test]
fn close_ends_subscriptions_and_drops_dead_subscribers() {
    let hub = SessionSignals::default();
    let kept = hub.subscribe();
    drop(hub.subscribe());
    hub.publish(SessionSignal::AgentCreated { id: text("x"), session: None });
    assert!(matches!(kept.try_next(), Some(SessionSignal::AgentCreated { .. })));
    assert_eq!(hub.state().subscribers.len(), 1);
    hub.publish(SessionSignal::Disposed { id: text("x") });
    hub.close();
    assert!(kept.is_closed());
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    // A signal queued before the close is still delivered, then the stream ends.
    assert!(matches!(rt.block_on(kept.next()), Some(SessionSignal::Disposed { .. })));
    assert!(rt.block_on(kept.next()).is_none());
    assert!(hub.subscribe().is_closed());
}

/// Codex sesshost1: the reader finds the queue empty, the publisher enqueues
/// the final signal, the Host closes, and only then does the reader look at
/// the closed flag. The signal must still be delivered before `None`.
#[test]
fn next_keeps_a_signal_published_between_its_empty_check_and_the_close() {
    let hub = Arc::new(SessionSignals::default());
    let sub = hub.subscribe();
    let publisher = hub.clone();
    *sub.after_empty.lock().unwrap() = Some(Box::new(move || {
        publisher.publish(SessionSignal::Disposed { id: text("last") });
        publisher.close();
    }));
    let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
    assert!(matches!(rt.block_on(sub.next()), Some(SessionSignal::Disposed { .. })));
    assert!(rt.block_on(sub.next()).is_none());
}

/// The same sequence with real threads: every signal published before the
/// close reaches a reader that is already waiting.
#[test]
fn next_concurrent_with_publish_and_close_delivers_everything() {
    for round in 0..300 {
        let hub = Arc::new(SessionSignals::default());
        let sub = hub.subscribe();
        let reader = std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
            rt.block_on(async {
                let mut seen = 0;
                while sub.next().await.is_some() {
                    seen += 1;
                }
                seen
            })
        });
        let publisher = hub.clone();
        let writer = std::thread::spawn(move || {
            for _ in 0..(round % 5 + 1) {
                publisher.publish(SessionSignal::Disposed { id: text("x") });
            }
            publisher.close();
        });
        writer.join().unwrap();
        assert_eq!(reader.join().unwrap(), round % 5 + 1, "round {round}");
    }
}

/// Integrator ask 26: spine Agents emit `agent/assistant-stream` with the
/// original `AssistantStreamFrame` JSON. Folding and delivering it must equal
/// the native producer's frames, with the start cursor derived from the
/// Session's committed count (`seq === 0 ? -1 : seq - 1`).
#[test]
fn spine_frame_values_fold_and_deliver_like_native_frames() {
    let native = SessionSignals::default();
    let spine = SessionSignals::default();
    let id = text("s");
    let (native_sub, spine_sub) = (native.subscribe(), spine.subscribe());
    let frames = [start("a", 1, 1, 1), chunk("a", 2, 0, 10, "he"), chunk("a", 3, 1, 12, "llo")];
    for (frame, seq) in frames.iter().zip([0u64, 4, 4]) {
        native.publish_assistant(&id, frame, if seq == 0 { -1 } else { seq as i64 - 1 });
        spine.publish_assistant_value(&id, seq, &serde_json::to_value(frame).unwrap()).unwrap();
    }
    assert_eq!(spine.assistant_baseline(&id), native.assistant_baseline(&id));
    assert!(spine.assistant_baseline(&id).0.contains(r#""startedAfterSeq":-1"#));
    for _ in 0..3 {
        match (native_sub.try_next(), spine_sub.try_next()) {
            (Some(SessionSignal::Assistant { frame: a, ordinal: x, .. }), Some(SessionSignal::Assistant { frame: b, ordinal: y, .. })) => {
                assert_eq!((&*a, x), (&*b, y))
            }
            other => panic!("{other:?}"),
        }
    }
    // A JS producer's integral floats count as integers; the start frame
    // gains startedAfterSeq after its own keys.
    let value = serde_json::json!({"type": "start", "attemptId": "b", "revision": 4.0, "turn": 1, "step": 2});
    spine.publish_assistant_value(&id, 9, &value).unwrap();
    match spine_sub.try_next() {
        Some(SessionSignal::Assistant { frame, .. }) => {
            assert!(frame.starts_with(r#"{"type":"start","attemptId":"b","revision":4"#), "{frame}");
            assert!(frame.ends_with(r#","turn":1,"step":2,"startedAfterSeq":8}"#), "{frame}");
        }
        other => panic!("{other:?}"),
    }
    assert!(spine.assistant_baseline(&id).0.starts_with(r#"{"revision":4,"activeAttempt":{"attemptId":"b","startedAfterSeq":8"#));
    // Not a frame: refused, nothing folded or delivered.
    assert!(spine.publish_assistant_value(&id, 9, &serde_json::json!({"type": "delta"})).is_err());
    assert!(spine_sub.try_next().is_none());
}

/// Grok sesshost4 should-fix 2: a fold after subscribing stops at the first
/// queued `session/event` of the id, and folds nothing when a creation of the
/// id is queued (a rebind after the subscription), wherever it is queued.
#[test]
fn queued_fold_stops_at_the_first_event_and_skips_a_rebound_id() {
    let signals = SessionSignals::default();
    let queue = signals.subscribe();
    let (id, other) = (text("s"), text("o"));
    let blank = |id: &WireText| {
        Arc::new(Header {
            version: crate::session_files::CURRENT,
            stored_version: crate::session_files::CURRENT,
            id: id.clone(),
            created_at: 1,
            cwd: None,
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        })
    };
    let published = |id: &WireText, count: usize| SessionSignal::Published {
        id: id.clone(),
        count,
        activity: Vec::new(),
        events: Arc::from(vec![RawValue::from_string("{}".into()).unwrap()]),
    };
    assert_eq!(queue.queued_fold(&id), QueuedFold::Whole);
    signals.publish(published(&other, 9));
    signals.publish(SessionSignal::Created { id: other.clone(), count: 0, header: blank(&other), inherited: 0, seed: Arc::from(Vec::new()) });
    assert_eq!(queue.queued_fold(&id), QueuedFold::Whole);
    signals.publish(published(&id, 4));
    signals.publish(published(&id, 5));
    assert_eq!(queue.queued_fold(&id), QueuedFold::Before(3));
    signals.publish(SessionSignal::Disposed { id: id.clone() });
    assert_eq!(queue.queued_fold(&id), QueuedFold::Before(3));
    signals.publish(SessionSignal::Created { id: id.clone(), count: 0, header: blank(&id), inherited: 0, seed: Arc::from(Vec::new()) });
    assert_eq!(queue.queued_fold(&id), QueuedFold::Skip);
}
