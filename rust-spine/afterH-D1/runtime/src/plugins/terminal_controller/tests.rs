use super::config::{terminal_title, valid_terminal_id, Config};
use super::retention::{Activity, ActivityState, HoldError, RetentionPolicy, TerminalRetention};
use super::screen::page_lines;
use super::shells::{
    discover_shells, find_shell, resolve_shell, Platform, ProviderError, ShellEnvironment,
    ShellProvider,
};
use super::stream::{TerminalFollower, OVERFLOW};
use super::types::*;
use crate::plugin_host::BoxFuture;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

fn shell(value: &Value) -> TerminalShell {
    serde_json::from_value::<(String, String, Vec<String>)>(json!([
        value["path"],
        value["name"],
        value["args"]
    ]))
    .map(|(path, name, args)| TerminalShell { path, name, args })
    .unwrap()
}

// --- screen.ts pageLines and its grapheme cut, recorded with Node 24.22.3 (Unicode 17; expC-term/record/pages.mjs) ---

#[test]
fn pages_match_the_recorded_original() {
    let corpus: Value = serde_json::from_str(include_str!("pages_corpus.json")).unwrap();
    let pages = corpus["pages"].as_array().unwrap();
    assert!(pages.len() > 1500);
    let mut failures = Vec::new();
    for row in pages {
        let lines: Vec<String> = serde_json::from_value(row["lines"].clone()).unwrap();
        let request = &row["request"];
        let page = page_lines(
            &lines,
            TerminalScreenRequest {
                offset: request["offset"].as_f64().unwrap(),
                count: request["count"].as_f64().unwrap(),
                max_bytes: request["maxBytes"].as_f64().unwrap(),
            },
        );
        let got = serde_json::to_value(&page).unwrap();
        let want = &row["out"];
        let same = got["text"] == want["text"]
            && got["truncated"] == want["truncated"]
            && ["totalLines", "lineBegin", "lineEnd"]
                .iter()
                .all(|key| got[key].as_f64() == want[key].as_f64());
        if !same {
            failures.push(format!("{lines:?} {request}\n  want {want}\n  got  {got}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} pages differ:\n{}",
        failures.len(),
        pages.len(),
        failures[..failures.len().min(8)].join("\n")
    );
}

// --- shells.ts ---

#[test]
fn find_shell_matches_the_recorded_original() {
    let corpus: Value = serde_json::from_str(include_str!("pages_corpus.json")).unwrap();
    let shells = vec![
        TerminalShell {
            path: "/bin/zsh".into(),
            name: "zsh".into(),
            args: vec!["-i".into()],
        },
        TerminalShell {
            path: "/usr/bin/bash".into(),
            name: "bash".into(),
            args: vec!["-i".into()],
        },
        TerminalShell {
            path: "C:\\Windows\\System32\\cmd.exe".into(),
            name: "cmd.exe".into(),
            args: vec![],
        },
        TerminalShell {
            path: "C:\\pwsh\\PWSH.exe".into(),
            name: "PWSH.exe".into(),
            args: vec!["-NoLogo".into()],
        },
    ];
    for row in corpus["finds"].as_array().unwrap() {
        let found = find_shell(&shells, row["name"].as_str().unwrap());
        let want = (!row["out"].is_null()).then(|| shell(&row["out"]));
        assert_eq!(found.cloned(), want, "{}", row["name"]);
    }
}

struct Scripted {
    env: ShellEnvironment,
    found: Value,
    calls: Mutex<Vec<String>>,
}

impl ShellProvider for Scripted {
    fn terminal_environment(&self) -> BoxFuture<'_, Result<ShellEnvironment, ProviderError>> {
        self.calls.lock().unwrap().push("env".into());
        Box::pin(async move { Ok(self.env.clone()) })
    }
    fn resolve_executable<'a>(
        &'a self,
        path: &'a str,
    ) -> BoxFuture<'a, Result<String, ProviderError>> {
        self.calls.lock().unwrap().push(format!("resolve {path}"));
        Box::pin(async move {
            match self.found.get(path).and_then(Value::as_str) {
                Some("TRANSPORT") => Err(ProviderError {
                    name: "SubprocessTransportError".into(),
                    message: "transport closed".into(),
                }),
                Some(found) => Ok(found.to_owned()),
                None => Err(ProviderError {
                    name: super::shells::EXECUTABLE_NOT_FOUND.into(),
                    message: format!("executable not found: {path}"),
                }),
            }
        })
    }
}

