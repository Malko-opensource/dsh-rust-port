//! Cases of packages/skill/{skill,skill-filesystem,tool-skill}/tests.
use super::filesystem::{self, parse_skill_text};
use super::registry::*;
use super::tool::{self, catalog_description, catalog_message, catalog_update, invoked_skill_names, ToolSkillConfig};
use crate::plugin_host::registries::agents::{pre_step_chain, AgentPreStep, PreStep, PreStepDecision};
use crate::plugin_host::registries::{never, AgentRef};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::context::testkit::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

fn summary(name: &str, provider: &str, source: &str) -> SkillSummary {
    SkillSummary {
        path: None,
        name: name.into(),
        description: format!("{name} description"),
        when_to_use: None,
        invocation: Invocation::default(),
        source: source.into(),
        provider: provider.into(),
        resource_base: None,
    }
}

struct Stub {
    name: String,
    candidates: Mutex<Vec<SkillCandidate>>,
    complete: bool,
    fail: bool,
    rename: bool,
}

impl SkillProvider for Stub {
    fn name(&self) -> String {
        self.name.clone()
    }
    fn list<'a>(&'a self, _: &'a LookupOptions) -> BoxFuture<'a, Result<Observation, String>> {
        Box::pin(async move {
            if self.fail {
                return Err("offline".into());
            }
            Ok(Observation { candidates: self.candidates.lock().unwrap().clone(), complete: self.complete })
        })
    }
    fn get<'a>(&'a self, candidate: &'a SkillCandidate, _: &'a LookupOptions) -> BoxFuture<'a, Result<Option<SkillDefinition>, String>> {
        Box::pin(async move {
            let mut summary = candidate.summary.clone();
            if self.rename {
                summary.name = "other-name".into();
            }
            Ok(Some(SkillDefinition { content: format!("body of {}", candidate.summary.name), summary, metadata: None }))
        })
    }
}

fn stub(name: &str, skills: &[(&str, f64)]) -> Arc<Stub> {
    Arc::new(Stub {
        name: name.into(),
        candidates: Mutex::new(
            skills
                .iter()
                .map(|(skill, rank)| SkillCandidate { summary: summary(skill, name, "custom"), rank: *rank, locator: json!(skill), metadata: None })
                .collect(),
        ),
        complete: true,
        fail: false,
        rename: false,
    })
}

fn host() -> (Context, Arc<SkillRegistry>, tempfile::TempDir) {
    let dir = scratch("skill-");
    let ctx = root_at(dir.path(), HashMap::new());
    apply(&ctx, json!({})).unwrap();
    let registry = skills(&ctx).unwrap();
    (ctx, registry, dir)
}

fn provide(ctx: &Context, registry: &Arc<SkillRegistry>, provider: Arc<Stub>) -> Result<crate::plugin_host::Effect, String> {
    registry.register_provider(ctx, move |_| Ok(provider as Arc<dyn SkillProvider>))
}

fn runtime(name: &str) -> SkillDefinition {
    SkillDefinition { summary: summary(name, "runtime", "runtime"), content: format!("runtime {name}"), metadata: None }
}

#[tokio::test]
async fn merges_providers_by_rank_then_registration_order() {
    let (ctx, registry, _dir) = host();
    provide(&ctx, &registry, stub("first", &[("alpha", 600.0), ("beta", 100.0)])).unwrap();
    provide(&ctx, &registry, stub("second", &[("alpha", 100.0), ("beta", 100.0), ("gamma", 300.0)])).unwrap();
    registry.register(&ctx, runtime("gamma")).unwrap();
    let listed = registry.list(&LookupOptions::default()).await.unwrap();
    let view: Vec<(String, String)> = listed.iter().map(|s| (s.name.clone(), s.provider.clone())).collect();
    assert_eq!(
        view,
        [("alpha", "second"), ("beta", "first"), ("gamma", "runtime")].map(|(a, b)| (a.to_owned(), b.to_owned()))
    );
    let loaded = registry.get("alpha", &LookupOptions::default()).await.unwrap().unwrap();
    assert_eq!(loaded.content, "body of alpha");
    assert_eq!(registry.get("gamma", &LookupOptions::default()).await.unwrap().unwrap().content, "runtime gamma");
    assert_eq!(registry.get("Not A Name", &LookupOptions::default()).await.unwrap(), None);
    assert_eq!(registry.get("missing", &LookupOptions::default()).await.unwrap(), None);
}

#[tokio::test]
async fn rejects_reserved_and_duplicate_providers_and_ignores_duplicate_runtime_skills() {
    let (ctx, registry, _dir) = host();
    assert_eq!(provide(&ctx, &registry, stub("runtime", &[])).err().unwrap(), "\"runtime\" is reserved for runtime skill registrations");
    provide(&ctx, &registry, stub("dup", &[])).unwrap();
    assert_eq!(provide(&ctx, &registry, stub("dup", &[])).err().unwrap(), "a skill provider named \"dup\" is already registered");
    assert!(registry.register(&ctx, runtime("solo")).unwrap().is_some());
    assert!(registry.register(&ctx, runtime("solo")).unwrap().is_none());
    assert_eq!(registry.register(&ctx, runtime("Bad")).err().unwrap(), "invalid skill name \"Bad\"");
}

#[tokio::test]
async fn reports_incomplete_and_failing_providers_without_caching_them() {
    let (ctx, registry, _dir) = host();
    let partial = Arc::new(Stub { complete: false, ..Arc::try_unwrap(stub("partial", &[("one", 100.0)])).ok().unwrap() });
    provide(&ctx, &registry, partial).unwrap();
    let failing = Arc::new(Stub { fail: true, ..Arc::try_unwrap(stub("failing", &[])).ok().unwrap() });
    provide(&ctx, &registry, failing).unwrap();
    let snapshot = registry.snapshot(&LookupOptions::default()).await.unwrap();
    assert!(!snapshot.complete);
    assert_eq!(snapshot.skills.len(), 1);
}

