//! Live (attached-writer) host behaviour against values recorded from the
//! pinned original (`recorder/record-control.mjs` → `testdata/control.json`).
use super::SessionHost;
use crate::{
    projection_cache::ProjectionRegistry,
    session_events::{SessionSignal, SessionSignals},
    session_files::{Encoding, Header, SessionStore, CURRENT},
    sqlite_sessions::{LiveSqliteSessions, SessionEventInput, SessionSurfaceOperation},
    wire::WireText,
};
use serde_json::{json, Value};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

const RECORDED: &str = include_str!("testdata/control.json");

struct Fixture {
    _root: tempfile::TempDir,
    cwd: WireText,
    host: SessionHost,
    live: Arc<LiveSqliteSessions>,
    signals: Arc<SessionSignals>,
}

fn fixture() -> Fixture {
    // Temporary files stay in the worker's check folder.
    let work = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../work");
    std::fs::create_dir_all(&work).unwrap();
    let root = tempfile::Builder::new().prefix("live-").tempdir_in(&work).unwrap();
    let cwd = dunce::canonicalize(root.path()).unwrap();
    let store = Arc::new(SessionStore { root: root.path().join("sessions"), encoding: Encoding::Plain, cache: None });
    let signals = Arc::new(SessionSignals::default());
    let live = Arc::new(LiveSqliteSessions::new(store.clone()).with_signals(Some(signals.clone())));
    let mut host = SessionHost::new(store);
    host.live = Some(live.clone());
    host.signals = Some(signals.clone());
    host.projections = Some(ProjectionRegistry::configured(|_| true));
    let cwd = WireText(crate::workspaces::path_units(&cwd).unwrap());
    Fixture { _root: root, cwd, host, live, signals }
}

fn header(f: &Fixture, id: &str, preset: Option<&str>) -> Header {
    Header {
        version: CURRENT,
        stored_version: CURRENT,
        id: WireText::from(id),
        created_at: 1,
        cwd: Some(f.cwd.clone()),
        parent: None,
        seeded: false,
        origin: None,
        delegation_depth: 0,
        agent_preset: preset.map(WireText::from),
    }
}

fn input(step: &Value) -> SessionEventInput {
    let surface_op = (step["options"]["surfaceOp"] == "append").then_some(SessionSurfaceOperation::Append);
    SessionEventInput {
        event_type: WireText::from(step["type"].as_str().unwrap()),
        data: serde_json::value::to_raw_value(&step["data"]).unwrap(),
        source_event_seqs: None,
        surface_op,
    }
}

/// Prompt times differ between runs; compare their presence only.
fn normalize(mut value: Value) -> Value {
    fn walk(value: &mut Value) {
        match value {
            Value::Object(map) => {
                for (key, child) in map.iter_mut() {
                    if key == "lastPromptAt" && child.is_number() {
                        *child = json!("<time>");
                    } else {
                        walk(child);
                    }
                }
            }
            Value::Array(items) => items.iter_mut().for_each(walk),
            _ => {}
        }
    }
    walk(&mut value);
    value
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap()
}

async fn next(source: &mut (impl crate::host_stream::FrameSource + ?Sized)) -> Value {
    labeled(source, "frame").await
}

async fn labeled(source: &mut (impl crate::host_stream::FrameSource + ?Sized), label: &str) -> Value {
    let frame = tokio::time::timeout(Duration::from_secs(5), source.next())
        .await
        .unwrap_or_else(|_| panic!("{label} within 5s"))
        .expect("open stream")
        .expect("frame");
    serde_json::from_str(&frame).unwrap()
}

#[test]
fn control_follow_and_projections_replay_the_recorded_original_session() {
    let data: Value = serde_json::from_str(RECORDED).unwrap();
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let first = f.live.create(&header(&f, "first", None), None).unwrap().unwrap();
    first
        .append(vec![input(&json!({"type": "session/title", "data": {"title": "Before", "messageSeqs": [], "source": {"kind": "user"}}}))])
        .unwrap();
    let emitted = Arc::new(Mutex::new(Vec::<(String, String)>::new()));
    let sink = emitted.clone();
    let forward = f
        .host
        .remote_event_task(Arc::new(move |event: &str, args: &[crate::wire_json::WireJson]| {
            sink.lock().unwrap().push((event.to_owned(), serde_json::to_string(args).unwrap()));
            Ok(())
        }))
        .unwrap();
    let forward = rt.spawn(forward);
    let mut control = f.host.control().unwrap();
    let follow_request = serde_json::from_value(json!({"address": {"kind": "session", "sessionId": "first"}})).unwrap();
    let mut follower = f.host.follow(&follow_request).unwrap();
    let mut writers = vec![("first".to_owned(), first)];
    for step in data["script"].as_array().unwrap() {
        let id = step["sessionId"].as_str().unwrap();
        if !writers.iter().any(|(name, _)| name == id) {
            let preset = (id == "second").then_some("preset-a");
            writers.push((id.to_owned(), f.live.create(&header(&f, id, preset), None).unwrap().unwrap()));
        }
        let writer = &writers.iter().find(|(name, _)| name == id).unwrap().1;
        let records = writer.append(vec![input(step)]).unwrap();
        let record: Value = serde_json::from_str(records[0].get()).unwrap();
        assert_eq!(record["seq"], step["seq"]);
    }
    rt.block_on(async {
        let recorded = data["frames"].as_array().unwrap();
        for (index, expected) in recorded.iter().enumerate() {
            assert_eq!(normalize(labeled(&mut control, &format!("control frame {index}")).await), normalize(expected.clone()), "control frame {index}");
        }
        // The opening covers seq 0; every later durable event follows in order.
        let opening = labeled(&mut follower, "follow opening").await;
        assert_eq!(opening["type"], "snapshot");
        assert_eq!(opening["cursor"], 0);
        assert_eq!(normalize(opening["projections"].clone()), normalize(recorded[0]["value"]["projections"]["first"].clone()));
        for seq in 1..=7 {
            let frame = labeled(&mut follower, &format!("follow seq {seq}")).await;
            assert_eq!((frame["type"].clone(), frame["event"]["seq"].clone()), (json!("event"), json!(seq)));
        }
    });
    for case in data["projections"].as_array().unwrap() {
        let packet = rt.block_on(f.host.call("session/projections", &case["request"].to_string()));
        let actual = match packet {
            Ok(text) => serde_json::from_str::<Value>(&text).unwrap(),
            Err(text) => json!({"ok": false, "error": serde_json::from_str::<Value>(&text).unwrap()}),
        };
        assert_eq!(normalize(actual), normalize(case["result"].clone()), "projections {}", case["request"]);
    }
    // Disposal removes the Session from control state and announces it.
    let (_, second) = writers.remove(1);
    rt.block_on(f.live.dispose(&second)).unwrap();
    f.signals.close();
    rt.block_on(async {
        assert!(tokio::time::timeout(Duration::from_secs(5), control.next_frame()).await.unwrap().is_none());
        forward.await.unwrap();
    });
    let emitted = emitted.lock().unwrap();
    let names: Vec<&str> = emitted.iter().map(|(name, _)| name.as_str()).collect();
    // `first` was created before the forwarder subscribed.
    assert_eq!(names, ["api-session/activity", "api-session/added", "api-session/added", "api-session/removed"]);
    let activity: Value = serde_json::from_str(&emitted[0].1).unwrap();
    assert_eq!(activity[0], "first");
    assert!(activity[1].is_number());
    let added: Value = serde_json::from_str(&emitted[1].1).unwrap();
    assert_eq!(added[0]["sessionId"], "second");
    assert_eq!(added[0]["agentAvailable"], false);
    assert_eq!(added[0]["running"], false);
    assert_eq!(emitted[3].1, r#"["second"]"#);
}

#[test]
fn control_refuses_arguments_and_remote_access_serves_the_owner_baseline() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let mut args = crate::wire::WireMap::<Box<serde_json::value::RawValue>>::default();
    let control = super::routes::control_route(f.host.clone());
    assert!(control(&args).is_ok());
    let access = super::routes::remote_access_route(Some(f.signals.clone()));
    let mut owner = access(&args).ok().unwrap();
    rt.block_on(async {
        assert_eq!(next(owner.as_mut()).await, json!({"type": "baseline", "owner": true}));
        // Silent until the Host unloads, then the stream ends without an error.
        assert!(tokio::time::timeout(Duration::from_millis(50), owner.next()).await.is_err());
        f.signals.close();
        assert!(tokio::time::timeout(Duration::from_secs(5), owner.next()).await.unwrap().is_none());
    });
    args.insert(WireText::from("x"), serde_json::value::to_raw_value(&1).unwrap());
    let failure: Value = serde_json::from_str(&control(&args).err().unwrap()).unwrap();
    assert_eq!(failure["code"], "gateway/arguments-invalid");
    assert_eq!(failure["details"], json!({"endpoint": "session/control"}));
    let failure: Value = serde_json::from_str(&access(&args).err().unwrap()).unwrap();
    assert_eq!(failure["details"], json!({"endpoint": "remoteAccess/follow"}));
}