#[tokio::test]
async fn shell_discovery_matches_the_recorded_original() {
    let corpus: Value = serde_json::from_str(include_str!("pages_corpus.json")).unwrap();
    let candidates: Vec<String> = ["zsh", "bash", "fish", "pwsh", "powershell", "cmd"]
        .map(String::from)
        .to_vec();
    for scenario in corpus["discovered"].as_array().unwrap() {
        let provider = Scripted {
            env: ShellEnvironment {
                platform: if scenario["env"]["platform"] == "windows" {
                    Platform::Windows
                } else {
                    Platform::Posix
                },
                default_shell: scenario["env"]["defaultShell"].as_str().map(str::to_owned),
            },
            found: scenario["found"].clone(),
            calls: Mutex::new(Vec::new()),
        };
        let configured =
            (!scenario["configured"].is_null()).then(|| shell(&scenario["configured"]));
        let discovered = discover_shells(&provider, configured.as_ref(), &candidates).await;
        let resolved = resolve_shell(&provider, configured.as_ref()).await;
        let render = |error: &ProviderError| format!("{}: {}", error.name, error.message);
        match (&discovered, scenario["out"].as_array()) {
            (Ok(shells), Some(want)) => {
                assert_eq!(shells, &want.iter().map(shell).collect::<Vec<_>>())
            }
            (Err(error), None) => assert_eq!(render(error), scenario["error"].as_str().unwrap()),
            other => panic!("discovery differs: {other:?}"),
        }
        match &resolved {
            Ok(found) => assert_eq!(found, &shell(&scenario["resolved"])),
            Err(error) => assert_eq!(render(error), scenario["resolveError"].as_str().unwrap()),
        }
        let calls: Vec<String> = serde_json::from_value(scenario["calls"].clone()).unwrap();
        assert_eq!(*provider.calls.lock().unwrap(), calls);
    }
}

// --- types.ts frames: `JSON.stringify(frame)` byte for byte (expC-term/record/frames.mjs) ---

fn info(value: &Value) -> WebTerminalInfo {
    let party = |text: &Value| {
        if text == "agent" {
            TerminalParty::Agent
        } else {
            TerminalParty::User
        }
    };
    WebTerminalInfo {
        id: value["id"].as_str().unwrap().into(),
        shell: shell(&value["shell"]),
        title: value["title"].as_str().unwrap().into(),
        cwd: value["cwd"].as_str().unwrap().into(),
        cols: value["cols"].as_u64().unwrap(),
        rows: value["rows"].as_u64().unwrap(),
        state: match value["state"].as_str().unwrap() {
            "running" => TerminalState::Running,
            "exited" => TerminalState::Exited,
            _ => TerminalState::Failed,
        },
        exit_code: value["exitCode"].as_i64(),
        origin: party(&value["origin"]),
        control: party(&value["control"]),
        sandbox_mode: value["sandboxMode"]
            .as_str()
            .map(|_| TerminalSandboxMode::WorkspaceWrite),
        error: value["error"].as_str().map(str::to_owned),
    }
}

#[test]
fn frames_serialize_as_the_original_stringifies_them() {
    let corpus: Value = serde_json::from_str(include_str!("frames_corpus.json")).unwrap();
    for row in corpus.as_array().unwrap() {
        let value = &row["frame"];
        let sequence = || value["sequence"].as_u64().unwrap();
        let frame = match value["type"].as_str().unwrap() {
            "snapshot" => TerminalFrame::Snapshot {
                sequence: sequence(),
                screen: value["screen"].as_str().unwrap().into(),
                info: info(&value["info"]),
                writable: value["writable"].as_bool().unwrap(),
                input_window: value.get("inputWindow").cloned(),
            },
            "output" => TerminalFrame::Output {
                sequence: sequence(),
                data: value["data"].as_str().unwrap().into(),
            },
            "state" => TerminalFrame::State {
                info: info(&value["info"]),
                writable: value["writable"].as_bool().unwrap(),
            },
            _ => TerminalFrame::Ack {
                sequence: sequence(),
                refusal: value["refusal"].as_str().map(|text| {
                    if text == "read-only" {
                        Refusal::ReadOnly
                    } else {
                        Refusal::NotRunning
                    }
                }),
            },
        };
        let json = row["json"].as_str().unwrap();
        assert_eq!(serde_json::to_string(&frame).unwrap(), json);
        assert_eq!(frame.encoded_bytes(), json.len());
    }
}

// --- stream.spec.ts ---

fn frame() -> TerminalFrame {
    TerminalFrame::Output {
        sequence: 1,
        data: "终端".into(),
    }
}