#[tokio::test]
async fn invalidates_on_registration_changes_and_drops_a_renamed_definition() {
    let (ctx, registry, _dir) = host();
    let changes = Arc::new(Mutex::new(0));
    let seen = changes.clone();
    registry.on_change(&ctx, Arc::new(move || *seen.lock().unwrap() += 1)).unwrap();
    let effect = provide(&ctx, &registry, stub("one", &[("alpha", 100.0)])).unwrap();
    assert_eq!(registry.list(&LookupOptions::default()).await.unwrap().len(), 1);
    effect.dispose();
    assert_eq!(registry.list(&LookupOptions::default()).await.unwrap().len(), 0);
    assert_eq!(*changes.lock().unwrap(), 2);
    let renamed = Arc::new(Stub { rename: true, ..Arc::try_unwrap(stub("renamed", &[("alpha", 100.0)])).ok().unwrap() });
    provide(&ctx, &registry, renamed).unwrap();
    assert_eq!(registry.get("alpha", &LookupOptions::default()).await.unwrap(), None);
    let invalid = stub("invalid", &[]);
    invalid.candidates.lock().unwrap().push(SkillCandidate { summary: summary("x", "elsewhere", "custom"), rank: 1.0, locator: Value::Null, metadata: None });
    provide(&ctx, &registry, invalid).unwrap();
    assert_eq!(
        registry.list(&LookupOptions::default()).await.unwrap_err(),
        "skill provider \"invalid\" returned skill \"x\" for provider \"elsewhere\""
    );
}

#[test]
fn renders_skill_content_with_each_resource_base() {
    assert_eq!(
        render_skill_content("a\"b", "p<q", None, "body"),
        "<skill_content name=\"a&quot;b\">\n<skill_resources>\nResources for this skill are managed by provider \"p&lt;q\".\nLoad referenced resources only as needed.\n</skill_resources>\n\n<skill_instructions>\nbody\n</skill_instructions>\n</skill_content>"
    );
    let directory = render_skill_content("s", "fs", Some(&ResourceBase::Directory("/x/<y>".into())), "b");
    assert!(directory.contains("Base directory for this skill: /x/&lt;y&gt;\nResolve relative paths mentioned by this skill against the base directory before using them. Load referenced resources only as needed."));
    assert!(render_skill_content("s", "fs", Some(&ResourceBase::Url("https://u".into())), "b").contains("Base URL for this skill: https://u"));
    assert!(render_skill_content("s", "fs", Some(&ResourceBase::Opaque("blob".into())), "b").contains("Resources for this skill: blob"));
    assert!(is_skill_name("a-1") && !is_skill_name("a--b") && !is_skill_name("-a") && !is_skill_name("A"));
}

// --- skill-filesystem ---

fn skill_md(name: &str, extra: &str) -> String {
    format!("---\nname: {name}\ndescription: {name} skill\n{extra}---\n\n# {name}\n\nUse {name}.\n")
}

fn write(path: &std::path::Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn parses_front_matter_invocation_and_rejects_invalid_files() {
    let warnings = Mutex::new(Vec::new());
    let warn = |m: String| warnings.lock().unwrap().push(m);
    let parsed = parse_skill_text("/s/SKILL.md", &skill_md("demo", "user-invocable: no\nwhenToUse: often\nmetadata:\n  k: 1\n"), &warn).unwrap();
    assert_eq!((parsed.name.as_str(), parsed.content.as_str()), ("demo", "# demo\n\nUse demo."));
    assert_eq!(parsed.invocation, Invocation { model_invocable: true, user_invocable: false });
    assert_eq!(parsed.when_to_use.as_deref(), Some("often"));
    assert_eq!(parsed.metadata.unwrap()["k"], json!(1));
    let crlf = "---\r\nname: crlf\r\ndescription: d\r\n---\r\nbody";
    assert_eq!(parse_skill_text("/c", crlf, &warn).unwrap().content, "body");
    assert!(parse_skill_text("/x", "no front matter", &warn).is_none());
    assert!(parse_skill_text("/x", "---\nname: Bad Name\ndescription: d\n---\n", &warn).is_none());
    assert!(parse_skill_text("/x", "---\nname: x\n---\n", &warn).is_none());
    assert!(parse_skill_text("/x", &skill_md("x", "modelInvocable: false\n"), &warn).is_none());
    assert!(parse_skill_text("/x", &skill_md("x", "disable-model-invocation: maybe\n"), &warn).is_none());
    let model_off = parse_skill_text("/x", &skill_md("x", "disable-model-invocation: 1\n"), &warn).unwrap();
    assert!(!model_off.invocation.model_invocable);
    assert_eq!(
        *warnings.lock().unwrap(),
        [
            "skill file /x ignored: missing YAML frontmatter",
            "skill file /x ignored: invalid skill name \"Bad Name\"",
            "skill file /x ignored: frontmatter requires name and description",
            "skill file /x ignored: invalid invocation frontmatter: Error: frontmatter field \"modelInvocable\" is unsupported; use \"disable-model-invocation\"",
            "skill file /x ignored: invalid invocation frontmatter: TypeError: frontmatter field \"disable-model-invocation\" must be a boolean",
        ]
    );
}

#[tokio::test]
async fn discovers_project_custom_user_and_bundled_roots_by_rank() {
    let (ctx, registry, dir) = host();
    let root = dir.path();
    let project = root.join("project");
    std::fs::create_dir_all(project.join(".git")).unwrap();
    std::fs::create_dir_all(project.join("sub")).unwrap();
    write(&project.join(".dsh/skills/shared/SKILL.md"), &skill_md("shared", ""));
    write(&project.join(".agents/skills/shared/SKILL.md"), &skill_md("shared", "description-note: lower\n"));
    write(&project.join(".agents/skills/agents-only/SKILL.md"), &skill_md("agents-only", ""));
    write(&root.join("custom/loose.md"), &skill_md("loose", ""));
    write(&root.join("custom/notes.txt"), "ignored");
    write(&root.join("home/skills/.system/SKILL.md"), &skill_md("system", ""));
    write(&root.join("home/skills/user-skill/SKILL.md"), &skill_md("user-skill", ""));
    write(&root.join("agents/skills/user-skill/SKILL.md"), &skill_md("user-skill", ""));
    write(&root.join("bundled/packaged/SKILL.md"), &skill_md("packaged", ""));
    let env = HashMap::from([
        ("DSH_HOME".to_owned(), root.join("home").to_string_lossy().into_owned()),
        ("DSH_AGENTS_HOME".to_owned(), root.join("agents").to_string_lossy().into_owned()),
    ]);
    let config = json!({
        "customSkillDirs": [root.join("custom").to_string_lossy()],
        "bundledSkillDir": root.join("bundled").to_string_lossy(),
    });
    filesystem::mount(&ctx, &config, &env, "/nonexistent-os-home").unwrap();
    let options = LookupOptions { cwd: Some(project.join("sub").to_string_lossy().into_owned()), signal: None };
    let listed = registry.list(&options).await.unwrap();
    let view: Vec<(String, String)> = listed.iter().map(|s| (s.name.clone(), s.source.clone())).collect();
    assert_eq!(
        view,
        [("agents-only", "project-agents"), ("loose", "custom"), ("packaged", "bundled"), ("shared", "project-dsh"), ("user-skill", "user-dsh")]
            .map(|(a, b)| (a.to_owned(), b.to_owned()))
    );
    let loose = registry.get("loose", &options).await.unwrap().unwrap();
    assert_eq!(loose.summary.resource_base, Some(ResourceBase::Directory(root.join("custom").to_string_lossy().into_owned())));
    assert_eq!(loose.content, "# loose\n\nUse loose.");
    let shared = registry.get("shared", &options).await.unwrap().unwrap();
    assert_eq!(shared.summary.path.as_deref(), Some(dunce::canonicalize(project.join(".dsh/skills/shared/SKILL.md")).unwrap().to_str().unwrap()));
    // Without a cwd only custom, user and bundled roots apply.
    let names: Vec<String> = registry.list(&LookupOptions::default()).await.unwrap().into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["loose", "packaged", "user-skill"]);
}