/// Port of `session-rename.host.spec.ts`.
#[test]
fn rename_appends_a_normalized_user_title_and_maps_failures() {
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let session = f.live.create(&header(&f, "session-rename", None), None).unwrap().unwrap();
    session.append(vec![input(&json!({"type": "turn/start", "data": {"turn": 1}}))]).unwrap();
    let agents = Arc::new(crate::live_agents::LiveAgents::new(Some(f.live.clone())));
    f.host.agents = Some(agents.clone());
    let call = |host: &SessionHost, request: Value| {
        rt.block_on(host.call("session/rename", &request.to_string()))
            .map(|text| serde_json::from_str::<Value>(&text).unwrap())
            .map_err(|text| serde_json::from_str::<Value>(&text).unwrap())
    };
    // No session-title service mounted.
    let failure = call(&f.host, json!({"sessionId": "session-rename", "title": "name"})).unwrap_err();
    assert_eq!(failure["code"], "gateway/internal");
    assert!(failure["message"].as_str().unwrap().contains("mounts no session-title service"));
    f.host.title_max_bytes = Some(120);
    let renamed = call(&f.host, json!({"sessionId": "session-rename", "title": "  new   name  "})).unwrap();
    assert_eq!(renamed, json!({"ok": true, "value": {"title": "new name", "seq": 1}}));
    let events = session.logical_events().unwrap();
    let event: Value = serde_json::from_str(&events[1]).unwrap();
    assert_eq!((event["type"].clone(), event["seq"].clone()), (json!("session/title"), json!(1)));
    assert_eq!(event["data"], json!({"title": "new name", "messageSeqs": [], "source": {"kind": "user"}}));
    // U+200B normalizes to empty host-side.
    let failure = call(&f.host, json!({"sessionId": "session-rename", "title": " \u{200b} "})).unwrap_err();
    assert_eq!(
        failure,
        json!({"code": "session/title-invalid", "message": "session title must contain visible characters", "details": {"sessionId": "session-rename"}})
    );
    let failure = call(&f.host, json!({"sessionId": "missing", "title": "name"})).unwrap_err();
    assert_eq!(failure, json!({"code": "session/not-found", "message": "session \"missing\" not found", "details": {"sessionId": "missing"}}));
    let failure = call(&f.host, json!({"sessionId": "session-rename"})).unwrap_err();
    assert_eq!(failure["code"], "gateway/input-invalid");
    rt.block_on(agents.close()).unwrap();
}

/// `sessionQuery.observeSession`: live-preferred cut, cold read after disposal, typed absence.
#[test]
fn observe_session_prefers_the_live_log_and_reads_cold_otherwise() {
    use super::session_query::observe::SessionObserver;
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let session = f.live.create(&header(&f, "observed", Some("preset-a")), None).unwrap().unwrap();
    session
        .append(vec![input(&json!({"type": "session/title", "data": {"title": "Seen", "messageSeqs": [], "source": {"kind": "user"}}}))])
        .unwrap();
    let (_abort, signal) = tokio::sync::watch::channel(false);
    let live = rt.block_on(f.host.observe_session("observed", signal.clone())).unwrap();
    assert_eq!(live.header["id"], "observed");
    assert_eq!(live.header["agentPreset"], "preset-a");
    assert_eq!(live.inherited_event_count, 0);
    assert_eq!(live.events.len(), 1);
    assert_eq!(live.events[0]["type"], "session/title");
    let projections = live.projections.clone().unwrap();
    assert_eq!(projections["title"], "Seen");
    assert_eq!(projections["agentPreset"], "preset-a");
    rt.block_on(f.live.dispose(&session)).unwrap();
    let cold = rt.block_on(f.host.observe_session("observed", signal.clone())).unwrap();
    assert_eq!(cold, live);
    let missing = rt.block_on(f.host.observe_session("missing", signal)).unwrap_err();
    assert_eq!((missing.code, missing.message.as_str()), ("SESSION_QUERY_SESSION_NOT_FOUND", "session \"missing\" not found"));
    let (abort, signal) = tokio::sync::watch::channel(false);
    abort.send(true).unwrap();
    let aborted = rt.block_on(f.host.observe_session("observed", signal)).unwrap_err();
    assert_eq!((aborted.code, aborted.message.as_str()), ("SESSION_QUERY_ABORTED", "session observation was aborted"));
    // Without a registry the observation carries no projections.
    let mut bare = f.host.clone();
    bare.projections = None;
    let (_abort, signal) = tokio::sync::watch::channel(false);
    assert_eq!(rt.block_on(bare.observe_session("observed", signal)).unwrap().projections, None);
}

/// `assistantStream: true` on a side Session (ordinary address) and a subagent
/// child (parent address): the opening carries the assistant baseline, then
/// assistant and event frames arrive in publication order; without the flag
/// only events follow.
///
/// Hand-bound: writers are bound through `LiveSqliteSessions::create` and
/// frames are published into the hub directly, so this covers the follow side
/// only. Spine-created Agents do not reach `LiveAgents` (and so publish no
/// frames) until integrator ask 26 lands; the producer path is blocked on it.
#[test]
fn follow_streams_hand_bound_assistant_frames_for_side_and_subagent_children() {
    use crate::assistant_attempt::AssistantFrame;
    use crate::deepseek_messages::StreamChunk;
    let mut f = fixture();
    // Parent-addressed reads need the mounted identity unit.
    f.host.projections = Some(super::with_subagent_unit(ProjectionRegistry::configured(|_| true)));
    let rt = runtime();
    let _context = rt.enter();
    let _parent = f.live.create(&header(&f, "parent", None), None).unwrap().unwrap();
    let mut side_header = header(&f, "side", None);
    side_header.origin = Some("side".into());
    side_header.parent = Some(WireText::from("parent"));
    let side = f.live.create(&side_header, None).unwrap().unwrap();
    let mut child_header = header(&f, "child", None);
    child_header.origin = Some("subagent".into());
    child_header.parent = Some(WireText::from("parent"));
    child_header.delegation_depth = 1;
    let child = f.live.create(&child_header, None).unwrap().unwrap();
    child
        .append(vec![input(&json!({"type": "subagent/descriptor", "data": {"version": 3, "mode": "one-shot", "provider": "test", "label": "child"}}))])
        .unwrap();
    let start = |id: &str| AssistantFrame::Start { attempt_id: WireText::from(id), revision: 1, turn: 1, step: 1 };
    let chunk = |id: &str| AssistantFrame::Chunk {
        attempt_id: WireText::from(id),
        revision: 2,
        index: 0,
        time: 5,
        chunk: StreamChunk::TextDelta { index: 0, text: WireText::from("hi") },
    };
    let open = |request: Value| f.host.follow(&serde_json::from_value(request).unwrap()).unwrap();

    // A frame before the opening lands in the baseline, not the queue.
    f.signals.publish_assistant(&WireText::from("side"), &start("side-a"), -1);
    let mut side_follow = open(json!({"address": {"kind": "session", "sessionId": "side"}, "assistantStream": true}));
    let mut plain = open(json!({"address": {"kind": "session", "sessionId": "side"}}));
    let mut child_follow = open(json!({
        "address": {"kind": "subagent", "parentSessionId": "parent", "childSessionId": "child", "mode": "one-shot"},
        "assistantStream": true,
    }));
    side.append(vec![input(&json!({"type": "turn/start", "data": {"turn": 1}}))]).unwrap();
    f.signals.publish_assistant(&WireText::from("side"), &chunk("side-a"), 0);
    f.signals.publish_assistant(&WireText::from("child"), &start("child-a"), 0);
    // Published after the chunk: each read stops at its own publication's count,
    // so this event follows the chunk even though both are queued before any read.
    side.append(vec![input(&json!({"type": "turn/start", "data": {"turn": 2}}))]).unwrap();
    rt.block_on(async {
        let opening = labeled(&mut side_follow, "side opening").await;
        assert_eq!(opening["type"], "snapshot");
        assert_eq!(opening["header"]["origin"], "side");
        assert_eq!(
            opening["assistantStream"],
            json!({"revision": 1, "activeAttempt": {"attemptId": "side-a", "startedAfterSeq": -1, "turn": 1, "step": 1, "nextIndex": 0, "stream": []}})
        );
        let event = labeled(&mut side_follow, "side event").await;
        assert_eq!((event["type"].clone(), event["event"]["seq"].clone()), (json!("event"), json!(0)));
        assert_eq!(
            labeled(&mut side_follow, "side chunk").await,
            json!({"type": "assistant-stream", "frame": {"type": "chunk", "attemptId": "side-a", "revision": 2, "index": 0, "time": 5, "chunk": {"type": "text-delta", "index": 0, "text": "hi"}}})
        );
        let later = labeled(&mut side_follow, "side later event").await;
        assert_eq!((later["type"].clone(), later["event"]["seq"].clone()), (json!("event"), json!(1)));

        let opening = labeled(&mut plain, "plain opening").await;
        assert!(opening.get("assistantStream").is_none());
        assert_eq!(labeled(&mut plain, "plain event").await["type"], "event");
        assert_eq!(labeled(&mut plain, "plain later event").await["event"]["seq"], 1);
        assert!(tokio::time::timeout(Duration::from_millis(50), crate::host_stream::FrameSource::next(&mut plain)).await.is_err());

        let opening = labeled(&mut child_follow, "child opening").await;
        assert_eq!((opening["header"]["origin"].clone(), opening["cursor"].clone()), (json!("subagent"), json!(0)));
        assert_eq!(opening["assistantStream"], json!({"revision": 0}));
        assert_eq!(
            labeled(&mut child_follow, "child start").await,
            json!({"type": "assistant-stream", "frame": {"type": "start", "attemptId": "child-a", "revision": 1, "startedAfterSeq": 0, "turn": 1, "step": 1}})
        );
    });
}

