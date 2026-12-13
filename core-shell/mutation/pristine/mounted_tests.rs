//! The shell and job packages mounted on a real plugin host with real agents
//! and Session logs, called through the tools registry: the contracts the
//! unit flows bypass (registration switch on unload, completion notices,
//! the `shell` bridge, coded spawn failures).
use crate::plugin_host::context::Scope;
use crate::plugin_host::fiber::Fiber;
use crate::plugin_host::registries::tools::Tools;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{Context, FiberState, Plugin, Root, RootFacts};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::session_inbox::InboxTarget;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

const CHECKS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn package(name: &str) -> Arc<dyn Plugin> {
    super::plugin(name)
        .or_else(|| crate::plugins::core::plugin(name))
        .or_else(|| crate::plugins::agent_loop::plugin(name))
        .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
        .or_else(|| crate::plugins::interim::plugin(name))
        .unwrap_or_else(|| panic!("no plugin {name}"))
}

struct Harness {
    ctx: Context,
    dir: tempfile::TempDir,
    jobs: Arc<Fiber>,
}

struct Called {
    text: String,
    is_error: bool,
}

fn host(tool_jobs: Value) -> Harness {
    host_with(Some(tool_jobs))
}

/// The stack, with `@deepseek-ai/dsh-tool-jobs` (unscoped) only when configured.
fn host_with(tool_jobs: Option<Value>) -> Harness {
    let dir = tempfile::Builder::new().prefix("shell-mounted-").tempdir_in(CHECKS).unwrap();
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: dir.path().to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let mount = |name: &str, config: Value| {
        let fiber = ctx.plugin(package(name), config, Scope::default()).expect("plugin");
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
        fiber
    };
    let root = dir.path().join("sessions").to_string_lossy().into_owned();
    mount("@deepseek-ai/dsh-session-persistence-jsonl", json!({"root": root, "compression": "none"}));
    for name in [
        "@deepseek-ai/dsh-llm",
        "@deepseek-ai/dsh-agent",
        "@deepseek-ai/dsh-agent-loop",
        "@deepseek-ai/dsh-system-prompt",
        "@deepseek-ai/dsh-tools",
        "@deepseek-ai/dsh-working-directory",
        "@deepseek-ai/dsh-subprocess-local",
    ] {
        mount(name, json!({}));
    }
    mount("@deepseek-ai/dsh-bash-local", json!({"graceMs": 200}));
    mount("@deepseek-ai/dsh-shell-env", json!({}));
    let jobs = mount("@deepseek-ai/dsh-jobs-local", json!({}));
    mount("@deepseek-ai/dsh-tool-bash", json!({}));
    if let Some(tool_jobs) = tool_jobs {
        mount("@deepseek-ai/dsh-tool-jobs", tool_jobs);
    }
    Harness { ctx, dir, jobs }
}

impl Harness {
    async fn agent(&self, id: &str) -> AgentRef {
        let agents = self.ctx.get::<Agents>("agents").unwrap();
        let cwd = dunce::canonicalize(self.dir.path()).unwrap().to_string_lossy().into_owned();
        let agent: Arc<Agent> = agents.create(id, &cwd, "mock", "mock").await.unwrap();
        let agent: AgentRef = agent;
        agent.append("turn/start", json!({"turn": 1}), None, false).unwrap();
        agent
    }

    fn live(&self, agent: &AgentRef) -> Arc<Agent> {
        self.ctx.get::<Agents>("agents").unwrap().get(&agent.id()).unwrap()
    }

    /// One call through the registry; the recorded `tool/result`.
    async fn call(&self, agent: &AgentRef, name: &str, args: Value) -> Called {
        let tools = self.ctx.get::<Tools>("tools").unwrap();
        let (_tx, signal) = watch::channel(false);
        let id = format!("call-{}", uuid::Uuid::new_v4());
        let arguments = Value::String(args.to_string());
        tools
            .execute(agent, 1, 1, &[json!({"id": id, "name": name, "arguments": arguments})], &signal)
            .await
            .unwrap();
        let events = self.live(agent).session().logical_events().unwrap();
        let result = events
            .iter()
            .rev()
            .map(|text| serde_json::from_str::<Value>(text).unwrap())
            .find(|event| event["type"] == "tool/result")
            .unwrap();
        let data = &result["data"];
        Called {
            text: data["message"]["content"][0]["text"].as_str().unwrap_or_default().to_owned(),
            is_error: data["message"]["isError"].as_bool().unwrap(),
        }
    }