#[tokio::test]
async fn skips_absent_roots_and_reads_through_the_fs_provider() {
    let (ctx, registry, dir) = host();
    let local = crate::plugins::fs::local::LocalFileSystem::new(crate::plugins::fs::local::LocalConfig::parse(&json!({})).unwrap());
    ctx.provide("fs", Arc::new(crate::plugins::fs::service::FsService(Arc::new(local))), None).unwrap();
    write(&dir.path().join("custom/one/SKILL.md"), &skill_md("one", ""));
    let config = json!({"includeDefaultRoots": false, "customSkillDirs": [dir.path().join("custom").to_string_lossy(), dir.path().join("missing").to_string_lossy()]});
    filesystem::mount(&ctx, &config, &HashMap::new(), "/nonexistent-os-home").unwrap();
    let snapshot = registry.snapshot(&LookupOptions::default()).await.unwrap();
    assert!(snapshot.complete);
    assert_eq!(snapshot.skills.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["one"]);
    assert_eq!(registry.get("one", &LookupOptions::default()).await.unwrap().unwrap().content, "# one\n\nUse one.");
}

// --- tool-skill ---

#[test]
fn renders_the_catalog_and_its_replacement() {
    let entries = vec![("alpha".to_owned(), "does <a>".to_owned())];
    let first = catalog_message(&entries, false);
    assert_eq!(first["source"], json!({"kind": "skill-catalog", "form": "catalog", "entries": [{"name": "alpha", "description": "does <a>"}]}));
    assert_eq!(
        first["content"][0]["text"],
        "<system-reminder>\nA skill is a reusable set of task-specific instructions. The following skills are available in this session:\n\n<available_skills>\n- `alpha`: does &lt;a&gt;\n</available_skills>\n\nIf the user names a skill, or the task clearly matches a skill's description, call the `skill` tool with the exact skill name before taking task actions. Load all applicable skills, then follow their full instructions. This catalog contains summaries only; do not infer or follow a skill's instructions until it has been loaded.\nA user may also invoke a skill directly; its <skill_content> block then appears in this conversation. Follow it, and do not call the `skill` tool again for that skill.\n</system-reminder>"
    );
    let update = catalog_update(&vec![], true);
    assert_eq!(update["source"], json!({"kind": "skill-catalog", "form": "catalog", "update": true, "entries": [], "incomplete": true}));
    assert!(update["content"][0]["text"].as_str().unwrap().contains("No skills could be confirmed in this discovery attempt. Do not use names from earlier skill catalogs."));
    assert_eq!(catalog_description("  a \n b\tc  ", 500), "a b c");
    assert_eq!(catalog_description("abcdefgh", 5), "ab...");
    assert_eq!(ToolSkillConfig::parse(&json!({"catalogDescriptionMaxLength": 2})).unwrap_err(), "tool-skill: catalogDescriptionMaxLength must be an integer greater than or equal to 3");
    assert_eq!(ToolSkillConfig::parse(&json!({"excludedSkills": ["Bad"]})).unwrap_err(), "invalid excluded skill name \"Bad\"");
}

#[test]
fn reads_slash_gestures_from_user_text_only() {
    let user = |text: &str| json!({"role": "user", "content": [{"type": "text", "text": text}], "source": {"kind": "user"}});
    let other = json!({"role": "user", "content": [{"type": "text", "text": "/hidden"}], "source": {"kind": "time-context"}});
    assert_eq!(
        invoked_skill_names(&[user("/alpha please and /beta-2 then /alpha"), user("path/x /Upper a/gamma /delta."), other]),
        ["alpha", "beta-2"]
    );
    // JavaScript `\s`: U+0085 is not whitespace, U+FEFF is (recorded with Node 26).
    for (text, expected) in [
        ("x\u{85}/alpha", vec![]),
        ("x\u{feff}/alpha", vec!["alpha"]),
        ("/alpha\u{85}", vec![]),
        ("/alpha\u{feff}", vec!["alpha"]),
        ("a\u{3000}/beta\u{2028}", vec!["beta"]),
    ] {
        assert_eq!(invoked_skill_names(&[user(text)]), expected, "{text:?}");
    }
}

async fn step(ctx: &Context, agent: &Arc<TestAgent>, claimed: Vec<Value>) -> Vec<Value> {
    let handle: AgentRef = agent.clone();
    let input = Arc::new(PreStep { agent: handle, turn: 1, step: 1, messages: claimed.clone(), provider: "m".into(), model: "m".into(), signal: never(), starts_request_series: Default::default() });
    let decision = pre_step_chain(ctx.listeners::<AgentPreStep>(), input, Box::new(move || Box::pin(async move { Ok(PreStepDecision::Enter { messages: claimed }) })))
        .await
        .unwrap();
    let PreStepDecision::Enter { messages } = decision else { panic!("rejected") };
    for message in &messages {
        agent.push("user/message", message.clone());
    }
    messages
}

