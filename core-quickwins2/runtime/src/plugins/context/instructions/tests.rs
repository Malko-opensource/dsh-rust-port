//! Cases of agent-instructions/tests/agent-instructions.spec.ts. Rendering and
//! discovery outcomes were recorded from the original (node/render-record.mjs,
//! node/files-record.mjs in the check crate).
use super::files::{find_project_root, load_baseline_instruction_set, ResolvedConfig};
use super::render::*;
use super::state::NAME;
use crate::plugin_host::registries::agents::{pre_step_chain, AgentPreStep, PreStep, PreStepDecision};
use crate::plugin_host::registries::{never, AgentRef};
use crate::plugin_host::{Context, FiberState, Plugin};
use crate::plugins::context::testkit::*;
use crate::plugins::fs::service::FsService;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

fn rendered_json() -> Value {
    serde_json::from_str(include_str!("../testdata/instructions-render.json")).unwrap()
}

fn files_of(list: &Value) -> Vec<LoadedInstructionFile> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|f| LoadedInstructionFile::new(f[0].as_str().unwrap(), f[1].as_str().unwrap(), f[2].as_str().unwrap()))
        .collect()
}

fn budget(value: &Value) -> f64 {
    match value {
        Value::String(s) if s == "NaN" => f64::NAN,
        Value::String(s) if s == "Infinity" => f64::INFINITY,
        other => other.as_f64().unwrap(),
    }
}

#[test]
fn baseline_rendering_matches_the_recorded_original_at_every_budget() {
    let data = rendered_json();
    let sets = &data["inputs"]["sets"];
    let mut checked = 0;
    for case in data["baselines"].as_array().unwrap() {
        let files = files_of(&sets[case["set"].as_str().unwrap()]);
        let max = budget(&case["maxBytes"]);
        let (rendered, included) = render_agent_instruction_set(&files, max, case["replace"] == true);
        let label = format!("{} @ {} replace={}", case["set"], case["maxBytes"], case["replace"]);
        assert_eq!(rendered.text, case["text"].as_str().unwrap(), "{label}");
        let omitted: Vec<&str> = rendered.omitted.iter().map(|f| f.display_path.as_str()).collect();
        assert_eq!(json!(omitted), case["omitted"], "{label}");
        let truncated: Vec<Value> = rendered
            .truncated
            .iter()
            .map(|t| json!({"displayPath": t.display_path, "originalBytes": t.original_bytes, "includedBytes": t.included_bytes}))
            .collect();
        assert_eq!(json!(truncated), case["truncated"], "{label}");
        let included: Vec<Value> = included.iter().map(|f| json!([f.display_path, f.content])).collect();
        assert_eq!(json!(included), case["included"], "{label}");
        if !is_disabled_budget(max) && files.len() > 0 {
            assert!(rendered.text.len() as f64 <= 2.0 * max, "{label}");
        }
        checked += 1;
    }
    assert_eq!(checked, 1002);
}

#[test]
fn change_rendering_matches_the_recorded_original_at_every_budget() {
    let data = rendered_json();
    let mut checked = 0;
    for case in data["changes"].as_array().unwrap() {
        let items: Vec<ChangeRenderItem> = data["inputs"]["changeSets"][case["set"].as_str().unwrap()]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| ChangeRenderItem {
                change: AgentInstructionChange::from_json(&item[0]).unwrap(),
                file: LoadedInstructionFile::new(item[1].as_str().unwrap(), item[2].as_str().unwrap(), item[3].as_str().unwrap()),
            })
            .collect();
        let (text, changes) = render_instruction_changes(&items, budget(&case["maxBytes"]));
        let label = format!("{} @ {}", case["set"], case["maxBytes"]);
        assert_eq!(text, case["text"].as_str().unwrap(), "{label}");
        let changes: Vec<Value> = changes.iter().map(AgentInstructionChange::to_json).collect();
        assert_eq!(json!(changes), case["changes"], "{label}");
        checked += 1;
    }
    assert_eq!(checked, 350);
}