    fn bash_parameters(&self) -> Value {
        self.ctx
            .get::<Tools>("tools")
            .unwrap()
            .definitions()
            .into_iter()
            .find(|definition| definition.name == "bash")
            .map(|definition| definition.parameters)
            .unwrap_or(Value::Null)
    }
}

#[tokio::test]
async fn bash_runs_through_the_registry_and_projects_an_unconfined_shell() {
    let h = host(json!({}));
    let agent = h.agent("s-mounted-1").await;
    let called = h.call(&agent, "bash", json!({"description": "say hi", "command": "echo hi; exit 3"})).await;
    assert_eq!(called.text, "hi\n[exit code: 3]");
    assert!(!called.is_error);
    // The presets read `ctx.shell.sandboxMode`: absent for the local executor.
    assert_eq!(h.ctx.bridge("shell").and_then(|bridge| bridge.project()), Some(json!({})));
    let failed = h
        .call(&agent, "bash", json!({"description": "d", "command": "true", "workdir": "/definitely/not/here"}))
        .await;
    assert!(failed.is_error);
    assert_eq!(
        failed.text,
        "Error: cannot start \"bash\": the program or the working directory does not exist (spawn bash ENOENT)"
    );
}

#[tokio::test]
async fn unloading_jobs_restores_the_foreground_tool() {
    let h = host(json!({}));
    assert!(h.bash_parameters()["properties"].get("run_in_background").is_some());
    h.jobs.stop(&h.ctx);
    h.ctx.root().settle().await;
    let parameters = h.bash_parameters();
    assert!(parameters.is_object(), "the bash tool survives the jobs unload");
    assert!(parameters["properties"].get("run_in_background").is_none());
    let agent = h.agent("s-mounted-2").await;
    let called = h.call(&agent, "bash", json!({"description": "d", "command": "echo still"})).await;
    assert_eq!(called.text, "still\n");
}

fn tool_jobs_notices(live: &Agent) -> Vec<Value> {
    live.session()
        .inbox()
        .unwrap()
        .queue(InboxTarget::NextStep)
        .iter()
        .filter_map(|message| serde_json::from_str::<Value>(message.json().get()).ok())
        .filter(|message| message["source"]["kind"] == "tool-jobs")
        .collect()
}

/// Codex shell1 blocker 5 (`job_output`): a user steer releases the wait; a
/// settlement that lands after the read saw the job running stays withheld,
/// and ending the released read delivers it. It must not be dropped.
#[tokio::test]
async fn a_settlement_after_a_steered_read_is_delivered_not_lost() {
    let h = host(json!({"completionDelivery": "quiet"}));
    let agent = h.agent("s-mounted-4").await;
    let started = h
        .call(&agent, "bash", json!({"description": "d", "command": "sleep 30", "run_in_background": true}))
        .await;
    let id = started.text.strip_prefix("started background job ").unwrap().to_owned();
    let live = h.live(&agent);
    // Pending user input releases the wait at once (`user steered`).
    crate::plugin_host::registries::AgentHandle::inject(
        live.as_ref(),
        json!({"role": "user", "id": uuid::Uuid::new_v4().to_string(),
               "content": [{"type": "text", "text": "steer"}], "source": {"kind": "user"}}),
    )
    .unwrap();
    let settled = json!({
        "type": "settled",
        "job": {"id": id, "owner": agent.id(), "kind": "bash", "label": "sleep 30",
                "status": "completed", "exitCode": 0, "output": {"total": 0, "earliest": 0}},
    });
    super::tool_jobs::read_hooks::after_read(&id, Box::new(move |publish| publish(&settled)));
    let read = h.call(&agent, "job_output", json!({"job_id": id, "wait": true, "timeout_ms": 5000})).await;
    assert!(read.text.contains("user steered"), "{}", read.text);
    let notices = tool_jobs_notices(&live);
    assert_eq!(notices.len(), 1, "the withheld settlement is delivered when the read ends");
    let text = notices[0]["content"][0]["text"].as_str().unwrap();
    assert!(text.starts_with(&format!("background job {id} ")), "{text}");
    h.call(&agent, "job_kill", json!({"job_id": id})).await;
}

