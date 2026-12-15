//! The interim host's spine bindings (`SpineHost`): `agents.create/resume`
//! with meta, seed and `setup`, the child's agent-scoped context, the
//! agent's options and model, and `sessionPersistence.stat/read`, over a
//! real agents service (persistence-jsonl, llm, agent, agent-loop).
use super::child_agent::{child_session_meta, SUBAGENT_DELEGATION_CONTEXT};
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::interim_host::{
    AgentRc, ChildScope, ChildSetup, CreateChild, OwnerListeners, OwnerScope, ResumeChild, SpineHost, SubagentHost,
};
use super::manager::{apply_child_composition, ChildComposition};
use super::types::{AgentOptions, ModelSelection};
use crate::plugin_host::context::Scope;
use crate::plugin_host::fiber::FiberState;
use crate::plugin_host::registries::system_prompt::{AssembleContext, SystemPrompt};
use crate::plugin_host::registries::{never, AgentRef};
use crate::plugin_host::{Context, Root, RootFacts};
use crate::plugins::agent_loop::{Agent, Agents};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

struct Host {
    ctx: Context,
    dir: tempfile::TempDir,
}

fn host() -> Host {
    let dir = tempfile::tempdir().unwrap();
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: dir.path().to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let root = dir.path().join("sessions").to_string_lossy().into_owned();
    for (name, config) in [
        ("@deepseek-ai/dsh-session-persistence-jsonl", json!({"root": root, "compression": "none"})),
        ("@deepseek-ai/dsh-session-projection", json!({})),
        ("@deepseek-ai/dsh-system-prompt", json!({})),
        ("@deepseek-ai/dsh-tools", json!({})),
        ("@deepseek-ai/dsh-working-directory", json!({})),
        ("@deepseek-ai/dsh-llm", json!({})),
        ("@deepseek-ai/dsh-agent", json!({})),
        ("@deepseek-ai/dsh-agent-loop", json!({})),
    ] {
        let plugin = crate::plugins::ported(name).unwrap_or_else(|| panic!("no plugin {name}"));
        let fiber = ctx.plugin(plugin, config, Scope::default()).unwrap();
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    }
    Host { ctx, dir }
}

impl Host {
    fn agents(&self) -> Arc<Agents> {
        self.ctx.get::<Agents>("agents").unwrap()
    }
    fn cwd(&self) -> String {
        self.dir.path().to_string_lossy().into_owned()
    }
    async fn parent(&self) -> Arc<Agent> {
        self.agents().create("parent", &self.cwd(), "mock", "mock").await.unwrap()
    }
    /// The manager's owner scope with no-op listeners.
    fn owner(&self, spine: &Arc<SpineHost>) -> OwnerScope {
        spine
            .own_listeners(OwnerListeners {
                on_event: Arc::new(|_: &AgentRc, _: &Value| {}),
                on_disposed: Arc::new(|_: &AgentRc| {}),
                resident_ancestors: Arc::new(|_: &AgentRc| None),
            })
            .unwrap()
    }
    /// The runtime contexts `agent`'s next step assembles.
    fn contexts(&self, agent: Option<AgentRef>) -> Vec<String> {
        let prompt = self.ctx.get::<SystemPrompt>("systemPrompt").unwrap();
        let assembly =
            prompt.assemble(&AssembleContext { agent, provider: "mock".into(), model: "mock".into() }).unwrap();
        assembly.contexts.into_iter().map(|context| context.name).collect()
    }
}

/// The manager's create-time `setup`: composition, descriptor, initial
/// model and the working directory.
fn setup(parent: AgentRc, cwd: String) -> ChildSetup {
    Box::new(move |scope: Arc<dyn ChildScope>, child: AgentRc| {
        Box::pin(async move {
            // The child is usable inside setup, before it is listed.
            assert_eq!(child.inbox_pending()?, 0);
            assert_eq!(child.next_step_ids()?, Vec::<String>::new());
            child.append("subagent/descriptor", json!({ "provider": "spawn", "label": "worker" }))?;
            child.append("model/selection", json!({ "provider": "mock", "model": "mock", "reasoningEffort": "high" }))?;
            assert!(scope.has_working_directory());
            scope.set_working_directory(&cwd, never()).await?;
            assert!(!scope.has_agent_presets());
            apply_child_composition(&scope, Some(&parent), &ChildComposition::default()).await
        })
    })
}