fn live() -> (watch::Sender<bool>, watch::Receiver<bool>) {
    watch::channel(false)
}

#[tokio::test]
async fn follower_accepts_the_exact_byte_limit_and_restores_capacity() {
    let follower = TerminalFollower::new(frame().encoded_bytes());
    let (_keep, signal) = live();
    let mut stream = follower.read(signal);
    follower.push(frame());
    assert_eq!(stream.next().await, Some(Ok(frame())));
    follower.push(frame());
    follower.finish();
    follower.push(TerminalFrame::Output {
        sequence: 2,
        data: "终端".into(),
    });
    assert_eq!(stream.next().await, Some(Ok(frame())));
    assert_eq!(stream.next().await, None);
}

#[tokio::test]
async fn follower_fails_accumulated_overflow_by_encoded_size() {
    let follower = TerminalFollower::new(frame().encoded_bytes());
    follower.push(frame());
    follower.push(frame());
    let (_keep, signal) = live();
    let failure = follower.read(signal).next().await;
    assert_eq!(failure, Some(Err(OVERFLOW.into())));
    assert!(OVERFLOW.contains("reconnect to recover"));
}

#[tokio::test]
async fn follower_discards_queued_data_when_detached() {
    let follower = TerminalFollower::new(1000);
    follower.push(frame());
    follower.close();
    follower.push(frame());
    let (_keep, signal) = live();
    assert_eq!(follower.read(signal).next().await, None);
}

#[tokio::test]
async fn follower_delivers_nothing_to_an_aborted_request() {
    let follower = TerminalFollower::new(1000);
    follower.push(frame());
    let (abort, signal) = live();
    abort.send_replace(true);
    assert_eq!(follower.read(signal).next().await, None);
}

#[tokio::test]
async fn follower_wakes_a_waiting_reader_for_output_then_completion() {
    let follower = TerminalFollower::new(1000);
    let (_keep, signal) = live();
    let mut stream = follower.read(signal);
    let pusher = follower.clone();
    let push = tokio::spawn(async move {
        tokio::task::yield_now().await;
        pusher.push(frame());
    });
    assert_eq!(stream.next().await, Some(Ok(frame())));
    push.await.unwrap();
    let finisher = follower.clone();
    let finish = tokio::spawn(async move {
        tokio::task::yield_now().await;
        finisher.finish();
    });
    assert_eq!(stream.next().await, None);
    finish.await.unwrap();
}

#[tokio::test]
async fn follower_wakes_a_waiting_reader_on_cancellation() {
    let follower = TerminalFollower::new(1000);
    let (abort, signal) = live();
    let mut stream = follower.read(signal);
    let cancel = tokio::spawn(async move {
        tokio::task::yield_now().await;
        abort.send_replace(true);
        abort
    });
    assert_eq!(stream.next().await, None);
    drop(cancel.await.unwrap());
}

#[tokio::test]
async fn follower_closes_when_its_consumer_returns_early() {
    let follower = TerminalFollower::new(1000);
    let (_keep, signal) = live();
    let mut stream = follower.read(signal.clone());
    follower.push(frame());
    let _ = stream.next().await;
    drop(stream);
    follower.push(frame());
    assert_eq!(follower.read(signal).next().await, None);
}

#[tokio::test]
async fn follower_ignores_a_late_failure_after_close_or_finish() {
    let follower = TerminalFollower::new(1000);
    follower.close();
    follower.fail("late write failed".into());
    let (_keep, signal) = live();
    assert_eq!(follower.read(signal.clone()).next().await, None);
    let follower = TerminalFollower::new(1000);
    follower.push(frame());
    follower.finish();
    follower.fail("late write failed".into());
    let mut stream = follower.read(signal);
    assert_eq!(stream.next().await, Some(Ok(frame())));
    assert_eq!(stream.next().await, None);
}

// --- retention.spec.ts, on a paused clock ---

struct Harness {
    owner: TerminalRetention,
    inspects: Arc<Mutex<u32>>,
    terminates: Arc<Mutex<u32>>,
    failed: Arc<Mutex<Vec<String>>>,
    /// Scripted inspections (`mockResolvedValueOnce` and friends); the default answer when empty.
    next_inspect: Arc<Mutex<VecDeque<BoxFuture<'static, Result<Activity, String>>>>>,
    default_inspect: Arc<Mutex<Activity>>,
    next_terminate: Arc<Mutex<VecDeque<BoxFuture<'static, Result<(), String>>>>>,
}

