//! Port of `src/host/fork-tool-guard.ts`: the guard a forked child's own scoped tool runtime runs
//! before every dispatch. It speaks for one child, refuses anything the ceiling does not permit,
//! and decides paths through the host's filesystem authorization (bound to the runtime's
//! per-execution token), never by comparing strings. A refusal is monotonic.

use std::sync::{Arc, Mutex};

use crate::experimental::liveshare_protocol::js_json::JsJson;

use super::fork_errors::{fork_tool_denial, outside_workspace_denial, ForkToolDenial};
use super::fork_policy::{fork_tool_decision, ForkCeiling, ForkToolDecision, ForkToolRequest};

/// One tool execution as the runtime presents it to a guard (`ForkToolExecution`).
#[derive(Clone, Debug, PartialEq)]
pub struct ForkToolExecution {
    pub name: String,
    /// Held JSON (a host value enters through [`JsJson::from_plain`]).
    pub arguments: JsJson,
    /// The agent the call runs for, as the host identifies it.
    pub agent: Option<String>,
    /// The runtime's handle for exactly this execution (a `symbol` in the original).
    pub token: Option<u64>,
    pub turn: Option<f64>,
}

/// Host services the guard needs (`ForkToolGuardPorts`).
pub trait ForkToolGuardPorts: Send + Sync {
    /// Child session one execution belongs to.
    fn child_of(&self, execution: &ForkToolExecution) -> Option<String>;
    /// Whether that child's execution limit is installed on this host.
    fn enforcement_installed(&self, child_session_id: &str) -> bool;
    /// Whether the definition about to run is one this host vouches for.
    fn tool_is_trusted(&self, child_session_id: &str, tool: &str) -> bool;
    /// Whether this exact execution already had that path authorized.
    fn authorize_read_path(&self, child_session_id: &str, path: &str, token: Option<u64>) -> bool;
}

/// Ceiling decision input for one tool name and the paths its arguments name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkToolGuardRequest {
    pub child_session_id: String,
    pub tool: String,
    /// `None` when the paths could not be established (not "no paths").
    pub paths: Option<Vec<String>>,
    /// Whether the tool declares that it touches no filesystem at all.
    pub no_file_effect: bool,
    pub token: Option<u64>,
}

/// What `describe(execution)` names: the paths it touches and whether it touches no filesystem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolEffect {
    pub paths: Option<Vec<String>>,
    pub no_file_effect: bool,
}

/// `decideForkToolUse(ceiling, request, ports)`.
pub fn decide_fork_tool_use(
    ceiling: Option<&ForkCeiling>,
    request: &ForkToolGuardRequest,
    ports: &dyn ForkToolGuardPorts,
) -> ForkToolDecision {
    fork_tool_decision(
        ceiling,
        &ForkToolRequest {
            child_session_id: request.child_session_id.clone(),
            session_id: request.child_session_id.clone(),
            tool: request.tool.clone(),
        },
    )?;
    if !ports.tool_is_trusted(&request.child_session_id, &request.tool) {
        return Err((
            "fork-tool-not-permitted",
            format!(
                "a fork may not use {}, which this host did not install",
                request.tool
            ),
        ));
    }
    let Some(paths) = &request.paths else {
        return Err((
            "fork-paths-unknown",
            "a fork may not run a tool whose paths could not be established".into(),
        ));
    };
    if paths.is_empty() && !request.no_file_effect {
        return Err((
            "fork-paths-unknown",
            "a fork may not run a tool whose filesystem effect could not be established".into(),
        ));
    }
    for path in paths {
        if !ports.authorize_read_path(&request.child_session_id, path, request.token) {
            return Err((
                "fork-path-outside-workspace",
                "a fork may only read inside the workspace it was granted".into(),
            ));
        }
    }
    Ok(())
}

/// A registered guard (`ToolGuard`): a denial, or `None` to allow.
pub type Guard = Arc<dyn Fn(&ForkToolExecution) -> Option<ForkToolDenial> + Send + Sync>;

/// The recorded code of a grant refusal.
fn refusal_code(code: &str) -> &'static str {
    match code {
        "fork-ceiling-uninstalled" => "FORK_LIMITS_UNINSTALLED",
        "fork-tool-not-permitted" => "FORK_TOOL_NOT_PERMITTED",
        "fork-child-mismatch" => "FORK_CHILD_MISMATCH",
        _ => "FORK_PATHS_UNKNOWN",
    }
}