/// Codex shell3 finding 3: a plain `job_output` reports the job running; a
/// settlement delivered right after that snapshot keeps its notice. The read
/// withdraws only a notice its own result covers.
#[tokio::test]
async fn a_notice_newer_than_the_read_snapshot_is_kept() {
    let h = host(json!({"completionDelivery": "quiet"}));
    let agent = h.agent("s-mounted-5").await;
    let started = h
        .call(&agent, "bash", json!({"description": "d", "command": "sleep 30", "run_in_background": true}))
        .await;
    let id = started.text.strip_prefix("started background job ").unwrap().to_owned();
    let live = h.live(&agent);
    let settled = json!({
        "type": "settled",
        "job": {"id": id, "owner": agent.id(), "kind": "bash", "label": "sleep 30",
                "status": "completed", "exitCode": 0, "output": {"total": 0, "earliest": 0}},
    });
    let landing: Arc<std::sync::Mutex<Option<tokio::task::JoinHandle<()>>>> = Arc::default();
    {
        let landing = landing.clone();
        super::tool_jobs::read_hooks::after_read(
            &id,
            Box::new(move |publish| {
                let task = super::tool_jobs::read_hooks::publish_after(publish, settled);
                *landing.lock().unwrap() = Some(task);
            }),
        );
    }
    let read = h.call(&agent, "job_output", json!({"job_id": id})).await;
    assert!(read.text.ends_with("[status: running]"), "{}", read.text);
    let task = landing.lock().unwrap().take().expect("the hook ran");
    task.await.unwrap();
    let notices = tool_jobs_notices(&live);
    assert_eq!(notices.len(), 1, "the settlement after the snapshot keeps its notice");
    h.call(&agent, "job_kill", json!({"job_id": id})).await;
}