#[tokio::test]
async fn publishes_the_catalog_once_updates_it_on_change_and_injects_invocations() {
    let (ctx, registry, _dir) = host();
    let tools = crate::plugin_host::registries::tools::Tools::new();
    ctx.provide("tools", tools.clone(), None).unwrap();
    tool::apply(&ctx, json!({"excludedSkills": ["hidden"]})).unwrap();
    let agent = TestAgent::new("agent", &Clock::at(0.0));
    // No skills and nothing published: no catalog.
    let prompt = crate::plugins::agentflow::user_message(vec![json!({"type": "text", "text": "hi"})], json!({"kind": "user"}));
    assert_eq!(step(&ctx, &agent, vec![prompt.clone()]).await.len(), 1);
    provide(&ctx, &registry, stub("one", &[("alpha", 100.0), ("hidden", 100.0)])).unwrap();
    let messages = step(&ctx, &agent, vec![]).await;
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["source"]["entries"], json!([{"name": "alpha", "description": "alpha description"}]));
    assert!(messages[0]["source"].get("update").is_none());
    // Unchanged and visible: nothing.
    assert!(step(&ctx, &agent, vec![]).await.is_empty());
    registry.register(&ctx, runtime("beta")).unwrap();
    let messages = step(&ctx, &agent, vec![]).await;
    assert_eq!(messages[0]["source"]["update"], true);
    // `/alpha` injects the rendered body after the claimed prompt.
    let invoke = crate::plugins::agentflow::user_message(vec![json!({"type": "text", "text": "/alpha now /hidden"})], json!({"kind": "user"}));
    let messages = step(&ctx, &agent, vec![invoke]).await;
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[1]["source"], json!({"kind": "skill-invocation", "name": "alpha", "form": "instructions"}));
    assert!(messages[1]["content"][0]["text"].as_str().unwrap().contains("<skill_instructions>\nbody of alpha\n</skill_instructions>"));
}

// ctx2 / ask 4: the `skill` tool returns `{ name, provider, resourceBase?,
// content }` as its value and the rendered text as its content.
#[tokio::test]
async fn the_skill_tool_returns_the_structured_skill() {
    let (ctx, registry, _dir) = host();
    provide(&ctx, &registry, stub("one", &[("alpha", 100.0)])).unwrap();
    let mut with_base = runtime("based");
    with_base.summary.resource_base = Some(ResourceBase::Url("https://example.test/skill".into()));
    registry.register(&ctx, with_base).unwrap();
    let agent = TestAgent::new("agent", &Clock::at(0.0));
    let handler = tool::handler(&ctx, &registry);
    let call = |name: &str| crate::plugin_host::registries::tools::ToolInvocation {
        agent: agent.clone(),
        turn: 1,
        step: 1,
        call_id: "call".into(),
        name: "skill".into(),
        arguments: json!({"name": name}),
        call_seq: 1,
        signal: never(),
    };
    let outcome = handler.execute(call("alpha")).await;
    assert!(!outcome.is_error);
    let value = outcome.value.unwrap();
    assert_eq!(value, json!({"name": "alpha", "provider": "one", "content": "body of alpha"}));
    assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), ["name", "provider", "content"]);
    assert!(outcome.content[0]["text"].as_str().unwrap().contains("body of alpha"));
    let value = handler.execute(call("based")).await.value.unwrap();
    assert_eq!(
        value,
        json!({"name": "based", "provider": "runtime", "resourceBase": {"kind": "url", "url": "https://example.test/skill"}, "content": "runtime based"})
    );
    assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), ["name", "provider", "resourceBase", "content"]);
    assert!(handler.execute(call("missing")).await.value.is_none());
}

#[tokio::test]
async fn reads_packaged_skills_in_the_virtual_namespace() {
    let (ctx, registry, _dir) = host();
    let root = format!("{}/packages/preset/agent-preset/skills", crate::plugins::PACKAGED_ROOT);
    let config = json!({"includeDefaultRoots": false, "customSkillDirs": [root.clone()]});
    filesystem::mount(&ctx, &config, &HashMap::new(), "/nonexistent-os-home").unwrap();
    let options = LookupOptions::default();
    let listed = registry.list(&options).await.unwrap();
    assert_eq!(listed.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["dsh-doc"]);
    let skill = registry.get("dsh-doc", &options).await.unwrap().unwrap();
    // The locator and resource base keep the `/` form on every host.
    assert_eq!(skill.summary.path.as_deref(), Some(format!("{root}/dsh-doc/SKILL.md").as_str()));
    assert_eq!(skill.summary.resource_base, Some(ResourceBase::Directory(format!("{root}/dsh-doc"))));
    assert!(!skill.content.is_empty() && !skill.content.starts_with("---"));
}

// --- skill-filesystem watcher (skill-filesystem.spec.ts, skill-filesystem-watcher.spec.ts) ---

mod watching {
    use super::*;
    use crate::plugins::fs::paths;
    use crate::plugins::fs::service::{observed, FsActor, FsObservation, FsTarget};
    use crate::plugins::skill::watch::{self, is_potential_skill_path, is_relevant_watch_event, Mode, WatchEvent};