#[test]
fn scope_keys_and_escapes_match_the_original() {
    let data = rendered_json();
    for row in data["scopes"].as_array().unwrap() {
        let path = row[0].as_str().unwrap();
        assert_eq!(scope_for_display_path(path), row[1].as_str().unwrap(), "{path}");
        assert_eq!(instruction_scope_key(path), row[2].as_str().unwrap(), "{path}");
    }
    for row in data["escapes"].as_array().unwrap() {
        let (input, recorded) = (row[0].as_str().unwrap(), row[1].as_str().unwrap());
        // Recorded on POSIX; the escape prefix is `.${sep}`, so Windows writes `.\`.
        let expected = match recorded.strip_prefix("./") {
            Some(rest) if cfg!(windows) && rest == input => format!(".\\{input}"),
            _ => recorded.to_owned(),
        };
        assert_eq!(escape_project_display_path(input), expected);
    }
    assert_eq!(decode_scope_key(&candidate_scope_key("pkg", "AGENTS.md")), ("pkg".into(), "AGENTS.md".into()));
}

#[test]
fn renders_familiar_system_reminder_instructions() {
    let rendered = render_agent_instructions(
        &[
            LoadedInstructionFile::new("/repo/AGENTS.md", "AGENTS.md", "root rules"),
            LoadedInstructionFile::new("/repo/pkg/CLAUDE.md", "pkg/CLAUDE.md", "package rules"),
        ],
        65536.0,
        false,
    );
    assert_eq!(
        rendered.text,
        "<system-reminder>\nThe following workspace instructions may be relevant to your work. Use them as guidance when applicable. More specific instructions take precedence over broader ones. They do not override system, developer, or direct user instructions.\n\nInstructions from: AGENTS.md\n\nroot rules\n\nInstructions from: pkg/CLAUDE.md\n\npackage rules\n</system-reminder>"
    );
}

// --- discovery (recorded) ---

/// Lays out a recorded fixture tree; `false` when a symlink could not be
/// created (Windows without the symlink privilege), so the case is skipped.
fn build(root: &Path, tree: &serde_json::Map<String, Value>) -> bool {
    let _ = std::fs::remove_dir_all(root);
    let mut linked = true;
    for (rel, value) in tree {
        let path = root.join(rel);
        match value {
            Value::Null => std::fs::create_dir_all(&path).unwrap(),
            Value::String(text) => {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, text).unwrap();
            }
            Value::Object(spec) => {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                if let Some(target) = spec.get("symlink") {
                    linked &= crate::plugins::context::testkit::link_file(Path::new(target.as_str().unwrap()), &path);
                } else {
                    let bytes: Vec<u8> = spec["bytes"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect();
                    std::fs::write(&path, bytes).unwrap();
                }
            }
            _ => unreachable!(),
        }
    }
    linked
}

fn config_for(root: &Path, case: &Value) -> ResolvedConfig {
    let mut config = json!({"maxBytes": 65536});
    if let Some(extra) = case["config"].as_object() {
        for (k, v) in extra {
            config[k] = v.clone();
        }
    }
    let homes: Vec<String> = case["homes"]
        .as_array()
        .map(|h| h.iter().map(|v| v.as_str().unwrap().to_owned()).collect())
        .unwrap_or_else(|| vec!["home".into(), "agents".into()]);
    let env = HashMap::from([
        ("DSH_HOME".to_owned(), root.join(&homes[0]).to_string_lossy().into_owned()),
        ("DSH_AGENTS_HOME".to_owned(), root.join(&homes[1]).to_string_lossy().into_owned()),
    ]);
    ResolvedConfig::parse(&config, &env, "/nonexistent-os-home").unwrap()
}