/// The desktop wire: `host_stream_open("session/follow", payload)` with the
/// payload the patched `host-stream-iterator.js` encodes
/// (`{"args":{"request":{...}}}`), then `host_stream_next` frames. Ordinary
/// Session, `assistantStream: true`.
#[test]
fn session_follow_serves_ordinary_sessions_over_the_host_stream_dispatcher() {
    use crate::assistant_attempt::AssistantFrame;
    use crate::deepseek_messages::StreamChunk;
    use crate::host_stream::HostStreams;
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let session = f.live.create(&header(&f, "plain", None), None).unwrap().unwrap();
    let streams = HostStreams::new(WireText::from("/home"), true, true)
        .with_route(super::routes::FOLLOW, super::routes::follow_route(f.host.clone()));
    let generation = streams.generation();
    let payload = r#"{"args":{"request":{"address":{"kind":"session","sessionId":"plain"},"maxMessages":20,"assistantStream":true}}}"#;
    let id = streams.open(generation, "session/follow", payload, None).unwrap();
    // An unexpected argument and a null request (the unpatched encoding) are refused.
    let refused = streams.open(generation, "session/follow", r#"{"args":{"request":null}}"#, None).unwrap_err();
    assert_eq!(serde_json::from_str::<Value>(&refused).unwrap()["code"], "gateway/arguments-invalid");
    session.append(vec![input(&json!({"type": "turn/start", "data": {"turn": 1}}))]).unwrap();
    f.signals.publish_assistant(
        &WireText::from("plain"),
        &AssistantFrame::Start { attempt_id: WireText::from("a"), revision: 1, turn: 1, step: 1 },
        0,
    );
    f.signals.publish_assistant(
        &WireText::from("plain"),
        &AssistantFrame::Chunk {
            attempt_id: WireText::from("a"),
            revision: 2,
            index: 0,
            time: 9,
            chunk: StreamChunk::TextDelta { index: 0, text: WireText::from("de") },
        },
        0,
    );
    rt.block_on(async {
        let next = || async {
            let frame = tokio::time::timeout(Duration::from_secs(5), streams.next(id)).await.unwrap().unwrap().unwrap();
            serde_json::from_str::<Value>(&frame).unwrap()
        };
        let opening = next().await;
        assert_eq!((opening["type"].clone(), opening["cursor"].clone()), (json!("snapshot"), json!(-1)));
        assert_eq!(opening["assistantStream"], json!({"revision": 0}));
        assert!(opening["projections"]["values"].is_object());
        let event = next().await;
        assert_eq!((event["type"].clone(), event["event"]["type"].clone(), event["event"]["seq"].clone()), (json!("event"), json!("turn/start"), json!(0)));
        assert_eq!(
            next().await,
            json!({"type": "assistant-stream", "frame": {"type": "start", "attemptId": "a", "revision": 1, "startedAfterSeq": 0, "turn": 1, "step": 1}})
        );
        assert_eq!(
            next().await,
            json!({"type": "assistant-stream", "frame": {"type": "chunk", "attemptId": "a", "revision": 2, "index": 0, "time": 9, "chunk": {"type": "text-delta", "index": 0, "text": "de"}}})
        );
    });
    streams.close(id).unwrap();
}

struct Scripted(Vec<Value>);
impl crate::plugin_host::registries::llm::Adapter for Scripted {
    fn model_info(&self, _: &str, _: &str) -> Result<crate::plugin_host::registries::llm::ModelInfo, String> {
        Ok(Default::default())
    }
    fn stream(&self, _: crate::plugin_host::registries::llm::GenerateOptions) -> crate::plugin_host::registries::llm::BoxStream {
        Box::new(crate::plugin_host::registries::llm::Chunks(self.0.clone().into()))
    }
}

/// Integrator ask 26: a spine Agent's Session is bound in the one
/// `SessionPersistence.live` store and its turn reports through
/// `agent/assistant-stream`. With the hub set on that shared store and the
/// host's listeners registered, `session/follow` serves the turn live: gap-free
/// durable events and the assistant frames, the start frame carrying the
/// durable cursor and the end frame following the committed
/// `assistant/message`. `agent/disposed` drops the accumulator.
#[tokio::test]
async fn spine_agent_turns_follow_live_through_the_host() {
    use crate::plugin_host::{
        context::Scope,
        registries::llm::Llm,
        FiberState, Root, RootFacts,
    };
    use crate::host_stream::FrameSource;
    use crate::plugins::agent_loop::Agents;
    use crate::plugins::session_persistence_jsonl::SessionPersistence;
    let work = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../work");
    std::fs::create_dir_all(&work).unwrap();
    let dir = tempfile::Builder::new().prefix("spine-").tempdir_in(&work).unwrap();
    let cwd = dunce::canonicalize(dir.path()).unwrap().to_string_lossy().into_owned();
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: cwd.clone(),
        env: Default::default(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let root = dir.path().join("sessions").to_string_lossy().into_owned();
    for (name, config) in [
        ("@deepseek-ai/dsh-session-persistence-jsonl", json!({"root": root, "compression": "none"})),
        ("@deepseek-ai/dsh-llm", json!({})),
        ("@deepseek-ai/dsh-agent", json!({})),
        ("@deepseek-ai/dsh-agent-loop", json!({})),
    ] {
        let package = crate::plugins::core::plugin(name)
            .or_else(|| crate::plugins::agent_loop::plugin(name))
            .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
            .unwrap();
        let fiber = ctx.plugin(package, config, Scope::default()).unwrap();
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    }
    let persistence = ctx.get::<SessionPersistence>("sessionPersistence").unwrap();
    let signals = Arc::new(SessionSignals::default());
    // The host composes with the root (Grok sesshost2 blocker 2): it adopts
    // `sessionPersistence`'s store and live writers and listens to the Agents.
    let mut host = SessionHost::new(Arc::new(SessionStore { root: dir.path().join("elsewhere"), encoding: Encoding::Plain, cache: None }));
    host.signals = Some(signals.clone());
    host.projections = Some(ProjectionRegistry::configured(|_| true));
    let _listeners = host.attach_spine(&ctx).unwrap();
    assert!(Arc::ptr_eq(host.live.as_ref().unwrap(), &persistence.live));
    assert!(Arc::ptr_eq(persistence.live.signals().expect("the hub is set on the shared store"), &signals));
    assert!(persistence.live.set_signals(signals.clone()).is_ok(), "the same hub again is a no-op");
    assert!(persistence.live.set_signals(Arc::new(SessionSignals::default())).is_err());
    let availability = signals.subscribe();
    let chunks = vec![
        json!({"type": "block-start", "index": 0, "blockType": "text"}),
        json!({"type": "text-delta", "index": 0, "text": "hi"}),
        json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": "hi"}}),
        json!({"type": "finish", "reason": {"kind": "stop"}}),
    ];
    let llm = ctx.get::<Llm>("llm").unwrap();
    let _adapter = llm.register_adapter(&ctx, vec!["scripted".into()], Arc::new(Scripted(chunks))).unwrap();
    let agents = ctx.get::<Agents>("agents").unwrap();
    let agent = agents.create("s1", &cwd, "scripted", "m").await.unwrap();
    // Grok sesshost2 blocker 3: `api-session/added` for `agent/created` is the
    // summary as of the event, not of whatever the Session holds when the
    // forwarder gets to it.
    persistence.live.bound(&WireText::from("s1")).unwrap().append(vec![title("later")]).unwrap();
    let added = std::iter::from_fn(|| availability.try_next())
        .find(|signal| matches!(signal, SessionSignal::AgentCreated { .. }))
        .map(|signal| host.remote_events(&signal))
        .expect("agent/created signal");
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].0, "api-session/added");
    let summary: Value = serde_json::from_str(&serde_json::to_string(&added[0].1[0]).unwrap()).unwrap();
    assert_eq!((summary["sessionId"].clone(), summary["agentAvailable"].clone()), (json!("s1"), json!(true)));
    assert!(!summary.to_string().contains("later"), "{summary}");
    let mut follower = host
        .follow(&serde_json::from_value(json!({"address": {"kind": "session", "sessionId": "s1"}, "assistantStream": true})).unwrap())
        .unwrap();
    let opening = labeled(&mut follower, "spine opening").await;
    assert_eq!(opening["type"], "snapshot");
    assert_eq!(opening["assistantStream"], json!({"revision": 0}));
    let mut cursor = opening["cursor"].as_i64().unwrap();
    let message = crate::session_inbox::InboxMessage::schedule_reminder(&WireText::from("go")).unwrap();
    agent.followup(serde_json::from_str(message.json().get()).unwrap()).unwrap();
    agent.when_idle().await;
    let mut frames = Vec::new();
    let mut message_seq = None;
    while let Ok(Some(frame)) = tokio::time::timeout(Duration::from_millis(200), follower.next()).await {
        let frame: Value = serde_json::from_str(&frame.unwrap()).unwrap();
        if frame["type"] == "event" {
            let seq = frame["event"]["seq"].as_i64().unwrap();
            assert_eq!(seq, cursor + 1, "gap-free durable events");
            cursor = seq;
            if frame["event"]["type"] == "assistant/message" {
                message_seq = Some(seq);
            }
            continue;
        }
        assert_eq!(frame["type"], "assistant-stream", "{frame}");
        let frame = frame["frame"].clone();
        if frame["type"] == "start" {
            assert_eq!(frame["startedAfterSeq"], cursor, "the start frame carries the durable cursor");
        }
        if frame["type"] == "end" {
            assert_eq!(frame["outcome"]["seq"], json!(message_seq.expect("end follows the committed message")));
        }
        frames.push(frame);
    }
    let kinds: Vec<&str> = frames.iter().map(|frame| frame["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["start", "chunk", "chunk", "chunk", "chunk", "end"], "{frames:?}");
    for (n, frame) in frames.iter().enumerate() {
        assert_eq!(frame["revision"], json!(n + 1));
    }
    assert_eq!(signals.assistant_baseline(&WireText::from("s1")).0, r#"{"revision":6}"#);
    // Spine teardown order (Grok sesshost4 blocker, spine `run_teardown`):
    // close the writer, detach the Agent (`agent/disposed` still sees the
    // bound Session), then release it (`session/disposed`). The Remote events
    // follow: `api-session/added` with `agentAvailable: false`, then
    // `api-session/removed`.
    while availability.try_next().is_some() {}
    agents.dispose("s1").await.unwrap();
    let teardown: Vec<(&str, Value)> = std::iter::from_fn(|| availability.try_next())
        .flat_map(|signal| host.remote_events(&signal))
        .filter(|(name, _)| matches!(*name, "api-session/added" | "api-session/removed"))
        .map(|(name, args)| (name, serde_json::from_str(&serde_json::to_string(&args).unwrap()).unwrap()))
        .collect();
    let names: Vec<&str> = teardown.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["api-session/added", "api-session/removed"], "{teardown:?}");
    assert_eq!(teardown[0].1[0]["agentAvailable"], json!(false), "{teardown:?}");
    assert_eq!(signals.assistant_baseline(&WireText::from("s1")).0, r#"{"revision":0}"#);
}

fn title(text: &str) -> SessionEventInput {
    input(&json!({"type": "session/title", "data": {"title": text, "messageSeqs": [], "source": {"kind": "user"}}}))
}

fn chunk_frame(attempt: &str, revision: u64, index: usize) -> crate::assistant_attempt::AssistantFrame {
    crate::assistant_attempt::AssistantFrame::Chunk {
        attempt_id: WireText::from(attempt),
        revision,
        index,
        time: 3,
        chunk: crate::deepseek_messages::StreamChunk::TextDelta { index: 0, text: WireText::from("c") },
    }
}

fn start_frame(attempt: &str) -> crate::assistant_attempt::AssistantFrame {
    crate::assistant_attempt::AssistantFrame::Start { attempt_id: WireText::from(attempt), revision: 1, turn: 1, step: 1 }
}

async fn quiet(source: &mut (impl crate::host_stream::FrameSource + ?Sized)) {
    assert!(
        tokio::time::timeout(Duration::from_millis(50), source.next()).await.is_err(),
        "no further frame"
    );
}

/// Codex sesshost1 blocker 2: open a cold follower, bind its writer, publish a
/// chunk, append an event, then poll. `session/created` covers the log as it
/// was at creation; the later event follows the chunk.
#[test]
fn follow_created_covers_the_log_at_creation_not_the_writer_end_at_poll() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let h = header(&f, "cold", None);
    let first = f.live.create(&h, None).unwrap().unwrap();
    first.append(vec![title("one")]).unwrap();
    rt.block_on(f.live.dispose(&first)).unwrap();
    let mut follower = f
        .host
        .follow(&serde_json::from_value(json!({"address": {"kind": "session", "sessionId": "cold"}, "assistantStream": true})).unwrap())
        .unwrap();
    let writer = f.live.open(&h).unwrap().unwrap();
    f.signals.publish_assistant(&WireText::from("cold"), &start_frame("a"), 0);
    writer.append(vec![title("two")]).unwrap();
    rt.block_on(async {
        let opening = next(&mut follower).await;
        assert_eq!(opening["cursor"], 0);
        assert_eq!(next(&mut follower).await["frame"]["type"], "start");
        let event = next(&mut follower).await;
        assert_eq!((event["type"].clone(), event["event"]["seq"].clone()), (json!("event"), json!(1)));
        quiet(&mut follower).await;
    });
}

/// Codex sesshost1 blocker 3: another thread obtains the writer as soon as
/// it is bound and appends. `session/created` must precede that append's
/// `session/event`, and control must report the change.
#[test]
fn bind_publishes_creation_before_any_other_thread_can_append() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let mut control = f.host.control().unwrap();
    let observed = f.signals.subscribe();
    let live = f.live.clone();
    let racer: Arc<Mutex<Option<std::thread::JoinHandle<()>>>> = Arc::default();
    let slot = racer.clone();
    *f.live.after_insert.lock().unwrap() = Some(Box::new(move || {
        let handle = std::thread::Builder::new().name("concurrent-writer".into()).spawn(move || {
            let writer = loop {
                if let Some(writer) = live.bound(&WireText::from("raced")) {
                    break writer;
                }
                std::thread::yield_now();
            };
            writer.append(vec![title("raced")]).unwrap();
        }).unwrap();
        // Give the other thread every chance to append before `bind` returns.
        std::thread::sleep(Duration::from_millis(100));
        *slot.lock().unwrap() = Some(handle);
    }));
    let _writer = f.live.create(&header(&f, "raced", None), None).unwrap().unwrap();
    racer.lock().unwrap().take().unwrap().join().unwrap();
    let kinds: Vec<&str> = std::iter::from_fn(|| observed.try_next())
        .map(|signal| match signal {
            crate::session_events::SessionSignal::Created { .. } => "created",
            crate::session_events::SessionSignal::Published { .. } => "event",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds, ["created", "event"]);
    rt.block_on(async {
        assert_eq!(next(&mut control).await["type"], "baseline");
        let frame = next(&mut control).await;
        assert_eq!((frame["type"].clone(), frame["sessionId"].clone(), frame["seq"].clone()), (json!("projection"), json!("raced"), json!(0)));
        assert!(frame["changes"].as_array().unwrap().iter().any(|change| change["key"] == "title" && change["val"] == "raced"));
    });
}

/// Codex sesshost1 blocker 4: queued notifications keep their publication-time
/// payload. Append then dispose before polling, and a rebind of the same id:
/// follow and control still deliver the committed work, and
/// `api-session/added` is still emitted for the short-lived Session.
#[test]
fn queued_notifications_survive_dispose_and_rebind_before_the_poll() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let mut control = f.host.control().unwrap();
    let remote = f.signals.subscribe();
    let h = header(&f, "brief", None);
    let writer = f.live.create(&h, None).unwrap().unwrap();
    let mut follower = f
        .host
        .follow(&serde_json::from_value(json!({"address": {"kind": "session", "sessionId": "brief"}})).unwrap())
        .unwrap();
    writer.append(vec![title("kept")]).unwrap();
    rt.block_on(f.live.dispose(&writer)).unwrap();
    // Rebind and append to the replacement before anything is polled.
    let replacement = f.live.open(&h).unwrap().unwrap();
    replacement.append(vec![title("after")]).unwrap();
    rt.block_on(async {
        assert_eq!(next(&mut follower).await["cursor"], -1);
        let kept = next(&mut follower).await;
        assert_eq!((kept["event"]["seq"].clone(), kept["event"]["data"]["title"].clone()), (json!(0), json!("kept")));
        let after = next(&mut follower).await;
        assert_eq!((after["event"]["seq"].clone(), after["event"]["data"]["title"].clone()), (json!(1), json!("after")));
        quiet(&mut follower).await;

        assert_eq!(next(&mut control).await["type"], "baseline");
        let title_of = |frame: &Value| {
            frame["changes"].as_array().unwrap().iter().find(|change| change["key"] == "title").map(|change| change["val"].clone())
        };
        let kept = next(&mut control).await;
        assert_eq!((kept["seq"].clone(), title_of(&kept)), (json!(0), Some(json!("kept"))));
        let after = next(&mut control).await;
        assert_eq!((after["seq"].clone(), title_of(&after)), (json!(1), Some(json!("after"))));
        quiet(&mut control).await;
    });
    // Remote events: the first creation still yields its summary after the dispose.
    let first = remote.try_next().unwrap();
    assert!(matches!(first, crate::session_events::SessionSignal::Created { .. }));
    let events = f.host.remote_events(&first);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, "api-session/added");
    let summary: Value = serde_json::from_str(&serde_json::to_string(&events[0].1[0]).unwrap()).unwrap();
    assert_eq!(summary["sessionId"], "brief");
}