    fn write_skill(root: &std::path::Path, name: &str, description: &str, body: &str) {
        let dir = root.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), format!("---\nname: {name}\ndescription: {description}\n---\n\n{body}\n")).unwrap();
    }

    fn write_flat_skill(root: &std::path::Path, name: &str, description: &str) {
        std::fs::create_dir_all(root).unwrap();
        std::fs::write(root.join(format!("{name}.md")), format!("---\nname: {name}\ndescription: {description}\n---\n\nFlat body.\n")).unwrap();
    }

    async fn names(registry: &Arc<SkillRegistry>, options: &LookupOptions) -> Vec<String> {
        registry.list(options).await.unwrap().into_iter().map(|s| s.name).collect()
    }

    /// `waitFor`: poll every 20 ms for up to 5 s.
    async fn wait_for(registry: &Arc<SkillRegistry>, accept: impl Fn(&[SkillSummary]) -> bool) -> Vec<SkillSummary> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            let listed = registry.list(&LookupOptions::default()).await.unwrap();
            if accept(&listed) {
                return listed;
            }
            assert!(std::time::Instant::now() < deadline, "timed out waiting for watcher state: {:?}", listed.iter().map(|s| (&s.name, &s.description)).collect::<Vec<_>>());
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }

    fn s(path: &std::path::Path) -> String {
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn filters_events_like_is_relevant_watch_event() {
        let root = if cfg!(windows) { r"C:\r" } else { "/r" };
        let at = |rest: &str| paths::join(&[root, rest]);
        use WatchEvent::*;
        let cases = [
            (AddDir, root.to_owned(), false, true),
            (UnlinkDir, root.to_owned(), false, true),
            (Change, root.to_owned(), false, false),
            (AddDir, at("bundle"), false, true),
            (Unlink, at("flat.md"), false, true),
            (Change, at("flat.md"), false, true),
            (Add, at("notes.txt"), false, false),
            (Add, at("bundle/SKILL.md"), false, true),
            (Change, at("bundle/SKILL.md"), false, true),
            (AddDir, at("bundle/SKILL.md"), false, false),
            (Add, at("bundle/other.md"), false, false),
            (Add, at("bundle/references/SKILL.md"), false, false),
            (AddDir, at(".system"), true, false),
            (Add, at(".system/SKILL.md"), true, false),
            (Add, at(".system/SKILL.md"), false, true),
            (Add, paths::join(&[root, "..", "outside.md"]), false, false),
        ];
        for (event, path, skip, expected) in cases {
            assert_eq!(is_relevant_watch_event(root, skip, event, &path), expected, "{event:?} {path}");
        }
        assert!(is_potential_skill_path(root, false, &at("flat.md")));
        assert!(is_potential_skill_path(root, false, &at("bundle/SKILL.md")));
        assert!(!is_potential_skill_path(root, false, root));
        assert!(!is_potential_skill_path(root, false, &at("bundle/references/notes.md")));
        assert!(!is_potential_skill_path(root, true, &at(".system/SKILL.md")));
        assert!(!is_potential_skill_path(root, false, &paths::join(&[root, "..", "outside.md"])));
    }

    #[test]
    fn resolves_root_and_missing_root_modes() {
        let dir = scratch("skill-watch-mode-");
        // Node's `realpath` spelling (no `\\?\` prefix on Windows).
        let real = dunce::canonicalize(dir.path()).unwrap();
        let existing = s(&dir.path().join("skills"));
        std::fs::create_dir_all(&existing).unwrap();
        assert_eq!(watch::resolve_root_watch_mode(&existing, true).unwrap(), Mode::Root { anchor: s(&real.join("skills")) });
        // A missing root is followed from its nearest existing ancestor, one segment at a time.
        let missing = s(&dir.path().join("a/b/skills"));
        assert_eq!(
            watch::resolve_root_watch_mode(&missing, true).unwrap(),
            Mode::Ancestor { anchor: s(&real), next: s(&real.join("a")) }
        );
        // A file in the way is skipped like an absent segment.
        std::fs::write(dir.path().join("file"), "x").unwrap();
        let under_file = s(&dir.path().join("file/skills"));
        assert_eq!(
            watch::resolve_root_watch_mode(&under_file, true).unwrap(),
            Mode::Ancestor { anchor: s(&real), next: s(&real.join("file")) }
        );
    }

    #[cfg(unix)]
    #[test]
    fn preserves_a_symlink_root_when_link_following_is_disabled() {
        let dir = scratch("skill-watch-link-");
        let real = std::fs::canonicalize(dir.path()).unwrap();
        std::fs::create_dir_all(dir.path().join("target")).unwrap();
        assert!(crate::plugins::context::testkit::link_dir(&dir.path().join("target"), &dir.path().join("linked")));
        let linked = s(&dir.path().join("linked"));
        assert_eq!(watch::resolve_root_watch_mode(&linked, false).unwrap(), Mode::Root { anchor: linked.clone() });
        assert_eq!(watch::resolve_root_watch_mode(&linked, true).unwrap(), Mode::Root { anchor: s(&real.join("target")) });
    }

    // skill-filesystem.spec.ts: "refreshes additions, metadata changes, deletions, and a recreated missing root"
    #[tokio::test]
    async fn refreshes_additions_changes_deletions_and_a_recreated_root() {
        let (ctx, registry, dir) = host();
        let home = dir.path();
        let agents_root = home.join(".agents/skills");
        let config = json!({
            "dshHome": s(&home.join(".dsh")), "agentsHome": s(&home.join(".agents")),
            "watch": true, "watchStabilityThresholdMs": 20, "watchPollIntervalMs": 10,
        });
        filesystem::mount(&ctx, &config, &HashMap::new(), "/nonexistent-os-home").unwrap();
        assert!(registry.list(&LookupOptions::default()).await.unwrap().is_empty());

        write_skill(&agents_root, "watched-skill", "First description", "First body.");
        let added = wait_for(&registry, |skills| skills.iter().any(|s| s.name == "watched-skill")).await;
        assert_eq!(added.iter().find(|s| s.name == "watched-skill").unwrap().description, "First description");

        write_skill(&agents_root, "watched-skill", "Second description", "Second body.");
        let changed = wait_for(&registry, |skills| skills.iter().any(|s| s.name == "watched-skill" && s.description == "Second description")).await;
        assert_eq!(changed.len(), 1);
        assert_eq!(registry.get("watched-skill", &LookupOptions::default()).await.unwrap().unwrap().content, "Second body.");

        write_flat_skill(&agents_root, "flat-added", "Flat added");
        wait_for(&registry, |skills| skills.iter().any(|s| s.name == "flat-added")).await;
        assert_eq!(names(&registry, &LookupOptions::default()).await, ["flat-added", "watched-skill"]);

        std::fs::rename(agents_root.join("watched-skill"), agents_root.join("renamed-skill")).unwrap();
        write_skill(&agents_root, "renamed-skill", "Renamed skill", "Use the skill.");
        wait_for(&registry, |skills| skills.iter().any(|s| s.name == "renamed-skill") && !skills.iter().any(|s| s.name == "watched-skill")).await;
        assert_eq!(names(&registry, &LookupOptions::default()).await, ["flat-added", "renamed-skill"]);

        std::fs::remove_dir_all(agents_root.join("renamed-skill")).unwrap();
        wait_for(&registry, |skills| !skills.iter().any(|s| s.name == "renamed-skill")).await;
        assert_eq!(names(&registry, &LookupOptions::default()).await, ["flat-added"]);

        std::fs::remove_dir_all(home.join(".agents")).unwrap();
        assert!(wait_for(&registry, |skills| skills.is_empty()).await.is_empty());

        write_skill(&agents_root, "recreated-skill", "Recreated", "Use the skill.");
        wait_for(&registry, |skills| skills.iter().any(|s| s.name == "recreated-skill")).await;
        assert_eq!(names(&registry, &LookupOptions::default()).await, ["recreated-skill"]);
        drop(ctx);
    }

    // ctx2: watcher invalidations reach `skills/change` listeners on the
    // runtime thread (thread policy), so a listener may look the catalog up
    // again there; on the watcher thread it would wait for that thread itself.
    #[tokio::test]
    async fn a_change_listener_may_look_the_catalog_up_again() {
        let (ctx, registry, dir) = host();
        let home = dir.path();
        let agents_root = home.join(".agents/skills");
        let config = json!({
            "dshHome": s(&home.join(".dsh")), "agentsHome": s(&home.join(".agents")),
            "watch": true, "watchStabilityThresholdMs": 20, "watchPollIntervalMs": 10,
        });
        filesystem::mount(&ctx, &config, &HashMap::new(), "/nonexistent-os-home").unwrap();
        let (seen, mut observed) = tokio::sync::mpsc::unbounded_channel::<Vec<String>>();
        let lookup = registry.clone();
        let runtime_thread = std::thread::current().id();
        registry
            .on_change(
                &ctx,
                Arc::new(move || {
                    // Off the runtime thread this listener records nothing.
                    if std::thread::current().id() != runtime_thread {
                        return;
                    }
                    let (lookup, seen) = (lookup.clone(), seen.clone());
                    tokio::spawn(async move {
                        if let Ok(listed) = lookup.list(&LookupOptions::default()).await {
                            let _ = seen.send(listed.into_iter().map(|s| s.name).collect());
                        }
                    });
                }),
            )
            .unwrap();
        assert!(registry.list(&LookupOptions::default()).await.unwrap().is_empty());
        write_skill(&agents_root, "listened-skill", "Listened", "Use the skill.");
        let refreshed = tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while let Some(names) = observed.recv().await {
                if names.iter().any(|n| n == "listened-skill") {
                    return true;
                }
            }
            false
        })
        .await
        .unwrap_or(false);
        assert!(refreshed, "no runtime-thread listener saw the watched change");
        drop(ctx);
    }

    // ctx2: a root replaced in place (removed and recreated, or renamed onto
    // its path) between notifications is re-watched, so later changes in the
    // new directory are still seen.
    #[tokio::test]
    async fn rewatches_a_root_replaced_in_place() {
        let (ctx, registry, dir) = host();
        let home = dir.path();
        let agents_root = home.join(".agents/skills");
        write_skill(&agents_root, "original-skill", "Original", "Use the skill.");
        let config = json!({
            "dshHome": s(&home.join(".dsh")), "agentsHome": s(&home.join(".agents")),
            "watch": true, "watchStabilityThresholdMs": 20, "watchPollIntervalMs": 10,
        });
        filesystem::mount(&ctx, &config, &HashMap::new(), "/nonexistent-os-home").unwrap();
        assert_eq!(names(&registry, &LookupOptions::default()).await, ["original-skill"]);

        // Removed and recreated in one burst.
        std::fs::remove_dir_all(&agents_root).unwrap();
        write_skill(&agents_root, "recreated-skill", "Recreated", "Use the skill.");
        wait_for(&registry, |skills| skills.len() == 1 && skills[0].name == "recreated-skill").await;
        write_skill(&agents_root, "later-skill", "Later", "Use the skill.");
        wait_for(&registry, |skills| skills.iter().any(|s| s.name == "later-skill")).await;

        // A staged directory renamed onto the root's path. Windows refuses to
        // rename a directory while watch handles are open on it or below it
        // (EPERM for the original's chokidar `fs.watch` handles too), so this
        // half runs on POSIX only.
        #[cfg(unix)]
        {
            let staging = home.join("staging");
            write_skill(&staging, "swapped-skill", "Swapped", "Use the skill.");
            std::fs::rename(&agents_root, home.join("old-skills")).unwrap();
            std::fs::rename(&staging, &agents_root).unwrap();
            wait_for(&registry, |skills| skills.len() == 1 && skills[0].name == "swapped-skill").await;
            write_flat_skill(&agents_root, "after-swap", "After swap");
            wait_for(&registry, |skills| skills.iter().any(|s| s.name == "after-swap")).await;
            assert_eq!(names(&registry, &LookupOptions::default()).await, ["after-swap", "swapped-skill"]);
        }
        drop(ctx);
    }

    // skill-filesystem.spec.ts: "uses fs/observed as a synchronous first-party invalidation path without a watcher"
    #[tokio::test]
    async fn fs_observed_invalidates_synchronously_without_a_watcher() {
        let (ctx, registry, dir) = host();
        let home = dir.path();
        let root = home.join(".agents/skills");
        let config = json!({"dshHome": s(&home.join(".dsh")), "agentsHome": s(&home.join(".agents")), "watch": false});
        filesystem::mount(&ctx, &config, &HashMap::new(), "/nonexistent-os-home").unwrap();
        assert!(registry.list(&LookupOptions::default()).await.unwrap().is_empty());
        let invalidations = Arc::new(Mutex::new(0));
        let counter = invalidations.clone();
        registry.on_change(&ctx, Arc::new(move || *counter.lock().unwrap() += 1)).unwrap();

        write_skill(&root, "observed-skill", "Observed skill", "Use the skill.");
        let path = s(&root.join("observed-skill/SKILL.md"));
        let emit = |display: &str, tool: Option<&str>| {
            let target = FsTarget { target_key: display.to_owned(), display_path: display.to_owned() };
            let actor = FsActor { agent: None, call_id: None, tool_name: tool.map(str::to_owned) };
            observed(&ctx, &target, &FsObservation::Present("observed".into()), &actor).unwrap();
        };
        emit(&path, None);
        emit(&path, Some("read"));
        emit(&s(&home.join("outside.md")), Some("write"));
        emit(&s(&root), Some("write"));
        emit(&s(&root.join("observed-skill/references/notes.md")), Some("write"));
        emit(&s(&home.join(".dsh/skills/.system/SKILL.md")), Some("write"));
        emit(&s(&root.join("flat-skill.md")), Some("write"));
        emit(&path, Some("edit"));

        assert_eq!(*invalidations.lock().unwrap(), 2);
        assert_eq!(names(&registry, &LookupOptions::default()).await, ["observed-skill"]);
    }

    // skill-filesystem.spec.ts: "bounds project watchers and re-observes an evicted project on its next lookup"
    #[tokio::test]
    async fn bounds_project_watchers_and_reobserves_an_evicted_project() {
        let (ctx, registry, dir) = host();
        let home = dir.path().join("home");
        let first = dir.path().join("first");
        let second = dir.path().join("second");
        std::fs::create_dir_all(first.join(".git")).unwrap();
        std::fs::create_dir_all(second.join(".git")).unwrap();
        write_skill(&first.join(".agents/skills"), "first-project", "First project", "Use the skill.");
        write_skill(&second.join(".agents/skills"), "second-project", "Second project", "Use the skill.");
        let config = json!({
            "dshHome": s(&home.join(".dsh")), "agentsHome": s(&home.join(".agents")),
            "customSkillDirs": [s(&first.join(".agents/skills"))],
            "watch": true, "watchMaxProjects": 1, "watchStabilityThresholdMs": 20, "watchPollIntervalMs": 10,
        });
        filesystem::mount(&ctx, &config, &HashMap::new(), "/nonexistent-os-home").unwrap();
        let at = |cwd: &std::path::Path| LookupOptions { cwd: Some(s(cwd)), signal: None };
        assert!(names(&registry, &at(&first)).await.contains(&"first-project".to_owned()));
        assert!(names(&registry, &at(&second)).await.contains(&"second-project".to_owned()));
        write_skill(&first.join(".agents/skills"), "first-project", "First project refreshed", "Use the skill.");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            let listed = registry.list(&at(&first)).await.unwrap();
            if listed.iter().any(|s| s.name == "first-project" && s.description == "First project refreshed") {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "timed out waiting for watcher state");
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }

    #[test]
    fn retains_at_most_max_projects_and_keeps_shared_roots() {
        let invalidations = Arc::new(Mutex::new(0));
        let counter = invalidations.clone();
        let config = watch::WatchConfig {
            enabled: false,
            use_polling: false,
            stability: std::time::Duration::from_millis(20),
            poll: std::time::Duration::from_millis(10),
            max_projects: 1,
            follow_symlinks: true,
        };
        let manager = watch::WatchManager::new(config, move || *counter.lock().unwrap() += 1, |_| {});
        let root = |path: &str, project: Option<&str>| watch::WatchRoot { path: path.into(), skip_system: false, project_root: project.map(Into::into) };
        manager.observe_roots(&[root("/a/.dsh/skills", Some("/a")), root("/shared", None)]).unwrap();
        assert_eq!(*invalidations.lock().unwrap(), 0);
        manager.observe_roots(&[root("/b/.dsh/skills", Some("/b")), root("/shared", None)]).unwrap();
        assert_eq!(*invalidations.lock().unwrap(), 1);
        assert_eq!(manager.retained(), ["/shared", "/b/.dsh/skills"]);
        // Re-observing the newest project evicts nothing.
        manager.observe_roots(&[root("/b/.dsh/skills", Some("/b"))]).unwrap();
        assert_eq!(*invalidations.lock().unwrap(), 1);
        manager.dispose();
        manager.observe_host_mutation("/shared/x.md");
        assert_eq!(*invalidations.lock().unwrap(), 1);
    }
}