#[cfg(unix)]
#[test]
fn baseline_discovery_matches_the_recorded_original() {
    let cases: Value = serde_json::from_str(include_str!("../testdata/instructions-files.json")).unwrap();
    // The fixtures were recorded with no project marker above them, and the
    // walk to the root goes past the fixture (noMarker): like the original's
    // spec (mkdtemp under os.tmpdir()), keep them out of any checkout.
    let scratch = tempfile::Builder::new().prefix("dsh-instr-").tempdir().unwrap();
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let root = scratch.path().join(name);
        if !build(&root, case["tree"].as_object().unwrap()) {
            continue;
        }
        let root_text = root.to_string_lossy().into_owned();
        let config = config_for(&root, case);
        let cwd = root.join(case["cwd"].as_str().unwrap()).to_string_lossy().into_owned();
        for provider in [false, true] {
            let local = crate::plugins::fs::local::LocalFileSystem::new(crate::plugins::fs::local::LocalConfig::parse(&json!({})).unwrap());
            let fs: Option<&dyn crate::plugins::fs::service::FileSystem> = if provider { Some(&local) } else { None };
            let label = format!("{name} provider={provider}");
            let found = find_project_root(&cwd, &config.project_root_markers, fs, None).unwrap();
            assert_eq!(&found[root_text.len() + 1..], case["root"].as_str().unwrap(), "{label}");
            let set = load_baseline_instruction_set(&config, &cwd, None, Some(case["replace"] == true), fs, None).unwrap();
            let Some(set) = set else {
                assert!(case["result"].is_null(), "{label}");
                continue;
            };
            if provider && name == "invalidUtf8" {
                // Recorded without a provider (lenient Node decoding). The original
                // fs-local `streamText` decodes with `fatal: true`, so through the
                // provider the invalid file is unreadable and left out.
                assert!(!set.rendered.text.contains("pkg/AGENTS.md"), "{label}");
                continue;
            }
            let expected = &case["result"];
            assert_eq!(set.rendered.text, expected["text"].as_str().unwrap(), "{label}");
            let names = |files: &[LoadedInstructionFile]| json!(files.iter().map(|f| f.display_path.clone()).collect::<Vec<_>>());
            assert_eq!(names(&set.included), expected["included"], "{label}");
            assert_eq!(names(&set.deduped), expected["deduped"], "{label}");
            let observed: Vec<Value> = set
                .observed
                .iter()
                .map(|f| json!([f.absolute_path[root_text.len() + 1..], f.display_path, f.content]))
                .collect();
            assert_eq!(json!(observed), expected["observed"], "{label}");
            if !set.observed.is_empty() {
                assert_eq!(set.observed.iter().all(|f| f.version.is_some()), provider, "{label}");
            }
        }
    }
}

#[test]
fn config_requires_max_bytes_and_resolves_homes() {
    // An absolute OS home on each platform (`path.win32.resolve` would give a
    // rooted `/u` the current drive).
    let (home, dsh, agents) = if cfg!(windows) { (r"C:\u", r"C:\u\.dsh", r"C:\u\.agents") } else { ("/u", "/u/.dsh", "/u/.agents") };
    let env = HashMap::new();
    assert_eq!(
        ResolvedConfig::parse(&json!({}), &env, home).unwrap_err(),
        "$.maxBytes expected number but got undefined"
    );
    let config = ResolvedConfig::parse(&json!({"maxBytes": 10}), &env, home).unwrap();
    assert_eq!((config.dsh_home.as_str(), config.agents_home.as_str()), (dsh, agents));
    let env = HashMap::from([("DSH_HOME".to_owned(), "~/.dsh".to_owned()), ("DSH_AGENTS_HOME".to_owned(), "  ".to_owned())]);
    let config = ResolvedConfig::parse(&json!({"maxBytes": 10}), &env, home).unwrap();
    assert_eq!((config.dsh_home.as_str(), config.agents_home.as_str()), (dsh, agents));
    assert!(ResolvedConfig::parse(&json!({"maxBytes": 10, "maxSourceBytes": 0}), &HashMap::new(), home).is_err());
}

// --- plugin (request injection) ---

struct Instructions {
    env: HashMap<String, String>,
}

impl Plugin for Instructions {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-agent-instructions"
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        super::mount(ctx, &config, &self.env, "/nonexistent-os-home").map(|_| ())
    }
}

struct Host {
    ctx: Context,
    fiber: Arc<crate::plugin_host::Fiber>,
    repo: std::path::PathBuf,
    _dir: tempfile::TempDir,
}