/// Run `future` to completion on this thread (a listener has no executor):
/// poll, then sleep briefly, until it is ready.
fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    let mut future = std::pin::pin!(future);
    loop {
        if let std::task::Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Codex shell3 finding 4: inbox listeners run after the notice was
/// delivered, outside the delivery step, so a listener that synchronously
/// reads the announced job (`job_output`) neither deadlocks nor reenters it.
#[tokio::test]
async fn an_inbox_listener_can_read_the_job_its_notice_announces() {
    use crate::plugin_host::registries::agents::AgentInboxInserted;
    let h = host(json!({"completionDelivery": "quiet"}));
    let agent = h.agent("s-mounted-6").await;
    let live = h.live(&agent);
    let tools = h.ctx.get::<Tools>("tools").unwrap();
    let (read_tx, read_rx) = std::sync::mpsc::channel::<Result<(), String>>();
    let read_tx = std::sync::Mutex::new(Some(read_tx));
    let listener: Arc<<AgentInboxInserted as crate::plugin_host::Event>::Listener> =
        Arc::new(move |subject: &AgentRef, message: &Value| {
            if message["source"]["kind"] != "tool-jobs" {
                return;
            }
            let Some(read_tx) = read_tx.lock().unwrap().take() else { return };
            let text = message["content"][0]["text"].as_str().unwrap_or_default();
            let id = text.split_whitespace().nth(2).unwrap_or_default().to_owned();
            let calls = [json!({"id": "call-listener", "name": "job_output",
                                "arguments": json!({"job_id": id}).to_string()})];
            let (_abort, signal) = watch::channel(false);
            let _ = read_tx.send(block_on(tools.execute(subject, 1, 2, &calls, &signal)).map(|_| ()));
        });
    let _subscription = h.ctx.on::<AgentInboxInserted>(listener).unwrap();
    h.call(&agent, "bash", json!({"description": "d", "command": "echo hi", "run_in_background": true}))
        .await;
    let read = tokio::task::spawn_blocking(move || read_rx.recv_timeout(Duration::from_secs(10)))
        .await
        .unwrap();
    assert_eq!(read, Ok(Ok(())), "the listener's job_output completed");
    let result = live
        .session()
        .logical_events()
        .unwrap()
        .iter()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .filter(|event| event["type"] == "tool/result")
        .last()
        .unwrap();
    assert_eq!(result["data"]["message"]["content"][0]["text"], "hi\n[status: completed, exit code: 0]");
    assert!(tool_jobs_notices(&live).is_empty(), "the listener's read withdrew the notice");
}

#[tokio::test]
async fn a_quiet_completion_notice_reaches_the_owner_inbox() {
    let h = host(json!({"completionDelivery": "quiet"}));
    let agent = h.agent("s-mounted-3").await;
    let started = h
        .call(&agent, "bash", json!({"description": "d", "command": "echo bg", "run_in_background": true}))
        .await;
    let id = started.text.strip_prefix("started background job ").unwrap().to_owned();
    let live = h.live(&agent);
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    let notice = loop {
        let queued: Vec<Value> = live
            .session()
            .inbox()
            .unwrap()
            .queue(InboxTarget::NextStep)
            .iter()
            .filter_map(|message| serde_json::from_str::<Value>(message.json().get()).ok())
            .filter(|message| message["source"]["kind"] == "tool-jobs")
            .collect();
        if let Some(notice) = queued.into_iter().next() {
            break notice;
        }
        assert!(std::time::Instant::now() < deadline, "no completion notice for {id}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    let text = notice["content"][0]["text"].as_str().unwrap();
    assert!(text.starts_with(&format!("background job {id} (bash: echo bg) finished [status: completed, exit code: 0]")), "{text}");
    // `job_output` withdraws the pending notice and returns its held read.
    let read = h.call(&agent, "job_output", json!({"job_id": id})).await;
    assert_eq!(read.text, "bg\n[status: completed, exit code: 0]");
    let still_queued = live
        .session()
        .inbox()
        .unwrap()
        .queue(InboxTarget::NextStep)
        .iter()
        .filter_map(|message| serde_json::from_str::<Value>(message.json().get()).ok())
        .any(|message| message["source"]["kind"] == "tool-jobs");
    assert!(!still_queued, "job_output withdraws the notice");
}

/// A plugin that hands back the context it was applied with.
struct Probe(std::sync::Mutex<Option<Context>>);

impl Plugin for Probe {
    fn name(&self) -> &str {
        "test:probe"
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        *self.0.lock().unwrap() = Some(ctx.clone());
        Ok(())
    }
}

/// A context mounted for one event receiver (an agent id).
fn scoped_context(ctx: &Context, receiver: &str) -> Context {
    let probe = Arc::new(Probe(std::sync::Mutex::default()));
    let scope = Scope {
        receiver: Some(receiver.to_owned()),
        ..Default::default()
    };
    let fiber = ctx.plugin(probe.clone(), json!({}), scope).expect("probe");
    assert_eq!(fiber.state(), FiberState::Active);
    let scoped = probe.0.lock().unwrap().clone().unwrap();
    assert_eq!(scoped.receiver(), Some(receiver));
    scoped
}

fn quick_job(jobs: &super::jobs::JobsService, owner: &str) -> Result<String, super::tool_support::ToolError> {
    use crate::local_jobs::{Hooks, JobRequest, Outcome, TerminalStatus};
    let request = JobRequest {
        kind: super::jobs::wire("bash"),
        label: super::jobs::wire("true"),
        owner: Some(super::jobs::wire(owner)),
        tool_call: None,
        output_limit_bytes: None,
    };
    jobs.start(request, vec![], |_producer| {
        Ok(Hooks {
            cancel: Arc::new(|_reason| Ok(())),
            done: async {
                Ok(Outcome {
                    status: TerminalStatus::Completed,
                    detail: None,
                    exit_code: None,
                    result: None,
                })
            },
        })
    })
}

/// Codex shell1/shell2 cross-preset finding: a controller and an
/// `{ owners: 'scope' }` subscription serve exactly the owners their
/// registering context's scope covers; an unscoped context serves all.
#[tokio::test]
async fn controllers_and_subscriptions_are_scoped_to_their_receiver() {
    let h = host_with(None);
    let a = h.agent("agent-a").await;
    let b = h.agent("agent-b").await;
    let jobs = h.ctx.get::<super::jobs::JobsService>("jobs").unwrap();
    let scoped_b = scoped_context(&h.ctx, &b.id());
    let seen_by_b: Arc<std::sync::Mutex<Vec<String>>> = Arc::default();
    let seen_globally: Arc<std::sync::Mutex<Vec<String>>> = Arc::default();
    let record = |seen: &Arc<std::sync::Mutex<Vec<String>>>| {
        let seen = seen.clone();
        move |event: &crate::local_jobs::JobEvent| {
            let event = serde_json::to_value(event).unwrap();
            if event["type"] == "settled" {
                seen.lock().unwrap().push(event["job"]["owner"].as_str().unwrap_or_default().to_owned());
            }
        }
    };
    let _b_events = jobs.subscribe(&scoped_b, record(&seen_by_b)).unwrap();
    let _all_events = jobs.subscribe(&h.ctx, record(&seen_globally)).unwrap();

    let controller_b = jobs.attach_controller(&scoped_b);
    let refused = quick_job(&jobs, &a.id()).err().expect("no controller serves agent-a");
    assert_eq!(refused.info.map(|(_, code)| code), Some("JOB_CONTROLLER_UNAVAILABLE".to_owned()));
    let job_b = quick_job(&jobs, &b.id()).unwrap();

    let controller_a = jobs.attach_controller(&scoped_context(&h.ctx, &a.id()));
    let job_a = quick_job(&jobs, &a.id()).unwrap();
    for (job, owner) in [(&job_a, &a), (&job_b, &b)] {
        jobs.wait(job, 5_000.0, Some(&owner.id()), None).await.unwrap();
    }
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(*seen_by_b.lock().unwrap(), ["agent-b"], "agent-a's settlement stays out of agent-b's scope");
    let mut all = seen_globally.lock().unwrap().clone();
    all.sort();
    assert_eq!(all, ["agent-a", "agent-b"]);
    drop((controller_a, controller_b));
}

/// Codex shell3–shell6 preset ancestry: a preset mount (a receiver that
/// names no agent) is the scope parent of the agents composed under it
/// (`bindScopeParent`): its controller admits their jobs and its
/// `{ owners: 'scope' }` subscription observes them, while an agent created
/// elsewhere, and another preset's controller, stay outside that chain.
#[tokio::test]
async fn a_preset_mount_serves_the_agents_composed_under_it() {
    use crate::plugin_host::registries::agents::{AgentMeta, AgentOptions, CreateAgentOptions};
    let h = host_with(None);
    let preset = scoped_context(&h.ctx, "preset-one");
    let other_preset = scoped_context(&h.ctx, "preset-two");
    let jobs = h.ctx.get::<super::jobs::JobsService>("jobs").unwrap();
    let seen_by_preset: Arc<std::sync::Mutex<Vec<String>>> = Arc::default();
    let _preset_events = {
        let seen = seen_by_preset.clone();
        jobs.subscribe(&preset, move |event: &crate::local_jobs::JobEvent| {
            let event = serde_json::to_value(event).unwrap();
            if event["type"] == "settled" {
                seen.lock().unwrap().push(event["job"]["owner"].as_str().unwrap_or_default().to_owned());
            }
        })
        .unwrap()
    };
    let other_controller = jobs.attach_controller(&other_preset);
    let cwd = dunce::canonicalize(h.dir.path()).unwrap().to_string_lossy().into_owned();
    let agents = h.ctx.get::<Agents>("agents").unwrap();
    let composed: AgentRef = agents
        .create_with(
            &preset,
            CreateAgentOptions {
                session_id: "agent-composed".into(),
                meta: AgentMeta {
                    cwd: Some(cwd),
                    agent_preset: Some("preset-one".into()),
                    ..AgentMeta::default()
                },
                agent_options: AgentOptions {
                    provider: Some("mock".into()),
                    model: Some("mock".into()),
                    ..AgentOptions::default()
                },
                ..CreateAgentOptions::default()
            },
        )
        .await
        .unwrap();
    let outside = h.agent("agent-outside").await;

    let refused = quick_job(&jobs, &composed.id()).err().expect("another preset's controller does not serve it");
    assert_eq!(refused.info.map(|(_, code)| code), Some("JOB_CONTROLLER_UNAVAILABLE".to_owned()));
    let controller = jobs.attach_controller(&preset);
    let served = quick_job(&jobs, &composed.id()).expect("the preset's controller serves its agent");
    let refused = quick_job(&jobs, &outside.id()).err().expect("an agent outside the preset is not served");
    assert_eq!(refused.info.map(|(_, code)| code), Some("JOB_CONTROLLER_UNAVAILABLE".to_owned()));
    let global = jobs.attach_controller(&h.ctx);
    let elsewhere = quick_job(&jobs, &outside.id()).unwrap();
    for (job, owner) in [(&served, &composed), (&elsewhere, &outside)] {
        jobs.wait(job, 5_000.0, Some(&owner.id()), None).await.unwrap();
    }
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(*seen_by_preset.lock().unwrap(), ["agent-composed"], "the preset observes only its own agents");
    drop((controller, other_controller, global));
}

/// Codex shell1/shell2 agent-disposal finding: disposing one agent awaits
/// cancelling and dropping its jobs (an effect on the agent's own scope)
/// before its Session writer closes; the terminal job record is logged.
#[tokio::test]
async fn disposing_an_agent_awaits_its_job_teardown_before_the_writer_closes() {
    let h = host(json!({}));
    let agent = h.agent("s-mounted-teardown").await;
    let other = h.agent("s-mounted-bystander").await;
    let started = h
        .call(&agent, "bash", json!({"description": "d", "command": "sleep 30", "run_in_background": true}))
        .await;
    let id = started.text.strip_prefix("started background job ").unwrap().to_owned();
    let kept = h
        .call(&other, "bash", json!({"description": "d", "command": "sleep 30", "run_in_background": true}))
        .await;
    let kept = kept.text.strip_prefix("started background job ").unwrap().to_owned();
    let live = h.live(&agent);
    let jobs = h.ctx.get::<super::jobs::JobsService>("jobs").unwrap();
    let agents = h.ctx.get::<Agents>("agents").unwrap();
    tokio::time::timeout(Duration::from_secs(10), agents.dispose(&agent.id())).await.unwrap().unwrap();
    // Awaited, not detached: the record is gone the moment disposal returns.
    assert!(jobs.list(None).iter().all(|job| job["id"] != id.as_str()), "the agent's job was dropped");
    assert_eq!(jobs.get(&kept, Some(&other.id())).unwrap()["status"], "running", "another agent's job is untouched");
    drop(live);
    // The writer is closed now; the stored Session file holds what it committed.
    let terminal = stored_lines(h.dir.path())
        .iter()
        .any(|line| line.contains(&id) && line.contains("\"killed\""));
    assert!(terminal, "the terminal record was appended before the writer closed");
    h.call(&other, "job_kill", json!({"job_id": kept})).await;
}

/// Codex shell3 finding 5: an agent's first owner registration can race the
/// unload of that agent's scope (the host checks activity and appends the
/// effect as two steps). A registration whose scope unloaded around it is
/// refused, so no job is admitted past the agent's teardown.
#[tokio::test]
async fn a_first_registration_racing_scope_unload_admits_no_job() {
    let h = host(json!({}));
    let agent = h.agent("s-mounted-race").await;
    let live = h.live(&agent);
    let scope = crate::plugin_host::registries::AgentHandle::context(live.as_ref());
    super::jobs::owner_hooks::on_cleanup_registered(&agent.id(), Box::new(move || scope.fiber().stop(&scope)));
    let jobs = h.ctx.get::<super::jobs::JobsService>("jobs").unwrap();
    let admitted = quick_job(&jobs, &agent.id());
    assert!(admitted.is_err(), "a job was admitted for an agent whose scope unloaded: {admitted:?}");
    assert!(jobs.list(None).is_empty(), "no job record was left behind");
}

/// Spine ask 4: a failed call records its harness identity on `tool/result`
/// (`error: { name, code }`) beside the `Error: ...` content.
#[tokio::test]
async fn a_failed_call_records_its_error_identity() {
    let h = host(json!({}));
    let agent = h.agent("s-mounted-error").await;
    let failed = h
        .call(&agent, "bash", json!({"description": "d", "command": "true", "workdir": "/nonexistent-dsh/missing"}))
        .await;
    assert!(failed.is_error, "{}", failed.text);
    let result = h
        .live(&agent)
        .session()
        .logical_events()
        .unwrap()
        .iter()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .filter(|event| event["type"] == "tool/result")
        .last()
        .unwrap();
    assert_eq!(result["data"]["error"], json!({"name": "SubprocessError", "code": "SUBPROCESS_SPAWN_NOT_FOUND"}));
}

/// `finalizeJobContent` at final rendering (spine ask 5): the producer's
/// output limit, seen at `tools/pre-execute`, bounds every settled result of
/// the job tools, including one a policy decided before dispatch.
#[tokio::test]
async fn the_producer_limit_bounds_results_decided_before_dispatch() {
    use crate::plugin_host::registries::tools::{PreToolDecision, ToolExecution, ToolsPreExecute};
    use crate::local_jobs::{Hooks, JobRequest, Outcome, TerminalStatus};
    let h = host(json!({}));
    let agent = h.agent("s-mounted-limit").await;
    let jobs = h.ctx.get::<super::jobs::JobsService>("jobs").unwrap();
    let request = JobRequest {
        kind: super::jobs::wire("bash"),
        label: super::jobs::wire("limited"),
        owner: Some(super::jobs::wire(&agent.id())),
        tool_call: None,
        output_limit_bytes: Some(48),
    };
    let id = jobs
        .start(request, vec![], |_producer| {
            Ok(Hooks {
                cancel: Arc::new(|_reason| Ok(())),
                done: async {
                    Ok(Outcome { status: TerminalStatus::Completed, detail: None, exit_code: None, result: None })
                },
            })
        })
        .unwrap();
    jobs.wait(&id, 5_000.0, Some(&agent.id()), None).await.unwrap();
    let _deny = h
        .ctx
        .on::<ToolsPreExecute>(Arc::new(|exec: Arc<ToolExecution>, next| {
            Box::pin(async move {
                if exec.name == "job_kill" {
                    return Ok(PreToolDecision::Deny { reason: "policy says no ".repeat(20), info: None });
                }
                next().await
            })
        }))
        .unwrap();
    let denied = h.call(&agent, "job_kill", json!({"job_id": id})).await;
    assert!(denied.is_error, "{}", denied.text);
    assert!(denied.text.len() <= 48 && denied.text.ends_with("\n[result truncated]"), "{:?}", denied.text);
}

/// Every line of every stored (uncompressed) Session file under `dir`.
fn stored_lines(dir: &std::path::Path) -> Vec<String> {
    let mut lines = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in std::fs::read_dir(&next).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if let Ok(text) = std::fs::read_to_string(&path) {
                lines.extend(text.lines().map(str::to_owned));
            }
        }
    }
    lines
}