/// Codex sesshost1 blocker 8: a chunk and a later durable event both arrive
/// after the follower subscribed and before it observed history. The event
/// is in the opening, so the chunk must be in the opening's assistant
/// baseline and not delivered again after it.
#[test]
fn assistant_follow_snapshots_the_accumulator_after_the_history_opening() {
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let writer = f.live.create(&header(&f, "open", None), None).unwrap().unwrap();
    f.signals.publish_assistant(&WireText::from("open"), &start_frame("a"), -1);
    let signals = f.signals.clone();
    let appender = writer.clone();
    f.host.before_observe = Some(Arc::new(move || {
        signals.publish_assistant(&WireText::from("open"), &chunk_frame("a", 2, 0), -1);
        appender.append(vec![title("during")]).unwrap();
    }));
    let mut follower = f
        .host
        .follow(&serde_json::from_value(json!({"address": {"kind": "session", "sessionId": "open"}, "assistantStream": true})).unwrap())
        .unwrap();
    f.host.before_observe = None;
    rt.block_on(async {
        let opening = next(&mut follower).await;
        assert_eq!(opening["cursor"], 0);
        assert_eq!(opening["assistantStream"]["revision"], 2);
        assert_eq!(opening["assistantStream"]["activeAttempt"]["nextIndex"], 1);
        quiet(&mut follower).await;
    });
}

/// A store that runs one hook inside its next history read, and can fail reads.
struct Hooked {
    inner: Arc<SessionStore>,
    during_read: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    fail_read: Option<String>,
}

impl crate::session_files::SessionReader for Hooked {
    fn workspace_file_session(&self, id: &WireText, directory: bool) -> Result<Option<(Header, Option<WireText>)>, String> {
        self.inner.workspace_file_session(id, directory)
    }
    fn headers(&self) -> Result<Vec<Header>, String> {
        crate::session_files::SessionReader::headers(self.inner.as_ref())
    }
    fn read_history(&self, header: &Header) -> Result<crate::session_history::Snapshot, String> {
        if let Some(error) = &self.fail_read {
            return Err(error.clone());
        }
        let snapshot = crate::session_files::SessionReader::read_history(self.inner.as_ref(), header);
        if let Some(hook) = self.during_read.lock().unwrap().take() {
            hook();
        }
        snapshot
    }
    fn summarize(&self, headers: Vec<Header>) -> Vec<crate::session_files::Summary> {
        self.inner.summarize(headers)
    }
}

fn hooked(f: &Fixture, fail_read: Option<&str>) -> Arc<Hooked> {
    Arc::new(Hooked {
        inner: Arc::new(SessionStore { root: f._root.path().join("sessions"), encoding: Encoding::Plain, cache: None }),
        during_read: Mutex::new(None),
        fail_read: fail_read.map(str::to_owned),
    })
}

/// Codex sesshost1 blocker 6 (closers): a stored log that ends mid-turn is
/// observed balanced, with the deterministic interrupted-turn closers in the
/// events, the cursor, the page and the follow opening.
#[test]
fn cold_observations_balance_a_log_that_ends_mid_turn() {
    use super::session_query::observe::SessionObserver;
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let writer = f.live.create(&header(&f, "crashed", None), None).unwrap().unwrap();
    writer.append(vec![input(&json!({"type": "turn/start", "data": {"turn": 1}}))]).unwrap();
    let stored: Vec<String> = writer.observe(|snapshot| snapshot.stored_range(0, snapshot.event_count()).unwrap()).unwrap();
    rt.block_on(f.live.dispose(&writer)).unwrap();
    let closers = crate::session_fork::interrupted_turn_closers(&stored).unwrap();
    assert!(!closers.is_empty(), "the stored turn is open");
    let (_abort, signal) = tokio::sync::watch::channel(false);
    let observed = rt.block_on(f.host.observe_session("crashed", signal)).unwrap();
    let expected: Vec<Value> = stored.iter().chain(&closers).map(|text| serde_json::from_str(text).unwrap()).collect();
    assert_eq!(observed.events.iter().map(|event| (**event).clone()).collect::<Vec<_>>(), expected);
    let last = expected.len() as i64 - 1;
    let page: Value = serde_json::from_str(
        &f.host.page(&serde_json::from_value(json!({"address": {"kind": "session", "sessionId": "crashed"}})).unwrap()).unwrap(),
    )
    .unwrap();
    assert_eq!(page["cursor"], last);
    let mut follower = f
        .host
        .follow(&serde_json::from_value(json!({"address": {"kind": "session", "sessionId": "crashed"}})).unwrap())
        .unwrap();
    rt.block_on(async { assert_eq!(next(&mut follower).await["cursor"], last) });
}