mod registry_races {
    use super::*;

    /// The first `list` waits for `release`; later calls answer at once.
    struct Gated {
        calls: Mutex<u32>,
        release: Arc<tokio::sync::Notify>,
        hang_get: bool,
    }

    impl SkillProvider for Gated {
        fn name(&self) -> String {
            "gated".into()
        }
        fn list<'a>(&'a self, _: &'a LookupOptions) -> BoxFuture<'a, Result<Observation, String>> {
            Box::pin(async move {
                let call = {
                    let mut calls = self.calls.lock().unwrap();
                    *calls += 1;
                    *calls
                };
                if call == 1 {
                    self.release.notified().await;
                }
                let mut summary = summary("alpha", "gated", "custom");
                summary.description = format!("call {call}");
                Ok(Observation { candidates: vec![SkillCandidate { summary, rank: 1.0, locator: Value::Null, metadata: None }], complete: true })
            })
        }
        fn get<'a>(&'a self, _: &'a SkillCandidate, _: &'a LookupOptions) -> BoxFuture<'a, Result<Option<SkillDefinition>, String>> {
            Box::pin(async move {
                if self.hang_get {
                    std::future::pending::<()>().await;
                }
                Ok(None)
            })
        }
    }

    // ctx1: `collectCache.set` replaces the value of a present key.
    #[tokio::test]
    async fn a_later_finishing_observation_replaces_the_cached_one() {
        let (ctx, registry, _dir) = host();
        let release = Arc::new(tokio::sync::Notify::new());
        let gated = Arc::new(Gated { calls: Mutex::new(0), release: release.clone(), hang_get: false });
        registry.register_provider(&ctx, move |_| Ok(gated as Arc<dyn SkillProvider>)).unwrap();
        let options = LookupOptions::default();
        let first = registry.list(&options);
        let second = async {
            let listed = registry.list(&options).await.unwrap();
            release.notify_one();
            listed
        };
        let (first, second) = tokio::join!(first, second);
        assert_eq!(second[0].description, "call 2");
        assert_eq!(first.unwrap()[0].description, "call 1");
        // The first call finished last; its observation is the cached one.
        assert_eq!(registry.list(&options).await.unwrap()[0].description, "call 1");
    }

    // ctx1: `waitWithAbort` races provider list/get against the caller's signal.
    #[tokio::test]
    async fn list_and_get_reject_when_the_signal_aborts_a_hung_provider() {
        let (ctx, registry, _dir) = host();
        let release = Arc::new(tokio::sync::Notify::new());
        let gated = Arc::new(Gated { calls: Mutex::new(0), release, hang_get: true });
        registry.register_provider(&ctx, move |_| Ok(gated as Arc<dyn SkillProvider>)).unwrap();
        let (abort, signal) = tokio::sync::watch::channel(false);
        let options = LookupOptions { cwd: None, signal: Some(signal) };
        let listing = registry.list(&options);
        let aborting = async {
            tokio::task::yield_now().await;
            abort.send(true).unwrap();
        };
        // Bounded, so a registry that awaits the hung provider fails instead of hanging.
        let bound = std::time::Duration::from_secs(5);
        let (listed, ()) = tokio::time::timeout(bound, async { tokio::join!(listing, aborting) }).await.expect("list ignored the abort");
        assert_eq!(listed.unwrap_err(), crate::plugins::context::instructions::files::ABORTED);

        let (abort, signal) = tokio::sync::watch::channel(false);
        let options = LookupOptions { cwd: None, signal: Some(signal) };
        // The second `list` call answers at once; `get` then hangs in the provider.
        let loading = registry.get("alpha", &options);
        let aborting = async {
            for _ in 0..5 {
                tokio::task::yield_now().await;
            }
            abort.send(true).unwrap();
        };
        let (loaded, ()) = tokio::time::timeout(bound, async { tokio::join!(loading, aborting) }).await.expect("get ignored the abort");
        assert_eq!(loaded.unwrap_err(), crate::plugins::context::instructions::files::ABORTED);
    }
}