fn harness(unattended: f64, poll: f64, retry: f64) -> Harness {
    let inspects = Arc::new(Mutex::new(0));
    let terminates = Arc::new(Mutex::new(0));
    let failed = Arc::new(Mutex::new(Vec::new()));
    let next_inspect: Arc<Mutex<VecDeque<BoxFuture<'static, Result<Activity, String>>>>> =
        Arc::default();
    let default_inspect = Arc::new(Mutex::new(Activity {
        state: ActivityState::Idle,
        revision: 1.0,
    }));
    let next_terminate: Arc<Mutex<VecDeque<BoxFuture<'static, Result<(), String>>>>> =
        Arc::default();
    let owner = {
        let (inspects, next_inspect, default_inspect) = (
            inspects.clone(),
            next_inspect.clone(),
            default_inspect.clone(),
        );
        let (terminates, next_terminate, failed) =
            (terminates.clone(), next_terminate.clone(), failed.clone());
        TerminalRetention::new(
            RetentionPolicy {
                unattended_timeout_ms: unattended,
                activity_poll_interval_ms: poll,
                cleanup_retry_ms: retry,
            },
            Arc::new(move || {
                *inspects.lock().unwrap() += 1;
                let scripted = next_inspect.lock().unwrap().pop_front();
                let fallback = *default_inspect.lock().unwrap();
                scripted.unwrap_or_else(|| Box::pin(async move { Ok(fallback) }))
            }),
            Arc::new(move || {
                *terminates.lock().unwrap() += 1;
                next_terminate
                    .lock()
                    .unwrap()
                    .pop_front()
                    .unwrap_or_else(|| Box::pin(async { Ok(()) }))
            }),
            Arc::new(move |error| failed.lock().unwrap().push(error)),
        )
    };
    Harness {
        owner,
        inspects,
        terminates,
        failed,
        next_inspect,
        default_inspect,
        next_terminate,
    }
}

/// `vi.advanceTimersByTimeAsync(ms)`: millisecond steps with the scheduled work run in between.
async fn advance(ms: u64) {
    for _ in 0..ms {
        settle().await;
        tokio::time::advance(std::time::Duration::from_millis(1)).await;
    }
    settle().await;
}

async fn settle() {
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
}

fn count(counter: &Arc<Mutex<u32>>) -> u32 {
    *counter.lock().unwrap()
}

fn deferred<T: Send + 'static>() -> (tokio::sync::oneshot::Sender<T>, BoxFuture<'static, T>) {
    let (send, receive) = tokio::sync::oneshot::channel();
    (
        send,
        Box::pin(async move { receive.await.expect("resolved") }),
    )
}

#[tokio::test(start_paused = true)]
async fn retention_starts_the_whole_idle_grace_at_the_first_idle_observation() {
    let h = harness(100.0, 10.0, 20.0);
    advance(99).await;
    assert_eq!(count(&h.terminates), 0);
    advance(1).await;
    assert_eq!(count(&h.terminates), 1);
    advance(1000).await;
    assert_eq!(count(&h.terminates), 1);
}

#[tokio::test(start_paused = true)]
async fn retention_holds_two_windows_and_restarts_the_grace_after_the_last() {
    let h = harness(100.0, 10.0, 20.0);
    let (a, a_signal) = live();
    let (b, b_signal) = live();
    let mut first = h.owner.retain(a_signal);
    let mut second = h.owner.retain(b_signal);
    assert_eq!(first.next().await, Some(Ok(())));
    assert_eq!(second.next().await, Some(Ok(())));
    a.send_replace(true);
    advance(500).await;
    assert_eq!(count(&h.inspects), 0);
    b.send_replace(true);
    advance(99).await;
    assert_eq!(count(&h.terminates), 0);
    advance(1).await;
    assert_eq!(count(&h.terminates), 1);
    assert_eq!(first.next().await, None);
    assert_eq!(second.next().await, None);
}

#[tokio::test(start_paused = true)]
async fn retention_protects_busy_and_unknown_work_then_gives_the_full_grace() {
    for state in [ActivityState::Busy, ActivityState::Unknown] {
        let h = harness(100.0, 10.0, 20.0);
        *h.default_inspect.lock().unwrap() = Activity {
            state,
            revision: 2.0,
        };
        advance(1000).await;
        assert_eq!(count(&h.terminates), 0);
        *h.default_inspect.lock().unwrap() = Activity {
            state: ActivityState::Idle,
            revision: 3.0,
        };
        advance(109).await;
        assert_eq!(count(&h.terminates), 0);
        advance(1).await;
        assert_eq!(count(&h.terminates), 1);
        h.owner.dispose().await.unwrap();
    }
}