const LIMITS_UNINSTALLED: &str = "read-only execution limits are not installed for this fork";

/// `forkToolGuard(ports, ceilingOf, describe)`: the guard one child's tool runtime registers.
pub fn fork_tool_guard(
    ports: Arc<dyn ForkToolGuardPorts>,
    ceiling_of: Arc<dyn Fn(&str) -> Option<ForkCeiling> + Send + Sync>,
    describe: Arc<dyn Fn(&ForkToolExecution) -> ToolEffect + Send + Sync>,
) -> Guard {
    Arc::new(move |execution| {
        let Some(child_session_id) = ports.child_of(execution) else {
            return Some(fork_tool_denial(
                "a fork may not act without a child session",
                "FORK_CHILD_UNKNOWN",
            ));
        };
        if !ports.enforcement_installed(&child_session_id) {
            return Some(fork_tool_denial(
                LIMITS_UNINSTALLED,
                "FORK_LIMITS_UNINSTALLED",
            ));
        }
        let effect = describe(execution);
        let request = ForkToolGuardRequest {
            child_session_id: child_session_id.clone(),
            tool: execution.name.clone(),
            paths: effect.paths,
            no_file_effect: effect.no_file_effect,
            token: execution.token,
        };
        match decide_fork_tool_use(ceiling_of(&child_session_id).as_ref(), &request, &*ports) {
            Ok(()) => None,
            Err(("fork-path-outside-workspace", message)) => {
                Some(outside_workspace_denial(&message))
            }
            Err((code, message)) => Some(fork_tool_denial(&message, refusal_code(code))),
        }
    })
}

/// A runtime registration's disposer.
pub type Disposer = Box<dyn FnOnce() + Send>;

/// The async producer of one execution's path verdict (the host awaits it before the guard runs).
pub type VerdictSource = Arc<dyn Fn(&ForkToolExecution) + Send + Sync>;

struct Installation {
    id: u64,
    guard: Guard,
    dispose_verdicts: Option<Disposer>,
}

/// The persistent guard one context owns and its replaceable installation (`ChildGuardOwner`).
#[derive(Default)]
pub struct ChildGuardOwner {
    installation: Option<Installation>,
    next_id: u64,
}

/// A context's guard owner, shared with the guard registered on it.
pub type GuardOwner = Arc<Mutex<ChildGuardOwner>>;

/// Host services one child-scoped installation needs (`ChildEnforcementPorts`).
pub trait ChildEnforcementPorts<C>: Send + Sync {
    /// The child's own scoped context.
    fn context_of(&self, child_session_id: &str) -> Option<C>;
    /// The guard owner this context itself holds (an inherited one does not count).
    fn own_guard_owner(&self, context: &C) -> Option<GuardOwner>;
    /// Attach a new guard owner to this context.
    fn set_guard_owner(&self, context: &C, owner: GuardOwner);
    /// Register the guard on that context; `None` when nothing was registered.
    fn register_guard(&self, context: &C, guard: Guard) -> Option<Disposer>;
    /// Record that this child's limit is installed; `false` when the child is unknown.
    fn record_enforcement(&self, child_session_id: &str, ceiling: &ForkCeiling) -> bool;
    /// Drop that record when the installation is released.
    fn release_enforcement(&self, child_session_id: &str);
    /// Register the verdict producer for this context's executions.
    fn register_verdict_source(&self, context: &C, source: VerdictSource) -> Option<Disposer>;
}

/// The release of one owner's current installation, when it is still `id`.
fn release(owner: &GuardOwner, id: u64) -> Option<Disposer> {
    let mut held = owner.lock().unwrap_or_else(|e| e.into_inner());
    if held.installation.as_ref().map(|i| i.id) != Some(id) {
        return None;
    }
    held.installation.take().and_then(|i| i.dispose_verdicts)
}