/// Codex sesshost1 blocker 6 (owner recheck): a writer that attaches while
/// the cold log is read is the fresher source; the observation is live.
#[test]
fn a_writer_attaching_during_the_cold_read_wins_the_observation() {
    use super::session_query::observe::SessionObserver;
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let h = header(&f, "late", None);
    let writer = f.live.create(&h, None).unwrap().unwrap();
    writer.append(vec![title("stored")]).unwrap();
    rt.block_on(f.live.dispose(&writer)).unwrap();
    let store = hooked(&f, None);
    let live = f.live.clone();
    // The cold read runs on an offthread job; the attaching owner is
    // another thread (named, as the test build's host-thread rule allows),
    // finished before the read goes on.
    let handle = rt.handle().clone();
    *store.during_read.lock().unwrap() = Some(Box::new(move || {
        let (live, h) = (live.clone(), h.clone());
        std::thread::Builder::new()
            .name("attaching-owner".into())
            .spawn(move || {
                let _runtime = handle.enter();
                let writer = live.open(&h).unwrap().unwrap();
                writer.append(vec![title("attached")]).unwrap();
            })
            .unwrap()
            .join()
            .unwrap();
    }));
    f.host.store = store as Arc<dyn crate::session_files::SessionReader>;
    let (_abort, signal) = tokio::sync::watch::channel(false);
    let observed = rt.block_on(f.host.observe_session("late", signal)).unwrap();
    assert_eq!(observed.events.len(), 2);
    assert_eq!(observed.projections.unwrap()["title"], "attached");
}

/// GPT desktop-spine2 B1 (thread policy layer A): the unary routes, the
/// Remote event forwarder and `sessionQuery.observeSession` read the live
/// registry, the live logs and the Agent roster on the calling (host) task;
/// only cold store and engine I/O runs in `offthread::blocking` jobs. The
/// host's live readers assert the host thread, so any of them reached from
/// a blocking job panics here (debug build).
#[test]
fn session_routes_read_live_state_on_the_calling_thread() {
    use super::session_query::observe::SessionObserver;
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let stored = f.live.create(&header(&f, "stored", None), None).unwrap().unwrap();
    stored.append(vec![message("m1", "cold shared")]).unwrap();
    rt.block_on(f.live.dispose(&stored)).unwrap();
    let writer = f.live.create(&header(&f, "bound", None), None).unwrap().unwrap();
    writer.append(vec![message("m2", "live shared")]).unwrap();
    let mut config = serde_json::Map::new();
    config.insert("path".into(), json!(":memory:"));
    let engine = super::session_query::SqliteSearch::new(
        super::session_query::Config::resolve(&config).unwrap(),
        f.host.store.clone(),
        Some(f.live.clone()),
    )
    .unwrap();
    f.host.search = Some(Arc::new(engine));
    let host = f.host.clone();
    rt.block_on(async {
        let call = |endpoint: &'static str, request: String| {
            let host = host.clone();
            async move {
                let packet = host.call(endpoint, &request).await.unwrap_or_else(|e| panic!("{endpoint}: {e}"));
                serde_json::from_str::<Value>(&packet).unwrap()["value"].clone()
            }
        };
        let list = call("session/list", "{}".into()).await;
        let ids: Vec<&str> = list["items"].as_array().unwrap().iter().map(|row| row["sessionId"].as_str().unwrap()).collect();
        assert!(ids.contains(&"bound") && ids.contains(&"stored"), "{list}");
        for id in ["bound", "stored"] {
            let address = json!({"address": {"kind": "session", "sessionId": id}}).to_string();
            assert!(call("session/page", address.clone()).await["records"].is_array());
            assert!(call("session/events", address).await["records"].is_array());
            let projections = call("session/projections", json!({"sessionId": id}).to_string()).await;
            assert_eq!(projections["kind"], "sequenced", "{id}: {projections}");
        }
        let found = call("session/search", json!({"query": "shared"}).to_string()).await;
        let hits: Vec<&str> = found["items"].as_array().unwrap().iter().map(|hit| hit["sessionId"].as_str().unwrap()).collect();
        assert!(hits.contains(&"bound") && hits.contains(&"stored"), "{found}");
        let (_abort, signal) = tokio::sync::watch::channel(false);
        assert_eq!(host.observe_session("bound", signal.clone()).await.unwrap().events.len(), 1);
        assert_eq!(host.observe_session("stored", signal).await.unwrap().events.len(), 1);
        // The forwarder summarizes `session/created` on this task.
        let emitted = Arc::new(Mutex::new(Vec::new()));
        let emit: super::events::Emit = Arc::new({
            let emitted = emitted.clone();
            move |event: &str, _: &[crate::wire_json::WireJson]| {
                emitted.lock().unwrap().push(event.to_owned());
                Ok(())
            }
        });
        let forwarder = tokio::spawn(host.remote_event_task(emit).unwrap());
        let late = f.live.create(&header(&f, "late", None), None).unwrap().unwrap();
        late.append(vec![title("late")]).unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(emitted.lock().unwrap().iter().any(|event| event == "api-session/added"), "{:?}", emitted.lock().unwrap());
        forwarder.abort();
    });
}

/// The search engine of a host whose store runs `during` (once) inside the
/// engine's first cold read, on the blocking job's thread.
fn hooked_search(f: &mut Fixture, during: Box<dyn FnOnce() + Send>) {
    let store = hooked(f, None);
    *store.during_read.lock().unwrap() = Some(during);
    let mut config = serde_json::Map::new();
    config.insert("path".into(), json!(":memory:"));
    let engine = super::session_query::SqliteSearch::new(
        super::session_query::Config::resolve(&config).unwrap(),
        store.clone(),
        Some(f.live.clone()),
    )
    .unwrap();
    f.host.store = store as Arc<dyn crate::session_files::SessionReader>;
    f.host.search = Some(Arc::new(engine));
}

/// Runs `change` on the host task while the engine's cold read waits for it:
/// the hook only signals and waits, so no host state leaves the host thread.
fn during_cold_read(
    rt: &tokio::runtime::Runtime,
    change: impl FnOnce() + Send + 'static,
) -> Box<dyn FnOnce() + Send> {
    let (start, started) = tokio::sync::oneshot::channel::<()>();
    let (done, finished) = std::sync::mpsc::channel::<()>();
    rt.spawn(async move {
        if started.await.is_ok() {
            change();
            let _ = done.send(());
        }
    });
    Box::new(move || {
        let _ = start.send(());
        finished.recv_timeout(Duration::from_secs(5)).expect("the host task made its change");
    })
}

fn search_hits(f: &Fixture, rt: &tokio::runtime::Runtime) -> (Value, Vec<String>) {
    let packet = rt.block_on(f.host.call("session/search", &json!({"query": "shared"}).to_string())).unwrap();
    let found: Value = serde_json::from_str::<Value>(&packet).unwrap()["value"].clone();
    let hits = found["items"].as_array().unwrap().iter().map(|hit| hit["sessionId"].as_str().unwrap().to_owned()).collect();
    (found, hits)
}

/// GPT sh-b1 should-fix: a Session that becomes live while the engine reads
/// the store off the host thread makes the search retry once with a fresh
/// live view (the original's `_observeStable` live-membership check), so the
/// new live owner is searched.
#[test]
fn a_search_retries_when_a_writer_binds_during_the_cold_reads() {
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let stored = f.live.create(&header(&f, "stored", None), None).unwrap().unwrap();
    stored.append(vec![message("m1", "cold shared")]).unwrap();
    rt.block_on(f.live.dispose(&stored)).unwrap();
    let (live, h) = (f.live.clone(), header(&f, "late", None));
    let during = during_cold_read(&rt, move || {
        let writer = live.create(&h, None).unwrap().unwrap();
        writer.append(vec![message("m2", "late shared")]).unwrap();
    });
    hooked_search(&mut f, during);
    let (found, hits) = search_hits(&f, &rt);
    assert!(hits.iter().any(|id| id == "stored") && hits.iter().any(|id| id == "late"), "{found}");
}

/// GPT sh-b1 round 2 blocker: a live Session that appends while the engine
/// reads the store is searched again at its new cut (the original reads live
/// documents after its cold reads).
#[test]
fn a_search_sees_an_append_made_during_the_cold_reads() {
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let stored = f.live.create(&header(&f, "stored", None), None).unwrap().unwrap();
    stored.append(vec![message("m1", "cold shared")]).unwrap();
    rt.block_on(f.live.dispose(&stored)).unwrap();
    let writer = f.live.create(&header(&f, "bound", None), None).unwrap().unwrap();
    writer.append(vec![message("m2", "nothing yet")]).unwrap();
    let during = during_cold_read(&rt, move || {
        writer.append(vec![message("m3", "appended shared")]).unwrap();
    });
    hooked_search(&mut f, during);
    let (found, hits) = search_hits(&f, &rt);
    assert!(hits.iter().any(|id| id == "stored") && hits.iter().any(|id| id == "bound"), "{found}");
}

/// A detached engine handle holds no live writer registry: without a live
/// view it searches the store alone.
#[test]
fn a_detached_search_engine_reads_no_live_writer() {
    use super::search::{SearchRequest, SessionSearchProvider};
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let writer = f.live.create(&header(&f, "bound", None), None).unwrap().unwrap();
    writer.append(vec![message("m1", "live shared")]).unwrap();
    let mut config = serde_json::Map::new();
    config.insert("path".into(), json!(":memory:"));
    let engine = super::session_query::SqliteSearch::new(
        super::session_query::Config::resolve(&config).unwrap(),
        f.host.store.clone(),
        Some(f.live.clone()),
    )
    .unwrap();
    let ask = || SearchRequest { query: "shared".into(), ..Default::default() };
    assert_eq!(engine.search_sessions(&ask()).unwrap().items.len(), 1, "the engine reads its live writer");
    let detached = engine.detached().expect("a detached handle");
    assert!(detached.search_sessions(&ask()).unwrap().items.is_empty(), "the detached handle has none");
}