fn host(config: Value, with_fs: bool) -> Host {
    let dir = scratch("instr-host-");
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let ctx = root_at(dir.path(), HashMap::new());
    if with_fs {
        let local = crate::plugins::fs::local::LocalFileSystem::new(crate::plugins::fs::local::LocalConfig::parse(&json!({})).unwrap());
        ctx.provide("fs", Arc::new(FsService(Arc::new(local))), None).unwrap();
    }
    let env = HashMap::from([
        ("DSH_HOME".to_owned(), dir.path().join("home").to_string_lossy().into_owned()),
        ("DSH_AGENTS_HOME".to_owned(), dir.path().join("agents").to_string_lossy().into_owned()),
    ]);
    let fiber = mount(&ctx, Arc::new(Instructions { env }), config);
    Host { ctx, fiber, repo, _dir: dir }
}

fn prompt(text: &str) -> Value {
    crate::plugins::agentflow::user_message(vec![json!({"type": "text", "text": text})], json!({"kind": "user"}))
}

/// One pre-step over `claimed`, whose inner decision enters them (or rejects).
async fn step(ctx: &Context, agent: &Arc<TestAgent>, step: u64, claimed: Vec<Value>, reject: bool) -> Result<PreStepDecision, String> {
    let handle: AgentRef = agent.clone();
    let input = Arc::new(PreStep {
        agent: handle,
        turn: 1,
        step,
        messages: claimed.clone(),
        provider: "mock".into(),
        model: "mock".into(),
        signal: never(),
        starts_request_series: Default::default(),
    });
    let decision = pre_step_chain(
        ctx.listeners::<AgentPreStep>(),
        input,
        Box::new(move || {
            Box::pin(async move {
                Ok(if reject { PreStepDecision::Reject } else { PreStepDecision::Enter { messages: claimed } })
            })
        }),
    )
    .await?;
    if let PreStepDecision::Enter { messages } = &decision {
        for message in messages {
            agent.push("user/message", message.clone());
        }
    }
    Ok(decision)
}

fn instruction_events(agent: &TestAgent) -> Vec<Value> {
    agent
        .snapshot()
        .iter()
        .filter(|e| e["type"] == "user/message" && e["data"]["source"]["kind"] == NAME)
        .map(|e| e["data"].clone())
        .collect()
}

fn agent_in(_: &Host, cwd: &Path) -> Arc<TestAgent> {
    TestAgent::with("agent", &Clock::at(0.0), cwd.to_string_lossy().into_owned(), None)
}

#[tokio::test]
async fn enters_the_baseline_right_after_the_claimed_prompt() {
    let h = host(json!({"maxBytes": 65536}), true);
    assert_eq!(h.fiber.state(), FiberState::Active, "{:?}", h.fiber.error());
    std::fs::write(h.repo.join("AGENTS.md"), "repo rule").unwrap();
    let agent = agent_in(&h, &h.repo);
    let decision = step(&h.ctx, &agent, 1, vec![prompt("hello")], false).await.unwrap();
    let PreStepDecision::Enter { messages } = decision else { panic!("rejected") };
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0]["content"][0]["text"], "hello");
    let source = &messages[1]["source"];
    assert_eq!(source["kind"], NAME);
    assert_eq!(source["form"], "instructions");
    assert_eq!(source["baseline"], true);
    assert_eq!(source["changes"][0]["action"], "set");
    assert_eq!(source["changes"][0]["scope"], "\u{0}AGENTS.md".replace('\u{0}', ".\u{0}"));
    assert_eq!(source["changes"][0]["path"], "AGENTS.md");
    let text = messages[1]["content"][0]["text"].as_str().unwrap();
    assert!(text.starts_with("<system-reminder>") && text.contains("Instructions from: AGENTS.md\n\nrepo rule"));
    // A later step with the baseline visible adds nothing.
    let PreStepDecision::Enter { messages } = step(&h.ctx, &agent, 2, vec![], false).await.unwrap() else { panic!() };
    assert!(messages.is_empty());
    assert_eq!(instruction_events(&agent).len(), 1);
}