#[tokio::test(start_paused = true)]
async fn retention_invalidates_elapsed_grace_on_failure_input_and_revisions() {
    let h = harness(100.0, 10.0, 20.0);
    advance(90).await;
    h.next_inspect
        .lock()
        .unwrap()
        .push_back(Box::pin(async { Err("SSH unavailable".to_string()) }));
    advance(90).await;
    h.owner.invalidate();
    advance(90).await;
    *h.default_inspect.lock().unwrap() = Activity {
        state: ActivityState::Idle,
        revision: 2.0,
    };
    advance(100).await;
    assert_eq!(count(&h.terminates), 0);
    advance(10).await;
    assert_eq!(count(&h.terminates), 1);
}

#[tokio::test(start_paused = true)]
async fn retention_discards_an_observation_invalidated_by_a_reconnect() {
    let h = harness(100.0, 10.0, 20.0);
    advance(90).await;
    let (resolve, pending) = deferred();
    h.next_inspect.lock().unwrap().push_back(pending);
    advance(10).await;
    let (abort, signal) = live();
    let mut stream = h.owner.retain(signal);
    assert_eq!(stream.next().await, Some(Ok(())));
    abort.send_replace(true);
    resolve
        .send(Ok(Activity {
            state: ActivityState::Idle,
            revision: 1.0,
        }))
        .unwrap();
    advance(99).await;
    assert_eq!(count(&h.terminates), 0);
    advance(1).await;
    assert_eq!(count(&h.terminates), 1);
    assert_eq!(stream.next().await, None);
}

#[tokio::test(start_paused = true)]
async fn retention_keeps_failed_cleanup_closed_and_retries_once() {
    let h = harness(100.0, 10.0, 20.0);
    h.next_terminate
        .lock()
        .unwrap()
        .push_back(Box::pin(async { Err("process still alive".to_string()) }));
    advance(100).await;
    assert_eq!(h.failed.lock().unwrap().len(), 1);
    let (_keep, signal) = live();
    let refused = h.owner.retain(signal).next().await;
    assert!(
        matches!(refused, Some(Err(HoldError::Remote(RemoteFailure::Unavailable(ref message)))) if message.contains("unavailable"))
    );
    advance(19).await;
    assert_eq!(count(&h.terminates), 1);
    advance(1).await;
    assert_eq!(count(&h.terminates), 2);
}

#[tokio::test(start_paused = true)]
async fn retention_joins_explicit_cleanup_ends_holds_and_cancels_timers() {
    let h = harness(100.0, 10.0, 20.0);
    let (_keep, signal) = live();
    let mut stream = h.owner.retain(signal);
    assert_eq!(stream.next().await, Some(Ok(())));
    let (resolve, pending) = deferred();
    h.next_terminate.lock().unwrap().push_back(pending);
    let first = h.owner.close();
    let second = h.owner.close();
    assert_eq!(stream.next().await, None);
    resolve.send(Ok(())).unwrap();
    first.await.unwrap();
    second.await.unwrap();
    h.owner.dispose().await.unwrap();
    assert!(!h.owner.timer_armed());
    assert_eq!(count(&h.terminates), 1);
}

#[tokio::test(start_paused = true)]
async fn retention_can_disable_automatic_reclamation() {
    let h = harness(0.0, 10.0, 20.0);
    advance(1000).await;
    assert_eq!(count(&h.inspects), 0);
    let (abort, signal) = live();
    abort.send_replace(true);
    assert_eq!(
        h.owner.retain(signal).next().await,
        Some(Err(HoldError::Aborted))
    );
    h.owner.close().await.unwrap();
    assert_eq!(count(&h.terminates), 1);
}

#[tokio::test(start_paused = true)]
async fn retention_keeps_a_long_cleanup_retry() {
    let h = harness(0.0, 10.0, 3_000_000_000.0);
    h.next_terminate
        .lock()
        .unwrap()
        .push_back(Box::pin(async { Err("retry".to_string()) }));
    assert_eq!(h.owner.close().await, Err("retry".into()));
    settle().await;
    tokio::time::advance(std::time::Duration::from_millis(2_999_999_999)).await;
    settle().await;
    assert_eq!(count(&h.terminates), 1);
    advance(1).await;
    assert_eq!(count(&h.terminates), 2);
}