fn message(id: &str, text: &str) -> SessionEventInput {
    input(&json!({
        "type": "user/message",
        "data": {"content": [{"type": "text", "text": text}], "source": {"kind": "user"}, "role": "user", "id": id},
        "options": {"surfaceOp": "append"},
    }))
}

/// GPT sh-landing should-fix: an abort ends an observation whose cold read
/// is stalled, as the original's signal does inside the persistence load.
#[test]
fn an_abort_ends_a_stalled_cold_observation() {
    use super::session_query::observe::{SessionObserver, ABORTED};
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let writer = f.live.create(&header(&f, "stalled", None), None).unwrap().unwrap();
    writer.append(vec![title("stored")]).unwrap();
    rt.block_on(f.live.dispose(&writer)).unwrap();
    let store = hooked(&f, None);
    let (release, stalled) = std::sync::mpsc::channel::<()>();
    *store.during_read.lock().unwrap() = Some(Box::new(move || {
        let _ = stalled.recv_timeout(Duration::from_secs(10));
    }));
    f.host.store = store as Arc<dyn crate::session_files::SessionReader>;
    let (abort, signal) = tokio::sync::watch::channel(false);
    let failure = rt.block_on(async {
        let observation = f.host.observe_session("stalled", signal);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            abort.send(true).unwrap();
        });
        tokio::time::timeout(Duration::from_secs(5), observation).await.expect("ends on abort")
    });
    release.send(()).ok();
    assert_eq!(failure.unwrap_err().code, ABORTED);
}

/// Codex sesshost1 blocker 12: observe failures carry the `sessionQuery`
/// codes the subagent catalog branches on.
#[test]
fn observe_failures_carry_session_query_codes() {
    use super::session_query::observe::{SessionObserver, CORRUPT_SESSION, PERSISTENCE_FAILED, SOURCE_CONFLICT};
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let writer = f.live.create(&header(&f, "broken", None), None).unwrap().unwrap();
    writer.append(vec![title("x")]).unwrap();
    rt.block_on(f.live.dispose(&writer)).unwrap();
    for (failure, code) in [
        ("invalid SQLite source sequence", CORRUPT_SESSION),
        ("Session header identity mismatch", SOURCE_CONFLICT),
        ("No such file or directory (os error 2)", PERSISTENCE_FAILED),
    ] {
        f.host.store = hooked(&f, Some(failure)) as Arc<dyn crate::session_files::SessionReader>;
        let (_abort, signal) = tokio::sync::watch::channel(false);
        let error = rt.block_on(f.host.observe_session("broken", signal)).unwrap_err();
        assert_eq!(error.code, code, "{failure}");
        assert!(error.message.contains(failure), "{}", error.message);
    }
}

/// Codex sesshost1 blocker 11: `session/observeProjections` over the Host
/// stream: `ready` without a baseline, then one change frame per committed
/// event of that Session only (`HistoryController.observeProjections`).
#[test]
fn observe_projections_streams_ready_then_changes_for_one_session() {
    use crate::host_stream::HostStreams;
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let watched = f.live.create(&header(&f, "watched", None), None).unwrap().unwrap();
    watched.append(vec![title("before")]).unwrap();
    let other = f.live.create(&header(&f, "other", None), None).unwrap().unwrap();
    let streams = HostStreams::new(WireText::from("/home"), true, true).with_route(
        super::routes::OBSERVE_PROJECTIONS,
        super::routes::observe_projections_route(f.host.clone()),
    );
    let generation = streams.generation();
    let id = streams
        .open(generation, "session/observeProjections", r#"{"args":{"request":{"sessionId":"watched"}}}"#, None)
        .unwrap();
    let refused = streams
        .open(generation, "session/observeProjections", r#"{"args":{"request":{"sessionId":"watched","extra":1}}}"#, None)
        .unwrap_err();
    assert_eq!(serde_json::from_str::<Value>(&refused).unwrap()["code"], "gateway/arguments-invalid");
    other.append(vec![title("elsewhere")]).unwrap();
    // A Session created after the stream opened is not observed either.
    let late = f.live.create(&header(&f, "late", None), None).unwrap().unwrap();
    late.append(vec![title("late")]).unwrap();
    watched.append(vec![title("after")]).unwrap();
    watched.append(vec![input(&json!({"type": "turn/start", "data": {"turn": 1}}))]).unwrap();
    rt.block_on(async {
        let next = || async {
            let frame = tokio::time::timeout(Duration::from_secs(5), streams.next(id)).await.unwrap().unwrap().unwrap();
            serde_json::from_str::<Value>(&frame).unwrap()
        };
        assert_eq!(next().await, json!({"type": "ready"}));
        let change = next().await;
        assert_eq!((change["type"].clone(), change["seq"].clone(), change.get("sessionId").is_none()), (json!("projection"), json!(1), true));
        assert!(change["changes"].as_array().unwrap().iter().any(|c| c["key"] == "title" && c["val"] == "after"));
    });
    streams.close(id).unwrap();
}

/// Grok sesshost3 should-fix: a Session bound and appended to after the
/// subscription but before the stream reads the binding is seeded by its
/// queued creation, so its first change is still reported.
#[test]
fn observe_projections_reports_a_session_bound_between_subscribe_and_fold() {
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let late = header(&f, "late", None);
    let live = f.live.clone();
    f.host.after_subscribe = Some(Arc::new(move || {
        let writer = live.create(&late, None).unwrap().unwrap();
        writer.append(vec![title("first")]).unwrap();
    }));
    let mut stream = f.host.observe_projections(&WireText::from("late")).unwrap();
    rt.block_on(async {
        assert_eq!(next(&mut stream).await, json!({"type": "ready"}));
        let change = next(&mut stream).await;
        assert_eq!((change["type"].clone(), change["seq"].clone()), (json!("projection"), json!(0)));
        assert!(change["changes"].as_array().unwrap().iter().any(|c| c["key"] == "title" && c["val"] == "first"), "{change}");
    });
}

/// Grok sesshost3 #6 / sesshost4 should-fix 3: a framing error (here a
/// sequence gap) neither fails the stream nor drops the Session: its cursor is
/// reseeded from the bound writer and one `projection` frame at the writer's
/// seq carries every value; later events drive frames as before. The
/// original's projections are one Host-wide registry, so its streams never
/// fail on one Session (`control.ts` ends only on abort).
#[test]
fn a_framing_error_resyncs_the_projection_stream() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let watched = f.live.create(&header(&f, "watched", None), None).unwrap().unwrap();
    watched.append(vec![title("before")]).unwrap();
    let mut stream = f.host.observe_projections(&WireText::from("watched")).unwrap();
    let mut control = f.host.control().unwrap();
    f.signals.publish(gap("watched"));
    rt.block_on(async {
        assert_eq!(next(&mut stream).await, json!({"type": "ready"}));
        let baseline = next(&mut control).await;
        let all = baseline["value"]["projections"]["watched"]["values"].as_object().unwrap().len();
        assert!(all > 1, "{baseline}");
        let mut sources: [(&str, &mut dyn crate::host_stream::FrameSource); 2] =
            [("observeProjections", &mut stream), ("control", &mut control)];
        for (label, source) in sources.iter_mut() {
            let resync = labeled(*source, label).await;
            assert_eq!((resync["type"].clone(), resync["seq"].clone()), (json!("projection"), json!(0)), "{label}: {resync}");
            assert_eq!(resync.get("sessionId").is_some(), *label == "control", "{label}: {resync}");
            let changes = resync["changes"].as_array().unwrap();
            assert_eq!(changes.len(), all, "{label}: every value: {resync}");
            assert!(changes.iter().any(|c| c["key"] == "title" && c["val"] == "before"), "{label}: {resync}");
        }
        // The reseeded cursor drives the next event as usual.
        watched.append(vec![title("after")]).unwrap();
        for (label, source) in sources.iter_mut() {
            let change = labeled(*source, label).await;
            assert_eq!((change["type"].clone(), change["seq"].clone()), (json!("projection"), json!(1)), "{label}: {change}");
            let changes = change["changes"].as_array().unwrap();
            assert!(changes.iter().any(|c| c["key"] == "title" && c["val"] == "after"), "{label}: {change}");
            assert!(changes.len() < all, "{label}: only the changed values: {change}");
            quiet(*source).await;
        }
    });
}

/// A `session/event` whose event skips seqs 1..5 of `id`'s log.
fn gap(id: &str) -> SessionSignal {
    let gap = serde_json::value::RawValue::from_string(
        json!({"type": "session/title", "seq": 5, "time": 1, "data": {"title": "gap", "messageSeqs": [], "source": {"kind": "user"}}}).to_string(),
    )
    .unwrap();
    SessionSignal::Published { id: WireText::from(id), count: 6, activity: Vec::new(), events: Arc::from(vec![gap]) }
}

/// Grok sesshost4 should-fix 2: the id is disposed and rebound between the
/// subscription and the fold, with an event of the old generation still
/// queued. The new writer is seeded by its queued creation, not folded up to
/// the old generation's seq, so the old event drives no frame of the new log.
#[test]
fn observe_projections_skips_the_fold_of_a_session_rebound_after_subscribing() {
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let h = header(&f, "watched", None);
    let first = f.live.create(&h, None).unwrap().unwrap();
    first.append(vec![title("one")]).unwrap();
    rt.block_on(f.live.dispose(&first)).unwrap();
    let (live, signals) = (f.live.clone(), f.signals.clone());
    f.host.after_subscribe = Some(Arc::new(move || {
        // The old generation's last event (seq 1) and its disposal, still queued.
        let old = serde_json::value::RawValue::from_string(
            json!({"type": "session/title", "seq": 1, "time": 1, "data": {"title": "old", "messageSeqs": [], "source": {"kind": "user"}}}).to_string(),
        )
        .unwrap();
        signals.publish(SessionSignal::Published { id: WireText::from("watched"), count: 2, activity: Vec::new(), events: Arc::from(vec![old]) });
        signals.publish(SessionSignal::Disposed { id: WireText::from("watched") });
        let writer = live.open(&h).unwrap().unwrap();
        writer.append(vec![title("two")]).unwrap();
    }));
    let mut stream = f.host.observe_projections(&WireText::from("watched")).unwrap();
    rt.block_on(async {
        assert_eq!(next(&mut stream).await, json!({"type": "ready"}));
        let change = next(&mut stream).await;
        assert_eq!((change["type"].clone(), change["seq"].clone()), (json!("projection"), json!(1)), "{change}");
        assert!(change["changes"].as_array().unwrap().iter().any(|c| c["key"] == "title" && c["val"] == "two"), "{change}");
        quiet(&mut stream).await;
    });
}

/// Grok sesshost4 should-fix 1: a writer closed but still bound (between
/// `close_writer` and `release`) is served as the live in-memory Session:
/// the observation is `Live` (so `follow({activate: true})` does not promote
/// it) and its final log is read as is, without the cold read's
/// interrupted-turn closers; `session/list` and `session/control` count it
/// live. Once released it reads cold.
#[test]
fn a_closed_but_bound_writer_is_served_as_the_live_log() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let id = WireText::from("closing");
    let writer = f.live.create(&header(&f, "closing", None), None).unwrap().unwrap();
    writer.append(vec![title("last")]).unwrap();
    writer.append(vec![input(&json!({"type": "turn/start", "data": {"turn": 1}}))]).unwrap();
    rt.block_on(f.live.close_writer(&writer)).unwrap();
    let observed = || f.host.observe(&id, |_, snapshot, source| Ok((source, snapshot.event_wires().count()))).unwrap();
    assert_eq!(observed(), (super::Source::Live, 2));
    assert!(f.host.summary_for(&id).is_some(), "listed live");
    let mut control = f.host.control().unwrap();
    let baseline = rt.block_on(next(&mut control));
    assert_eq!(baseline["value"]["projections"]["closing"]["values"]["title"], "last", "{baseline}");
    f.live.release(&writer);
    let (source, count) = observed();
    assert_eq!(source, super::Source::Prepared);
    assert!(count > 2, "the cold read closes the open turn");
    assert!(f.host.summary_for(&id).is_none());
}