#[tokio::test]
async fn mounts_as_a_no_op_without_a_filesystem_provider_or_budget() {
    let h = host(json!({"maxBytes": 65536}), false);
    assert_eq!(h.fiber.state(), FiberState::Active);
    std::fs::write(h.repo.join("AGENTS.md"), "repo rule").unwrap();
    let agent = agent_in(&h, &h.repo);
    let PreStepDecision::Enter { messages } = step(&h.ctx, &agent, 1, vec![prompt("hi")], false).await.unwrap() else { panic!() };
    assert_eq!(messages.len(), 1);
    for max in [0, -1] {
        let h = host(json!({"maxBytes": max}), true);
        std::fs::write(h.repo.join("AGENTS.md"), "repo rule").unwrap();
        let agent = agent_in(&h, &h.repo);
        let PreStepDecision::Enter { messages } = step(&h.ctx, &agent, 1, vec![prompt("hi")], false).await.unwrap() else { panic!() };
        assert_eq!(messages.len(), 1);
    }
    let h = host(json!({}), true);
    assert_eq!(h.fiber.state(), FiberState::Failed);
}

#[tokio::test]
async fn leaves_the_request_unchanged_without_instruction_files() {
    let h = host(json!({"maxBytes": 65536}), true);
    let agent = agent_in(&h, &h.repo);
    let PreStepDecision::Enter { messages } = step(&h.ctx, &agent, 1, vec![prompt("hi")], false).await.unwrap() else { panic!() };
    assert_eq!(messages.len(), 1);
}

#[tokio::test]
async fn replaces_a_changed_baseline_file_and_removes_a_deleted_one() {
    let h = host(json!({"maxBytes": 65536}), true);
    std::fs::write(h.repo.join("AGENTS.md"), "first rule").unwrap();
    std::fs::write(h.repo.join("CLAUDE.md"), "claude rule").unwrap();
    let agent = agent_in(&h, &h.repo);
    step(&h.ctx, &agent, 1, vec![prompt("one")], false).await.unwrap();
    std::fs::write(h.repo.join("AGENTS.md"), "second rule, longer").unwrap();
    std::fs::remove_file(h.repo.join("CLAUDE.md")).unwrap();
    let PreStepDecision::Enter { messages } = step(&h.ctx, &agent, 2, vec![], false).await.unwrap() else { panic!() };
    assert_eq!(messages.len(), 1);
    let text = messages[0]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("Updated instructions from: AGENTS.md"), "{text}");
    assert!(text.contains("second rule, longer"));
    assert!(text.contains("Instructions removed: CLAUDE.md"));
    let actions: Vec<&str> = messages[0]["source"]["changes"].as_array().unwrap().iter().map(|c| c["action"].as_str().unwrap()).collect();
    assert_eq!(actions, ["replace", "remove"]);
    assert!(messages[0]["source"].get("baseline").is_none());
    // Settled: nothing more.
    let PreStepDecision::Enter { messages } = step(&h.ctx, &agent, 3, vec![], false).await.unwrap() else { panic!() };
    assert!(messages.is_empty());
}

#[tokio::test]
async fn retains_a_visible_baseline_across_a_resume_and_supersedes_an_incompatible_one() {
    let h = host(json!({"maxBytes": 65536}), true);
    std::fs::write(h.repo.join("AGENTS.md"), "repo rule").unwrap();
    let agent = agent_in(&h, &h.repo);
    step(&h.ctx, &agent, 1, vec![prompt("one")], false).await.unwrap();
    // A resumed session (a fresh plugin instance) sees the same baseline.
    let resumed = host(json!({"maxBytes": 65536}), true);
    let events = agent.snapshot();
    let copy = TestAgent::with("agent", &Clock::at(0.0), h.repo.to_string_lossy().into_owned(), None);
    *copy.events.lock().unwrap() = events;
    let PreStepDecision::Enter { messages } = step(&resumed.ctx, &copy, 1, vec![prompt("two")], false).await.unwrap() else { panic!() };
    assert_eq!(messages.len(), 1, "{messages:?}");
    // A different budget is a different identity: a replacement baseline.
    let other = host(json!({"maxBytes": 4096}), true);
    let PreStepDecision::Enter { messages } = step(&other.ctx, &copy, 1, vec![prompt("three")], false).await.unwrap() else { panic!() };
    assert_eq!(messages.len(), 2);
    let text = messages[1]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("This complete workspace instruction baseline replaces all earlier workspace instruction baselines."));
    assert_eq!(messages[1]["source"]["baseline"], true);
}