#[tokio::test(start_paused = true)]
async fn retention_does_not_overlap_activity_queries() {
    let h = harness(100.0, 10.0, 20.0);
    let (resolve, pending) = deferred();
    h.next_inspect.lock().unwrap().push_back(pending);
    advance(0).await;
    let (abort, signal) = live();
    let mut stream = h.owner.retain(signal);
    assert_eq!(stream.next().await, Some(Ok(())));
    abort.send_replace(true);
    advance(0).await;
    assert_eq!(count(&h.inspects), 1);
    resolve
        .send(Ok(Activity {
            state: ActivityState::Idle,
            revision: 1.0,
        }))
        .unwrap();
    advance(10).await;
    assert_eq!(count(&h.inspects), 2);
    assert_eq!(count(&h.terminates), 0);
}

#[tokio::test(start_paused = true)]
async fn retention_disposal_waits_for_the_observation_before_reporting_failure() {
    let h = harness(100.0, 10.0, 20.0);
    let (resolve, pending) = deferred();
    h.next_inspect.lock().unwrap().push_back(pending);
    advance(0).await;
    h.next_terminate
        .lock()
        .unwrap()
        .push_back(Box::pin(async { Err("cleanup failed".to_string()) }));
    let owner = h.owner.clone();
    let disposed = tokio::spawn(async move { owner.dispose().await });
    advance(0).await;
    assert!(!disposed.is_finished());
    resolve
        .send(Ok(Activity {
            state: ActivityState::Unknown,
            revision: 1.0,
        }))
        .unwrap();
    assert_eq!(disposed.await.unwrap(), Err("cleanup failed".into()));
}

#[tokio::test(start_paused = true)]
async fn retention_disposal_waits_for_pending_cleanup_after_the_observation() {
    let h = harness(100.0, 10.0, 20.0);
    let (observed, observation) = deferred();
    let (cleaned, cleanup) = deferred();
    h.next_inspect.lock().unwrap().push_back(observation);
    h.next_terminate.lock().unwrap().push_back(cleanup);
    advance(0).await;
    let owner = h.owner.clone();
    let disposed = tokio::spawn(async move { owner.dispose().await });
    observed
        .send(Ok(Activity {
            state: ActivityState::Unknown,
            revision: 1.0,
        }))
        .unwrap();
    advance(0).await;
    assert!(!disposed.is_finished());
    cleaned.send(Ok(())).unwrap();
    disposed.await.unwrap().unwrap();
}

// --- index.ts checks ---

#[test]
fn titles_identities_dimensions_and_configuration() {
    assert_eq!(terminal_title("  build  "), Ok("build".into()));
    assert!(terminal_title("   ").is_err());
    assert!(terminal_title(&"가".repeat(121)).is_err());
    assert_eq!(terminal_title(&"가".repeat(120)), Ok("가".repeat(120)));
    assert!(
        terminal_title(&"😀".repeat(61)).is_err(),
        "120 is counted in UTF-16 units"
    );
    assert!(valid_terminal_id("tab-1_A"));
    assert!(!valid_terminal_id(""));
    assert!(!valid_terminal_id("탭"));
    assert!(!valid_terminal_id(&"a".repeat(129)));
    let config = Config::default();
    assert!(config.dimensions(2.0, 1.0).is_ok());
    assert!(config.dimensions(500.0, 200.0).is_ok());
    for (cols, rows) in [
        (1.0, 1.0),
        (501.0, 24.0),
        (80.0, 0.0),
        (80.0, 201.0),
        (80.5, 24.0),
        (f64::NAN, 24.0),
    ] {
        assert_eq!(
            config.dimensions(cols, rows),
            Err("Terminal dimensions exceed the configured limits".into())
        );
    }
    assert_eq!(Config::from_value(&json!({})).unwrap(), Config::default());
    let custom = Config::from_value(&json!({ "maxTerminals": 2, "shell": { "path": "bash", "name": "Bash" }, "unattendedTimeoutMs": 0 })).unwrap();
    assert_eq!(custom.max_terminals, 2.0);
    assert_eq!(
        custom.shell,
        Some(TerminalShell {
            path: "bash".into(),
            name: "Bash".into(),
            args: vec![]
        })
    );
    assert_eq!(custom.unattended_timeout_ms, 0.0);
    assert!(Config::from_value(&json!({ "maxBufferedBytes": 1023 })).is_err());
    assert!(Config::from_value(&json!({ "maxCols": 2.5 })).is_err());
    assert!(Config::from_value(&json!({ "shellCandidates": [""] })).is_err());
}