/// Grok sesshost2 blocker 1: a change committed after `observeProjections`
/// subscribes and before it folds the live log must still be reported. The
/// hook appends from another thread right after the subscription and gives
/// it time to commit; the change must arrive as the first frame after
/// `ready`, not vanish into the folded cursor.
#[test]
fn observe_projections_reports_a_change_committed_between_subscribe_and_fold() {
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let watched = f.live.create(&header(&f, "watched", None), None).unwrap().unwrap();
    watched.append(vec![title("before")]).unwrap();
    let appender = Arc::new(Mutex::new(None::<std::thread::JoinHandle<()>>));
    f.host.after_subscribe = Some(Arc::new({
        let (watched, appender) = (watched.clone(), appender.clone());
        move || {
            let watched = watched.clone();
            *appender.lock().unwrap() = Some(
                std::thread::Builder::new()
                    .name("concurrent-writer".into())
                    .spawn(move || watched.append(vec![title("raced")]).map(drop).unwrap())
                    .unwrap(),
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    }));
    let mut stream = f.host.observe_projections(&WireText::from("watched")).unwrap();
    appender.lock().unwrap().take().unwrap().join().unwrap();
    rt.block_on(async {
        assert_eq!(next(&mut stream).await, json!({"type": "ready"}));
        let change = next(&mut stream).await;
        assert_eq!((change["type"].clone(), change["seq"].clone()), (json!("projection"), json!(1)));
        assert!(change["changes"].as_array().unwrap().iter().any(|c| c["key"] == "title" && c["val"] == "raced"), "{change}");
    });
}

/// Grok sesshost2 should-fix: JSONL logs carry the original's stat-derived
/// revision, so a log replaced by a new file with the same bytes moves it
/// (the search corpus re-reads it), while an untouched log keeps it.
#[test]
fn jsonl_revisions_move_when_a_log_is_replaced_with_the_same_bytes() {
    use crate::session_files::SessionReader;
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let writer = f.live.create(&header(&f, "kept", None), None).unwrap().unwrap();
    writer.append(vec![title("one")]).unwrap();
    rt.block_on(f.live.dispose(&writer)).unwrap();
    let store = SessionStore { root: f._root.path().join("sessions"), encoding: Encoding::Plain, cache: None };
    let revision = || {
        let listed = store.revisions().unwrap();
        assert_eq!(listed.len(), 1);
        listed[0].1.clone().expect("a JSONL revision")
    };
    let before = revision();
    assert_eq!(revision(), before, "an untouched log keeps its revision");
    let log = walk(&store.root).into_iter().find(|path| path.to_string_lossy().ends_with(".jsonl")).unwrap();
    let bytes = std::fs::read(&log).unwrap();
    let replacement = log.with_extension("replacement");
    std::fs::write(&replacement, &bytes).unwrap();
    std::fs::rename(&replacement, &log).unwrap();
    assert_eq!(std::fs::read(&log).unwrap(), bytes);
    assert_ne!(revision(), before, "same bytes in a new file is a new revision");
}

/// Grok sesshost3 #9: an older-format log's revision carries the digest of
/// every generation path, including one whose header is unreadable (so not
/// listed): changing that file moves the older log's revision.
#[test]
fn older_format_revisions_cover_unreadable_generations() {
    use crate::session_files::{filename, SessionReader};
    let f = fixture();
    let store = SessionStore { root: f._root.path().join("sessions"), encoding: Encoding::Plain, cache: None };
    let dir = |id: &str| {
        let dir = crate::session_artifacts::session_dir(&store.root, Some(&f.cwd.0), &WireText::from(id).0).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    };
    let old = dir("old").join(filename(0, Encoding::Plain).unwrap());
    let cwd = serde_json::to_value(&f.cwd).unwrap();
    std::fs::write(&old, format!("{}\n", json!({"type":"session","version":0,"id":"old","createdAt":0,"cwd":cwd,"delegationDepth":0}))).unwrap();
    let broken = dir("broken").join(filename(crate::session_files::CURRENT, Encoding::Plain).unwrap());
    std::fs::write(&broken, "not a header\n").unwrap();
    let revision = || {
        let listed = store.revisions().unwrap();
        assert_eq!(listed.iter().map(|(header, _)| header.id.clone()).collect::<Vec<_>>(), [WireText::from("old")]);
        listed[0].1.clone().expect("a revision")
    };
    let before = revision();
    assert_eq!(before.matches(':').count(), 5, "file revision plus corpus digest: {before}");
    std::fs::write(&broken, "still not a header, but longer\n").unwrap();
    assert_ne!(revision(), before);
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else {
            found.push(path);
        }
    }
    found
}

/// Grok sesshost3 #4: `agent/disposed` still yields `api-session/added` for
/// the Agent's Session, summarized as it was registered, with the Agent gone
/// (`agentAvailable: false`), although detaching disposes the writer.
#[test]
fn agent_disposal_announces_the_session_it_leaves() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let writer = f.live.create(&header(&f, "leaving", None), None).unwrap().unwrap();
    writer.append(vec![title("kept")]).unwrap();
    let agents = crate::live_agents::LiveAgents::new(Some(f.live.clone()));
    let view = crate::desktop_tasks::AgentView {
        id: WireText::from("leaving"),
        status: "idle".into(),
        delegation_depth: 0,
        next_turn: 0,
        next_step: 0,
    };
    let agent = agents.enter(&WireText::from("leaving"), view, None, Some(writer.clone())).unwrap();
    let signals = f.signals.subscribe();
    rt.block_on(agents.detach(&agent)).unwrap();
    assert!(f.live.bound(&WireText::from("leaving")).is_none(), "the writer is disposed");
    // The original's order: `agent/disposed` before `session/disposed`.
    let queued: Vec<SessionSignal> = std::iter::from_fn(|| signals.try_next()).collect();
    let position = |agent: bool| {
        queued
            .iter()
            .position(|signal| match agent {
                true => matches!(signal, SessionSignal::AgentDisposed { .. }),
                false => matches!(signal, SessionSignal::Disposed { .. }),
            })
            .unwrap()
    };
    assert!(position(true) < position(false), "{queued:?}");
    let disposed = queued[position(true)].clone();
    let events = f.host.remote_events(&disposed);
    assert_eq!(events.len(), 1, "api-session/added");
    let summary: Value = serde_json::from_str(&serde_json::to_string(&events[0].1[0]).unwrap()).unwrap();
    assert_eq!(
        (summary["sessionId"].clone(), summary["agentAvailable"].clone(), summary["running"].clone()),
        (json!("leaving"), json!(false), json!(false))
    );
}

/// Grok sesshost3 #4 (spine order): `close_writer` closes a writer but keeps
/// it registered with its final log readable for `agent/disposed`
/// listeners; `release` then unbinds it and announces `session/disposed`.
#[test]
fn a_closed_writer_stays_registered_until_released() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let id = WireText::from("closing");
    let writer = f.live.create(&header(&f, "closing", None), None).unwrap().unwrap();
    writer.append(vec![title("last")]).unwrap();
    let signals = f.signals.subscribe();
    rt.block_on(f.live.close_writer(&writer)).unwrap();
    assert!(f.live.bound(&id).is_some(), "still registered");
    let session = f.live.agent_session(&id, Some(&writer), None).expect("its final log");
    assert_eq!(session.events.len(), 1);
    assert!(session.events[0].get().contains("last"));
    assert!(std::iter::from_fn(|| signals.try_next()).all(|signal| !matches!(signal, SessionSignal::Disposed { .. })));
    f.live.release(&writer);
    assert!(f.live.bound(&id).is_none());
    assert!(f.live.agent_session(&id, None, None).is_none());
    assert!(matches!(signals.try_next(), Some(SessionSignal::Disposed { .. })));
}

/// Grok sesshost2 blocker 3 (identity): an availability signal captures the
/// Agent's own Session only (`ctx.sessions.get(agent.id) === agent.session`):
/// a replaced or disposed binding captures nothing.
#[test]
fn agent_sessions_are_captured_only_for_the_agents_own_bound_session() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let h = header(&f, "x", None);
    let first = f.live.create(&h, None).unwrap().unwrap();
    first.append(vec![title("one")]).unwrap();
    rt.block_on(f.live.dispose(&first)).unwrap();
    let second = f.live.open(&h).unwrap().unwrap();
    let id = WireText::from("x");
    assert!(f.live.agent_session(&id, Some(&first), Some(false)).is_none(), "a replaced Session is not the Agent's");
    let captured = f.live.agent_session(&id, Some(&second), Some(true)).unwrap();
    assert_eq!((captured.header.id.clone(), captured.running), (id.clone(), Some(true)));
    rt.block_on(f.live.dispose(&second)).unwrap();
    assert!(f.live.agent_session(&id, None, None).is_none());
}