/// `installChildEnforcement(input, ports)`: install one child's execution limit and return its
/// disposer, or `None` when nothing was installed. Calls fail closed while no installation is
/// published; an obsolete disposer cannot release a successor.
pub fn install_child_enforcement<C>(
    child_session_id: &str,
    ceiling: &ForkCeiling,
    guard: Guard,
    verdict_source: VerdictSource,
    ports: Arc<dyn ChildEnforcementPorts<C>>,
) -> Option<Box<dyn FnOnce() + Send>>
where
    C: 'static,
{
    let context = ports.context_of(child_session_id)?;
    let mut owner = ports.own_guard_owner(&context);
    if let Some(existing) = &owner {
        let id = existing
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .installation
            .as_ref()
            .map(|i| i.id);
        // `owner?.installation?.dispose()`: the previous installation is released first.
        if let Some(dispose) = id.and_then(|id| release(existing, id)) {
            dispose();
            ports.release_enforcement(child_session_id);
        }
    }
    let dispose_verdicts = ports.register_verdict_source(&context, verdict_source)?;
    if owner.is_none() {
        let created: GuardOwner = Arc::default();
        let held = created.clone();
        let persistent: Guard = Arc::new(move |execution| {
            let current = held
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .installation
                .as_ref()
                .map(|i| i.guard.clone());
            match current {
                None => Some(fork_tool_denial(
                    LIMITS_UNINSTALLED,
                    "FORK_LIMITS_UNINSTALLED",
                )),
                Some(guard) => guard(execution),
            }
        });
        if ports.register_guard(&context, persistent).is_none() {
            dispose_verdicts();
            return None;
        }
        ports.set_guard_owner(&context, created.clone());
        owner = Some(created);
    }
    if !ports.record_enforcement(child_session_id, ceiling) {
        dispose_verdicts();
        return None;
    }
    let owner = owner.expect("set above");
    let id = {
        let mut held = owner.lock().unwrap_or_else(|e| e.into_inner());
        held.next_id += 1;
        let id = held.next_id;
        held.installation = Some(Installation {
            id,
            guard,
            dispose_verdicts: Some(dispose_verdicts),
        });
        id
    };
    let child = child_session_id.to_owned();
    Some(Box::new(move || {
        if let Some(dispose) = release(&owner, id) {
            dispose();
            ports.release_enforcement(&child);
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::super::fork_policy::{read_only_fork_ceiling, write_fork_ceiling};
    use super::*;
    use serde_json::{json, Value};

    /// readonly-fork-tool-guard.spec.ts: a host that knows one granted root.
    struct Host {
        installed: bool,
        shadowed: Vec<&'static str>,
        asked: Mutex<Vec<String>>,
    }

    impl ForkToolGuardPorts for Host {
        fn child_of(&self, execution: &ForkToolExecution) -> Option<String> {
            execution.agent.clone()
        }
        fn enforcement_installed(&self, _: &str) -> bool {
            self.installed
        }
        fn tool_is_trusted(&self, _: &str, tool: &str) -> bool {
            !self.shadowed.contains(&tool)
        }
        fn authorize_read_path(&self, _: &str, path: &str, _: Option<u64>) -> bool {
            self.asked.lock().unwrap().push(path.into());
            path == "/granted/a.ts" || path == "/granted/dir/b.ts"
        }
    }

    fn host(installed: bool, shadowed: Vec<&'static str>) -> Arc<Host> {
        Arc::new(Host {
            installed,
            shadowed,
            asked: Mutex::default(),
        })
    }

    fn describe(execution: &ForkToolExecution) -> ToolEffect {
        if execution.name == "todo_write" {
            return ToolEffect {
                paths: Some(Vec::new()),
                no_file_effect: true,
            };
        }
        match execution
            .arguments
            .get("path")
            .and_then(crate::experimental::liveshare_protocol::js_json::js_str)
        {
            Some(path) => ToolEffect {
                paths: Some(vec![path.into()]),
                no_file_effect: false,
            },
            None if execution.name == "read" => ToolEffect {
                paths: None,
                no_file_effect: false,
            },
            None => ToolEffect {
                paths: Some(Vec::new()),
                no_file_effect: false,
            },
        }
    }

    fn exec(name: &str, arguments: Value) -> ForkToolExecution {
        ForkToolExecution {
            name: name.into(),
            arguments: JsJson::from_plain(arguments),
            agent: Some("child-1".into()),
            token: None,
            turn: None,
        }
    }

    fn guard_for(host: Arc<Host>, ceiling: ForkCeiling) -> Guard {
        fork_tool_guard(
            host,
            Arc::new(move |_| Some(ceiling.clone())),
            Arc::new(describe),
        )
    }

    #[test]
    fn reads_inside_the_grant_pass_and_everything_else_is_refused() {
        let ports = host(true, Vec::new());
        let guard = guard_for(ports.clone(), read_only_fork_ceiling());
        for (tool, path) in [
            ("read", "/granted/a.ts"),
            ("read", "/granted/dir/b.ts"),
            ("grep", "/granted/a.ts"),
            ("glob", "/granted/a.ts"),
        ] {
            assert_eq!(guard(&exec(tool, json!({"path": path}))), None, "{tool}");
        }
        assert_eq!(guard(&exec("todo_write", json!({}))), None);
        let outside = guard(&exec("read", json!({"path": "/etc/passwd"}))).unwrap();
        assert_eq!(
            (outside.name, outside.code),
            ("FsError", "FS_SANDBOX_DENIED")
        );
        assert!(outside
            .reason
            .contains("may only read inside the workspace"));
        assert!(ports
            .asked
            .lock()
            .unwrap()
            .contains(&"/etc/passwd".to_owned()));
        for tool in [
            "bash",
            "pwsh",
            "cua",
            "plugin_manager",
            "schedule_create",
            "write",
            "edit",
            "subagent",
        ] {
            let denied = guard(&exec(tool, json!({"path": "/granted/a.ts"}))).unwrap();
            assert_eq!(denied.code, "FORK_TOOL_NOT_PERMITTED", "{tool}");
            assert!(denied.reason.contains("may not use"));
        }
        let write = guard_for(ports.clone(), write_fork_ceiling());
        assert_eq!(
            write(&exec("write", json!({"path": "/granted/a.ts"}))),
            None
        );
        assert_eq!(write(&exec("edit", json!({"path": "/granted/a.ts"}))), None);
        assert_eq!(
            write(&exec("bash", json!({"path": "/granted/a.ts"})))
                .unwrap()
                .code,
            "FORK_TOOL_NOT_PERMITTED"
        );
        // Unknown or empty path sets are not "no paths".
        let unknown = guard(&exec("read", json!({}))).unwrap();
        assert_eq!(unknown.code, "FORK_PATHS_UNKNOWN");
        assert!(unknown.reason.contains("paths could not be established"));
        let empty = guard(&exec("grep", json!({}))).unwrap();
        assert!(empty
            .reason
            .contains("filesystem effect could not be established"));
        // An unattributed call, an uninstalled limit, and a shadowed definition.
        let mut anonymous = exec("read", json!({"path": "/granted/a.ts"}));
        anonymous.agent = None;
        assert_eq!(guard(&anonymous).unwrap().code, "FORK_CHILD_UNKNOWN");
        let off = guard_for(host(false, Vec::new()), read_only_fork_ceiling());
        assert_eq!(
            off(&exec("read", json!({"path": "/granted/a.ts"})))
                .unwrap()
                .code,
            "FORK_LIMITS_UNINSTALLED"
        );
        let shadowed = guard_for(host(true, vec!["read"]), read_only_fork_ceiling());
        let denied = shadowed(&exec("read", json!({"path": "/granted/a.ts"}))).unwrap();
        assert!(denied.reason.contains("which this host did not install"));
        let none = fork_tool_guard(ports, Arc::new(|_| None), Arc::new(describe));
        assert_eq!(
            none(&exec("read", json!({"path": "/granted/a.ts"})))
                .unwrap()
                .code,
            "FORK_LIMITS_UNINSTALLED"
        );
    }

    /// A context is a number; the host keeps owners, guards and events per context.
    #[derive(Default)]
    struct Runtime {
        reachable: bool,
        register_guard: bool,
        register_verdicts: bool,
        record: bool,
        owners: Mutex<Vec<(u32, GuardOwner)>>,
        guards: Mutex<Vec<(u32, Guard)>>,
        events: Arc<Mutex<Vec<String>>>,
        context: u32,
    }

    impl ChildEnforcementPorts<u32> for Runtime {
        fn context_of(&self, _: &str) -> Option<u32> {
            self.reachable.then_some(self.context)
        }
        fn own_guard_owner(&self, context: &u32) -> Option<GuardOwner> {
            self.owners
                .lock()
                .unwrap()
                .iter()
                .find(|(c, _)| c == context)
                .map(|(_, o)| o.clone())
        }
        fn set_guard_owner(&self, context: &u32, owner: GuardOwner) {
            self.owners.lock().unwrap().push((*context, owner));
        }
        fn register_guard(&self, context: &u32, guard: Guard) -> Option<Disposer> {
            if !self.register_guard {
                return None;
            }
            self.guards.lock().unwrap().push((*context, guard));
            Some(Box::new(|| {}))
        }
        fn record_enforcement(&self, child: &str, _: &ForkCeiling) -> bool {
            self.events
                .lock()
                .unwrap()
                .push(format!("recorded:{child}"));
            self.record
        }
        fn release_enforcement(&self, child: &str) {
            self.events
                .lock()
                .unwrap()
                .push(format!("released:{child}"));
        }
        fn register_verdict_source(&self, _: &u32, _: VerdictSource) -> Option<Disposer> {
            if !self.register_verdicts {
                return None;
            }
            let events = self.events.clone();
            Some(Box::new(move || {
                events.lock().unwrap().push("verdicts-disposed".into());
            }))
        }
    }

    fn runtime() -> Runtime {
        Runtime {
            reachable: true,
            register_guard: true,
            register_verdicts: true,
            record: true,
            ..Runtime::default()
        }
    }

    fn install(rt: &Arc<Runtime>, reason: &'static str) -> Option<Box<dyn FnOnce() + Send>> {
        let guard: Guard =
            Arc::new(move |_| Some(fork_tool_denial(reason, "FORK_TOOL_NOT_PERMITTED")));
        install_child_enforcement::<u32>(
            "child-1",
            &read_only_fork_ceiling(),
            guard,
            Arc::new(|_| {}),
            rt.clone(),
        )
    }

    fn reason(rt: &Runtime, context: u32) -> String {
        let guards = rt.guards.lock().unwrap();
        let (_, guard) = guards.iter().find(|(c, _)| *c == context).unwrap();
        guard(&exec("read", json!({}))).unwrap().reason
    }

    #[test]
    fn installation_records_releases_and_replaces() {
        let unreachable = Arc::new(Runtime::default());
        assert!(install(&unreachable, "x").is_none());
        assert!(unreachable.guards.lock().unwrap().is_empty());

        let rt = Arc::new(runtime());
        let first = install(&rt, "first").unwrap();
        assert_eq!(*rt.events.lock().unwrap(), ["recorded:child-1"]);
        assert_eq!(reason(&rt, 0), "first");
        let second = install(&rt, "second").unwrap();
        // One persistent guard; the replacement released the first installation.
        assert_eq!(rt.guards.lock().unwrap().len(), 1);
        assert_eq!(reason(&rt, 0), "second");
        first();
        assert_eq!(reason(&rt, 0), "second");
        second();
        assert!(reason(&rt, 0).contains("limits are not installed"));
        assert_eq!(
            *rt.events.lock().unwrap(),
            [
                "recorded:child-1",
                "verdicts-disposed",
                "released:child-1",
                "recorded:child-1",
                "verdicts-disposed",
                "released:child-1"
            ]
        );
    }

    #[test]
    fn a_refused_registration_or_record_rolls_back() {
        let no_runtime = Arc::new(Runtime {
            register_guard: false,
            ..runtime()
        });
        assert!(install(&no_runtime, "x").is_none());
        assert_eq!(*no_runtime.events.lock().unwrap(), ["verdicts-disposed"]);
        let unknown = Arc::new(Runtime {
            record: false,
            ..runtime()
        });
        assert!(install(&unknown, "x").is_none());
        assert_eq!(
            *unknown.events.lock().unwrap(),
            ["recorded:child-1", "verdicts-disposed"]
        );
        assert!(reason(&unknown, 0).contains("limits are not installed"));
        // A failed reinstallation leaves the persistent guard refusing.
        let rt = Arc::new(runtime());
        let _kept = install(&rt, "kept").unwrap();
        let failing = Arc::new(Runtime {
            register_verdicts: false,
            owners: Mutex::new(rt.owners.lock().unwrap().clone()),
            ..runtime()
        });
        assert!(install(&failing, "failed").is_none());
        assert!(reason(&rt, 0).contains("limits are not installed"));
    }
}