// ctx1: equal-rank entries of one root are visited in `localeCompare` order.
// Node 26 (en-US): ["f.md", "é.md"].sort((a, b) => a.localeCompare(b)) → ["é.md", "f.md"],
// and ["B.md", "a.md"] → ["a.md", "B.md"].
#[tokio::test]
async fn visits_root_entries_in_locale_compare_order() {
    let (ctx, registry, dir) = host();
    let root = dir.path().join("custom");
    write(&root.join("f.md"), "---\nname: same\ndescription: plain\n---\n\nPlain.\n");
    write(&root.join("\u{e9}.md"), "---\nname: same\ndescription: accented\n---\n\nAccented.\n");
    // Node 26: ['B.md', 'a.md'].sort((x, y) => x.localeCompare(y)) is
    // ['a.md', 'B.md']; code-unit order is the reverse. (`é` alone does not
    // tell them apart on HFS+, which stores the name decomposed as `e` +
    // U+0301.) Both names stay distinct on a case-insensitive volume.
    write(&root.join("B.md"), "---\nname: pair\ndescription: upper\n---\n\nUpper.\n");
    write(&root.join("a.md"), "---\nname: pair\ndescription: lower\n---\n\nLower.\n");
    let config = json!({"includeDefaultRoots": false, "customSkillDirs": [root.to_string_lossy()], "watch": false});
    filesystem::mount(&ctx, &config, &HashMap::new(), "/nonexistent-os-home").unwrap();
    let listed = registry.list(&LookupOptions::default()).await.unwrap();
    let description = |name: &str| listed.iter().find(|s| s.name == name).map(|s| s.description.clone());
    assert_eq!(listed.len(), 2);
    assert_eq!(description("same").as_deref(), Some("accented"));
    assert_eq!(description("pair").as_deref(), Some("lower"));
}