/// Codex sesshost1 should-fix: a Session whose write lease another owner
/// holds (here a second store handle, as another process would) is
/// `session/writer-held` with the Session id, the original's
/// `SessionAlreadyOwnedError` mapping in `resolveAgent`.
#[test]
fn a_session_held_by_another_writer_is_writer_held() {
    let mut f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let held = f.live.create(&header(&f, "held", None), None).unwrap().unwrap();
    held.append(vec![title("owned elsewhere")]).unwrap();
    rt.block_on(f.live.flush()).unwrap();
    let store = Arc::new(SessionStore { root: f._root.path().join("sessions"), encoding: Encoding::Plain, cache: None });
    let other = Arc::new(LiveSqliteSessions::new(store));
    f.host.live = Some(other.clone());
    f.host.agents = Some(Arc::new(crate::live_agents::LiveAgents::new(Some(other))));
    f.host.title_max_bytes = Some(120);
    let failure = rt
        .block_on(f.host.call("session/rename", &json!({"sessionId": "held", "title": "x"}).to_string()))
        .unwrap_err();
    assert_eq!(
        serde_json::from_str::<Value>(&failure).unwrap(),
        json!({
            "code": "session/writer-held",
            "message": "session \"held\" is already owned by an active write handle",
            "details": {"sessionId": "held"},
        })
    );
    assert_eq!(
        super::commands::activation_failure(&WireText::from("x"), "disk full").code,
        "gateway/internal"
    );
}

/// Codex sesshost1 should-fix: with the native inbox unit mounted, an
/// unrelated event whose wire text holds an unpaired UTF-16 surrogate escape
/// does not fail the projection baseline (live or cold) or the page opening.
#[test]
fn unpaired_surrogates_in_unrelated_events_keep_native_projections() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let writer = f.live.create(&header(&f, "lone", None), None).unwrap().unwrap();
    writer
        .append(vec![SessionEventInput {
            event_type: WireText::from("session/title"),
            data: {
                #[derive(serde::Serialize)]
                struct Title {
                    title: WireText,
                    #[serde(rename = "messageSeqs")]
                    message_seqs: [u64; 0],
                    source: Value,
                }
                // "half " + lone high surrogate + " pair"
                let title = WireText("half ".encode_utf16().chain([0xD800]).chain(" pair".encode_utf16()).collect());
                serde_json::value::to_raw_value(&Title { title, message_seqs: [], source: json!({"kind": "user"}) }).unwrap()
            },
            source_event_seqs: None,
            surface_op: None,
        }])
        .unwrap();
    // Page and projections keep the escape verbatim, so they are checked as
    // text: serde_json values cannot hold an unpaired surrogate.
    let read = |host: &SessionHost| {
        let page = rt.block_on(host.call("session/page", r#"{"address":{"kind":"session","sessionId":"lone"}}"#)).unwrap();
        let projections = rt.block_on(host.call("session/projections", r#"{"sessionId":"lone"}"#)).unwrap();
        (page, projections)
    };
    let inbox = r#""inbox":{"next-turn":[],"next-step":[]}"#;
    let (page, projections) = read(&f.host);
    assert!(page.contains(r"half \ud800 pair"), "{page}");
    assert!(projections.contains(inbox) && projections.contains(r#""asOfSeq":0"#), "{projections}");
    rt.block_on(f.live.dispose(&writer)).unwrap();
    let (page, projections) = read(&f.host);
    assert!(page.contains(r"half \ud800 pair"), "{page}");
    assert!(projections.contains(inbox) && projections.contains(r#""asOfSeq":0"#), "{projections}");
}

/// Codex sesshost1 should-fix (unload drain): facts published before the
/// hub closes are all emitted by a forwarder that only starts polling after
/// the close, so the desktop can await it before the streams retire.
#[test]
fn the_event_forwarder_drains_facts_published_before_the_close() {
    let f = fixture();
    let rt = runtime();
    let _context = rt.enter();
    let emitted = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = emitted.clone();
    let forward = f
        .host
        .remote_event_task(Arc::new(move |event: &str, _: &[crate::wire_json::WireJson]| {
            sink.lock().unwrap().push(event.to_owned());
            Ok(())
        }))
        .unwrap();
    let writer = f.live.create(&header(&f, "drained", None), None).unwrap().unwrap();
    writer
        .append(vec![input(&json!({
            "type": "user/message",
            "data": {"content": [{"type": "text", "text": "hi"}], "source": {"kind": "user"}, "role": "user", "id": "m1"},
            "options": {"surfaceOp": "append"},
        }))])
        .unwrap();
    f.signals.publish(SessionSignal::Error { id: WireText::from("drained"), message: "late".into() });
    rt.block_on(f.live.dispose(&writer)).unwrap();
    f.signals.close();
    rt.block_on(async { tokio::time::timeout(Duration::from_secs(5), forward).await.unwrap() });
    assert_eq!(
        *emitted.lock().unwrap(),
        ["api-session/added", "api-session/activity", "api-session/error", "api-session/removed"]
    );
}

/// Spine ask (round A item 2): a client-visible unit registered on the plugin
/// host's `sessionProjections` reaches clients through the session host once
/// it is composed with the root: `session/projections` serves its view (and
/// `summary_keys` its membership), it follows the Session's appends, and a
/// released unit leaves the next read.
#[tokio::test]
async fn plugin_host_projection_views_reach_session_host_clients() {
    use crate::plugin_host::registries::projections::{ProjectionDefinition, SessionProjections, WireView};
    use crate::plugin_host::registries::AgentHandle;
    use crate::plugin_host::{context::Scope, FiberState, Root, RootFacts};
    use crate::plugins::agent_loop::Agents;
    let work = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../work");
    std::fs::create_dir_all(&work).unwrap();
    let dir = tempfile::Builder::new().prefix("spine-").tempdir_in(&work).unwrap();
    let cwd = dunce::canonicalize(dir.path()).unwrap().to_string_lossy().into_owned();
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: cwd.clone(),
        env: Default::default(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let root = dir.path().join("sessions").to_string_lossy().into_owned();
    for (name, config) in [
        ("@deepseek-ai/dsh-session-persistence-jsonl", json!({"root": root, "compression": "none"})),
        ("@deepseek-ai/dsh-session-projection", json!({})),
        ("@deepseek-ai/dsh-llm", json!({})),
        ("@deepseek-ai/dsh-agent", json!({})),
        ("@deepseek-ai/dsh-agent-loop", json!({})),
    ] {
        let package = crate::plugins::core::plugin(name)
            .or_else(|| crate::plugins::agent_loop::plugin(name))
            .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
            .unwrap();
        let fiber = ctx.plugin(package, config, Scope::default()).unwrap();
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    }
    /// Counts `session/title` events.
    struct Marks;
    impl ProjectionDefinition for Marks {
        type State = u64;
        fn key(&self) -> &'static str {
            "test/marks"
        }
        fn state_version(&self) -> u32 {
            1
        }
        fn init(&self, _: &Value, _: u64) -> u64 {
            0
        }
        fn apply(&self, state: &mut u64, event: &Value) {
            if event["type"] == "session/title" {
                *state += 1;
            }
        }
    }
    fn unit(_: &Context, _: Value) -> Result<(), String> {
        Ok(())
    }
    use crate::plugin_host::Context;
    let owner = ctx
        .plugin(Arc::new(crate::plugins::FnPlugin { name: "marks", inject: &[], apply: unit }), Value::Null, Scope::default())
        .unwrap();
    let owner_ctx = ctx.for_fiber(owner.clone());
    let projections = ctx.get::<SessionProjections>("sessionProjections").unwrap();
    let handle = projections
        .register_wire(&owner_ctx, Marks, WireView { reads: Some(|name| name == "session/title"), ..WireView::new(|count: &u64| json!({ "count": count })) })
        .unwrap();
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = seen.clone();
    projections
        .on_changed(&ctx, std::rc::Rc::new(move |_: &crate::plugin_host::registries::AgentRef, key: &'static str, value: &Value, seq: u64| {
            sink.lock().unwrap().push((key, value.clone(), seq));
        }))
        .unwrap();
    let mut host = SessionHost::new(Arc::new(SessionStore { root: dir.path().join("elsewhere"), encoding: Encoding::Plain, cache: None }));
    host.signals = Some(Arc::new(SessionSignals::default()));
    host.projections = Some(ProjectionRegistry::configured(|_| true));
    let _listeners = host.attach_spine(&ctx).unwrap();
    let agents = ctx.get::<Agents>("agents").unwrap();
    let agent = agents.create("s1", &cwd, "scripted", "m").await.unwrap();
    let seq = agent.append("session/title", json!({"title": "t", "messageSeqs": [], "source": {"kind": "user"}}), None, false).unwrap();
    // The eager drive published the change.
    assert_eq!(*seen.lock().unwrap(), [("test/marks", json!({"count": 1}), seq)]);
    assert_eq!(handle.state_of(&*agent), 1);
    let read = || -> Value {
        let request = serde_json::from_value(json!({"sessionId": "s1"})).unwrap();
        serde_json::from_str(&host.projections(&request).unwrap()).unwrap()
    };
    let values = read();
    assert_eq!(values["values"]["test/marks"], json!({"count": 1}), "{values}");
    assert!(host.projections.as_ref().unwrap().summary_keys().contains(&"test/marks"));
    agent.append("session/title", json!({"title": "t", "messageSeqs": [], "source": {"kind": "user"}}), None, false).unwrap();
    assert_eq!(read()["values"]["test/marks"], json!({"count": 2}));
    owner.stop(&ctx);
    assert!(read()["values"].get("test/marks").is_none());
    assert!(!host.projections.as_ref().unwrap().has("test/marks"));
    agents.dispose("s1").await.unwrap();
}