fn child_options() -> AgentOptions {
    AgentOptions {
        provider: Some("mock".into()),
        model: Some("mock".into()),
        reasoning_effort: Some(Some("high".into())),
        max_tokens: None,
        subagent_depth: Some(1),
    }
}

fn create(parent: &AgentRc, id: &str, setup: ChildSetup) -> CreateChild {
    CreateChild {
        session_id: id.into(),
        meta: child_session_meta(&parent.header(), 1, false, None, None),
        seed: None,
        parent_source: None,
        inherited_event_count: 0,
        agent_options: child_options(),
        signal: never(),
        setup,
    }
}

/// `agents.create` with `setup`: the header carries `childSessionMeta`,
/// the setup's appends and directory land before the child is listed, the
/// delegation context is the child's alone, and the child reads back its
/// options and model. Ending the owner scope disposes the child and
/// withdraws its scoped registrations.
#[tokio::test]
async fn create_agent_runs_setup_in_the_childs_scope_under_the_owner() {
    let h = host();
    let parent = h.parent().await;
    let spine = SpineHost::new(h.ctx.clone());
    let owner = h.owner(&spine);
    let parent_rc = spine.agent("parent").unwrap();
    let workdir = h.dir.path().join("work");
    std::fs::create_dir_all(&workdir).unwrap();
    let workdir = workdir.to_string_lossy().into_owned();
    let child = spine
        .create_agent(create(&parent_rc, "child", setup(parent_rc.clone(), workdir.clone())))
        .await
        .unwrap();
    let agent = child.agent.clone();
    assert_eq!(agent.id(), "child");
    assert!(crate::plugins::subagent::interim_host::same_agent(&agent, &spine.agent("child").unwrap()));
    let header = agent.header();
    assert_eq!(
        (&header["parentSession"], &header["origin"], &header["delegationDepth"], &header["cwd"]),
        (&json!("parent"), &json!("subagent"), &json!(1), &json!(h.cwd()))
    );
    let kinds: Vec<String> =
        agent.snapshot_events().iter().map(|event| event["type"].as_str().unwrap_or_default().to_owned()).collect();
    let descriptor = kinds.iter().position(|kind| kind == "subagent/descriptor").expect("descriptor appended");
    assert_eq!(kinds[descriptor + 1], "model/selection");
    let handle = agent.handle().unwrap();
    assert_eq!(handle.cwd(), workdir);
    assert!(h.contexts(Some(handle.clone())).contains(&"subagent:delegation".to_owned()));
    assert!(!h.contexts(Some(parent.clone() as AgentRef)).contains(&"subagent:delegation".to_owned()));
    let prompt = h.ctx.get::<SystemPrompt>("systemPrompt").unwrap();
    let delegation = prompt
        .assemble(&AssembleContext { agent: Some(handle.clone()), provider: "mock".into(), model: "mock".into() })
        .unwrap()
        .contexts
        .into_iter()
        .find(|context| context.name == "subagent:delegation")
        .unwrap();
    assert_eq!(delegation.text, SUBAGENT_DELEGATION_CONTEXT);
    assert_eq!(delegation.order, crate::plugins::core::context_order("SUBAGENT_DELEGATION").unwrap());
    let options = agent.options().unwrap();
    assert_eq!((options.subagent_depth, options.effort()), (Some(1), Some("high")));
    assert_eq!(agent.runtime_subagent_depth().unwrap(), Some(1));
    assert_eq!(
        agent.model_current().unwrap(),
        Some(ModelSelection { provider: "mock".into(), model: "mock".into(), reasoning_effort: Some("high".into()) })
    );
    let next = ModelSelection { provider: "mock".into(), model: "mock-2".into(), reasoning_effort: None };
    agent.model_select(&next).unwrap();
    assert_eq!(agent.model_current().unwrap(), Some(next.clone()));
    let last = agent.snapshot_events().last().cloned().unwrap();
    assert_eq!((&last["type"], &last["data"]), (&json!("model/selection"), &json!({ "provider": "mock", "model": "mock-2" })));
    // Registered now: the inbox is readable (setup-time views are not listed).
    agent.inbox_pending().unwrap();
    let facts = parent_rc.policy_facts().unwrap();
    assert_eq!((facts.permission_preset, facts.sandbox_override, facts.has_approval), (None, None, false));
    owner();
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        while h.agents().get("child").is_some() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the owner's end disposes the child");
    assert!(!h.contexts(Some(handle)).contains(&"subagent:delegation".to_owned()));
    drop(parent);
}