// ctx2: bundled providers (`actionCards.skillProvider` + BUNDLED_SKILL_RANK).
mod bundled_providers {
    use super::*;
    use crate::plugins::skill::bundled::{self, always, register_bundled, BundledSkill, LoadContent};
    use std::sync::atomic::{AtomicBool, Ordering};

    fn skill(name: &str, user_invocable: bool) -> BundledSkill {
        BundledSkill {
            name: name.into(),
            description: format!("bundled {name}"),
            invocation: Invocation { model_invocable: true, user_invocable },
            resource_base: None,
        }
    }

    fn body(text: &'static str) -> LoadContent {
        Arc::new(move |candidate: SkillCandidate, _| Box::pin(async move { Ok(Some(format!("{text} for {}", candidate.summary.name))) }))
    }

    #[tokio::test]
    async fn bundled_skills_rank_after_runtime_custom_and_user_skills() {
        let (ctx, registry, _dir) = host();
        let served = vec![skill("shadowed-by-runtime", false), skill("shadowed-by-custom", false), skill("beats-outer", false), skill("alone", false)];
        register_bundled(&ctx, "dsh-bundled", served, always(), body("bundled body")).unwrap();
        registry.register(&ctx, runtime("shadowed-by-runtime")).unwrap();
        provide(&ctx, &registry, stub("custom-dirs", &[("shadowed-by-custom", 300.0)])).unwrap();
        provide(&ctx, &registry, stub("outer", &[("beats-outer", 700.0)])).unwrap();
        let listed = registry.list(&LookupOptions::default()).await.unwrap();
        let provider = |name: &str| listed.iter().find(|s| s.name == name).map(|s| (s.provider.clone(), s.source.clone()));
        assert_eq!(provider("shadowed-by-runtime"), Some(("runtime".into(), "runtime".into())));
        assert_eq!(provider("shadowed-by-custom"), Some(("custom-dirs".into(), "custom".into())));
        assert_eq!(provider("beats-outer"), Some(("dsh-bundled".into(), "bundled".into())));
        let alone = registry.get("alone", &LookupOptions::default()).await.unwrap().unwrap();
        assert_eq!(alone.content, "bundled body for alone");
        assert_eq!(alone.summary.invocation, Invocation { model_invocable: true, user_invocable: false });
        assert_eq!(alone.summary.provider, "dsh-bundled");
    }

    #[tokio::test]
    async fn lists_only_while_the_switch_is_on() {
        let (ctx, registry, _dir) = host();
        let on = Arc::new(AtomicBool::new(false));
        let switch = on.clone();
        register_bundled(&ctx, "dsh-cards", vec![skill("carded", false)], Arc::new(move || switch.load(Ordering::SeqCst)), body("x")).unwrap();
        assert!(registry.list(&LookupOptions::default()).await.unwrap().is_empty());
        on.store(true, Ordering::SeqCst);
        // `loader/volatile-update` invalidates the catalogs that depend on the switch.
        registry.register(&ctx, runtime("unrelated")).unwrap();
        assert_eq!(names_of(&registry).await, ["carded", "unrelated"]);
    }

    async fn names_of(registry: &Arc<SkillRegistry>) -> Vec<String> {
        registry.list(&LookupOptions::default()).await.unwrap().into_iter().map(|s| s.name).collect()
    }

    #[test]
    fn recommendation_skills_match_the_original_registrations() {
        let captured = |package: &str| crate::plugins::captured::CATALOG["pluginSkills"][package][0]["description"].as_str().unwrap().to_owned();
        let official = bundled::official_plugins_skill();
        assert_eq!(official.name, "official-plugins");
        assert_eq!(official.description, captured("@deepseek-ai/dsh-plugin-recommendations"));
        assert_eq!(official.invocation, Invocation { model_invocable: true, user_invocable: false });
        let pages = bundled::personalized_pages_skill();
        assert_eq!(pages.name, "personalized-pages");
        assert_eq!(pages.description, captured("@deepseek-ai/dsh-creation-recommendations"));
        assert_eq!(pages.invocation, Invocation { model_invocable: true, user_invocable: false });
        // `skillDescription` names the offerable apps in catalog order.
        assert!(!bundled::official_plugins_description(&[]).contains("a task needs"));
        assert!(bundled::official_plugins_description(&["Linear"]).contains("plugin sources; or a task needs Linear. Not a request"));
        assert!(bundled::official_plugins_description(&["Notion", "Linear"]).contains("; or a task needs Notion or Linear. "));
        assert!(bundled::official_plugins_description(&["WeCom", "Notion", "Linear"]).contains("; or a task needs WeCom, Notion or Linear. "));
        let content = bundled::official_plugins_content("[]");
        assert!(content.starts_with(bundled::OFFICIAL_PLUGINS_POLICY) && content.ends_with("\n## Official plugins\n\n[]"));
        let content = bundled::personalized_pages_content("[]");
        assert!(content.starts_with(bundled::PERSONALIZED_PAGES_INSTRUCTIONS));
        assert!(content.ends_with("\n## Existing capabilities to check against this page plan\n\n[]"));
    }
}