#[tokio::test]
async fn queues_nothing_when_the_step_is_rejected() {
    // `syncInbox` is not ported (spine ask 39): nothing enters the inbox, and
    // the next entering step carries the baseline itself.
    let h = host(json!({"maxBytes": 65536}), true);
    std::fs::write(h.repo.join("AGENTS.md"), "repo rule").unwrap();
    let agent = agent_in(&h, &h.repo);
    assert!(matches!(step(&h.ctx, &agent, 1, vec![prompt("one")], true).await.unwrap(), PreStepDecision::Reject));
    assert!(agent.injected.lock().unwrap().is_empty());
    let PreStepDecision::Enter { messages } = step(&h.ctx, &agent, 1, vec![prompt("one")], false).await.unwrap() else { panic!() };
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[1]["source"]["baseline"], true);
}

#[tokio::test]
async fn keeps_session_cwds_isolated_and_cleans_up_on_dispose() {
    let h = host(json!({"maxBytes": 65536}), true);
    std::fs::create_dir_all(h.repo.join("a")).unwrap();
    std::fs::create_dir_all(h.repo.join("b")).unwrap();
    std::fs::write(h.repo.join("a/AGENTS.md"), "a rule").unwrap();
    std::fs::write(h.repo.join("b/AGENTS.md"), "b rule").unwrap();
    let a = TestAgent::with("a", &Clock::at(0.0), h.repo.join("a").to_string_lossy().into_owned(), None);
    let b = TestAgent::with("b", &Clock::at(0.0), h.repo.join("b").to_string_lossy().into_owned(), None);
    let PreStepDecision::Enter { messages } = step(&h.ctx, &a, 1, vec![prompt("a")], false).await.unwrap() else { panic!() };
    assert!(messages[1]["content"][0]["text"].as_str().unwrap().contains("a rule"));
    let PreStepDecision::Enter { messages } = step(&h.ctx, &b, 1, vec![prompt("b")], false).await.unwrap() else { panic!() };
    let text = messages[1]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("b rule") && !text.contains("a rule"));
    h.fiber.stop(&h.ctx);
    let c = TestAgent::with("c", &Clock::at(0.0), h.repo.join("a").to_string_lossy().into_owned(), None);
    let PreStepDecision::Enter { messages } = step(&h.ctx, &c, 1, vec![prompt("c")], false).await.unwrap() else { panic!() };
    assert_eq!(messages.len(), 1);
}

// ctx1: per-agent caches are dropped when the agent leaves (`agent/disposed`).
#[tokio::test]
async fn forgets_an_agent_on_dispose() {
    let dir = scratch("instr-forget-");
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::write(repo.join("AGENTS.md"), "a rule").unwrap();
    let ctx = root_at(dir.path(), HashMap::new());
    let local = crate::plugins::fs::local::LocalFileSystem::new(crate::plugins::fs::local::LocalConfig::parse(&json!({})).unwrap());
    ctx.provide("fs", Arc::new(FsService(Arc::new(local))), None).unwrap();
    let env = HashMap::from([
        ("DSH_HOME".to_owned(), dir.path().join("home").to_string_lossy().into_owned()),
        ("DSH_AGENTS_HOME".to_owned(), dir.path().join("agents").to_string_lossy().into_owned()),
    ]);
    let plugin = super::mount(&ctx, &json!({"maxBytes": 65536}), &env, "/nonexistent-os-home").unwrap();
    let a = TestAgent::with("a", &Clock::at(0.0), repo.to_string_lossy().into_owned(), None);
    let b = TestAgent::with("b", &Clock::at(0.0), repo.to_string_lossy().into_owned(), None);
    step(&ctx, &a, 1, vec![prompt("a")], false).await.unwrap();
    step(&ctx, &b, 1, vec![prompt("b")], false).await.unwrap();
    assert_eq!(plugin.tracked(), ["a", "b"]);
    let gone: crate::plugin_host::registries::AgentRef = a.clone();
    for listener in ctx.listeners::<crate::plugin_host::registries::agents::AgentDisposed>() {
        listener(&gone);
    }
    assert_eq!(plugin.tracked(), ["b"]);
}