/// A failing `setup` rolls the creation back and surfaces the original
/// failure with its code (not the spine's text).
#[tokio::test]
async fn a_failing_setup_keeps_its_subagent_error() {
    let h = host();
    let _parent = h.parent().await;
    let spine = SpineHost::new(h.ctx.clone());
    let _owner = h.owner(&spine);
    let parent_rc = spine.agent("parent").unwrap();
    let failing: ChildSetup = Box::new(|_scope: Arc<dyn ChildScope>, _child: AgentRc| {
        Box::pin(async {
            Err(SubagentError::new(
                "local subagents require the working-directory service",
                SubagentErrorCode::WorkingDirectoryUnavailable,
            )
            .into())
        })
    });
    let error = spine.create_agent(create(&parent_rc, "broken", failing)).await.err().unwrap();
    assert_eq!(error.subagent_code(), Some(SubagentErrorCode::WorkingDirectoryUnavailable));
    assert!(h.agents().get("broken").is_none());
    assert!(!h.contexts(None).contains(&"subagent:delegation".to_owned()));
}

/// `sessionPersistence.stat` sees a stored child and nothing else; `read`
/// returns the stored header and exactly the event at a seq; a resumed
/// child runs its setup again and is owned like a created one.
#[tokio::test]
async fn stat_read_and_resume_over_session_persistence() {
    let h = host();
    let _parent = h.parent().await;
    let spine = SpineHost::new(h.ctx.clone());
    let owner = h.owner(&spine);
    let parent_rc = spine.agent("parent").unwrap();
    assert!(spine.has_persistence());
    // `session/created`: once per created Session, before `setup` appends;
    // a resumed Session is not created again.
    let created: Arc<std::sync::Mutex<Vec<(String, usize)>>> = Arc::default();
    let seen = created.clone();
    h.ctx
        .on::<crate::plugin_host::registries::agents::SessionCreated>(Arc::new(move |agent: &AgentRef| {
            seen.lock().unwrap().push((agent.id(), agent.snapshot_events(0, None).len()))
        }))
        .unwrap();
    let cwd = h.cwd();
    let child = spine.create_agent(create(&parent_rc, "kept", setup(parent_rc.clone(), cwd.clone()))).await.unwrap();
    assert!(child.agent.flush().await.unwrap());
    let stat = spine.stat("kept", never()).await.unwrap().expect("stored");
    assert_eq!(stat["header"]["id"], json!("kept"));
    assert_eq!(spine.stat("missing", never()).await.unwrap(), None);
    let selection = child
        .agent
        .snapshot_events()
        .iter()
        .find(|event| event["type"] == "model/selection")
        .and_then(|event| event["seq"].as_u64())
        .unwrap();
    let (header, event) = spine.read_event("kept", selection).await.unwrap();
    assert_eq!(header, child.agent.header());
    let event = event.expect("the event at seq");
    assert_eq!((&event["seq"], &event["type"]), (&json!(selection), &json!("model/selection")));
    (child.dispose)().await.unwrap();
    assert!(h.agents().get("kept").is_none());
    let resumed = spine
        .resume_agent(ResumeChild {
            session_id: "kept".into(),
            agent_options: child_options(),
            signal: never(),
            setup: Box::new(|scope: Arc<dyn ChildScope>, _child: AgentRc| {
                Box::pin(async move { apply_child_composition(&scope, None, &ChildComposition::default()).await })
            }),
        })
        .await
        .unwrap();
    assert_eq!(resumed.agent.id(), "kept");
    assert_eq!(*created.lock().unwrap(), vec![("kept".to_owned(), 0)]);
    assert!(h.contexts(resumed.agent.handle()).contains(&"subagent:delegation".to_owned()));
    let missing = spine
        .resume_agent(ResumeChild {
            session_id: "never-stored".into(),
            agent_options: child_options(),
            signal: never(),
            setup: Box::new(|_: Arc<dyn ChildScope>, _: AgentRc| Box::pin(async { Ok(()) })),
        })
        .await
        .err()
        .unwrap();
    assert!(matches!(missing, Failure::Other(ref text) if text.contains("never-stored")), "{}", missing.message());
    owner();
}

/// `sessionQuery` served by the session-query package row: the subagent
/// host sees it, a live parent observes with its subagent catalog, and a
/// session that does not exist fails with the query's code.
#[tokio::test]
async fn the_session_query_row_provides_observe_session_with_the_catalog() {
    let h = host();
    super::service::register_projections(&h.ctx).unwrap();
    let spine = SpineHost::new(h.ctx.clone());
    assert!(!spine.has_session_query());
    let plugin = crate::plugins::ported(super::session_host_binding::SESSION_QUERY_PACKAGE).expect("served");
    let fiber = h.ctx.plugin(plugin, json!({ "path": ":memory:", "openAt": "never" }), Scope::default()).unwrap();
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    assert!(spine.has_session_query());
    let _parent = h.parent().await;
    let observed = spine.observe_session("parent", never()).await.unwrap();
    assert_eq!(observed.header["id"], json!("parent"));
    let projections = observed.projections.expect("projection values");
    assert_eq!(projections.get("subagentCatalog"), Some(&json!([])), "{projections:?}");
    let missing = spine.observe_session("missing", never()).await.err().unwrap();
    assert!(missing.code.is_some(), "{}", missing.message);
    fiber.stop(&h.ctx);
    assert!(!spine.has_session_query());
}

/// Children live only under the manager's owner scope: an owner that ends
/// while a child is being set up takes that child down (creation fails),
/// and no child is created after the owner ended.
#[tokio::test]
async fn no_child_outlives_or_starts_after_the_owner_scope() {
    let h = host();
    let _parent = h.parent().await;
    let spine = SpineHost::new(h.ctx.clone());
    let parent_rc = spine.agent("parent").unwrap();
    let early = spine
        .create_agent(create(&parent_rc, "early", Box::new(|_: Arc<dyn ChildScope>, _: AgentRc| Box::pin(async { Ok(()) }))))
        .await
        .err()
        .unwrap();
    assert_eq!(early.message(), "the subagent manager's activation owner scope has ended");
    let owner = std::sync::Mutex::new(Some(h.owner(&spine)));
    let ending: ChildSetup = Box::new(move |_: Arc<dyn ChildScope>, _: AgentRc| {
        (owner.lock().unwrap().take().unwrap())();
        Box::pin(async { Ok(()) })
    });
    let error = spine.create_agent(create(&parent_rc, "late", ending)).await.err().unwrap();
    assert_eq!(error.message(), "the subagent manager's activation owner scope has ended");
    assert!(h.agents().get("late").is_none());
    let after = spine
        .create_agent(create(&parent_rc, "after", Box::new(|_: Arc<dyn ChildScope>, _: AgentRc| Box::pin(async { Ok(()) }))))
        .await
        .err()
        .unwrap();
    assert_eq!(after.message(), "the subagent manager's activation owner scope has ended");
    assert!(h.agents().get("after").is_none());
}

/// The session-query row is served only as configured by the shipped
/// bundle (`openAt: never`); a row that would open the full-text engine
/// fails instead of serving a service without search.
#[test]
fn the_session_query_row_refuses_an_engine_it_cannot_open() {
    let h = host();
    let plugin = || crate::plugins::ported(super::session_host_binding::SESSION_QUERY_PACKAGE).unwrap();
    for (config, needle) in [
        (json!({ "path": ":memory:" }), "openAt \"startup\" (the default)"),
        (json!({ "path": ":memory:", "openAt": "first-search" }), "openAt \"first-search\""),
        (json!({ "openAt": "never" }), "config.path must be a string"),
    ] {
        let fiber = h.ctx.plugin(plugin(), config.clone(), Scope::default()).unwrap();
        assert_ne!(fiber.state(), FiberState::Active, "{config}");
        let error = fiber.error().map(|error| error.to_string()).unwrap_or_default();
        assert!(error.contains(needle), "{config}: {error}");
        assert!(!h.ctx.has("sessionQuery"));
    }
}
