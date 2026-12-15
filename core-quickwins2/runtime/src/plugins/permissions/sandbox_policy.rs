//! `@deepseek-ai/dsh-sandbox-policy` (packages/sandbox/sandbox-policy): the
//! `sandboxPolicy` service — deployment fallbacks plus per-session
//! resolution of the file-effect mode, the `workspace-write` root and the
//! extra writable directories, the `sandbox/mode` override kit
//! (`session-mode.ts`), and the `sandbox:policy` runtime context.
use super::sandbox::{SandboxError, SandboxExecutionPolicy, SandboxMode};
use super::session_log::{self, Fold};
use super::{is_execution_world_path, JsCall};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::system_prompt::{
    AssembleContext, PromptContext, SystemPrompt, Text,
};
use crate::plugin_host::registries::working_directory::working_directory;
use crate::plugin_host::registries::{AgentHandle, AgentRef};
use crate::plugin_host::{BoxFuture, Context, Effect, ServiceBridge};
use crate::plugins::core::context_order;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, Weak};

pub const PACKAGE: &str = "@deepseek-ai/dsh-sandbox-policy";

/// `setSandboxMode(session, mode)`: THE write path of a session's override —
/// exactly one `sandbox/mode` event.
pub fn set_sandbox_mode(session: &AgentRef, mode: SandboxMode) -> Result<u64, String> {
    session.append("sandbox/mode", json!({"mode": mode.as_str()}), None, false)
}

/// The `sandboxMode` fold: the last `sandbox/mode` payload.
pub(crate) struct SandboxModeFold;

impl Fold for SandboxModeFold {
    type State = Option<SandboxMode>;
    const KINDS: &'static [&'static str] = &["sandbox/mode"];
    fn apply(state: &mut Self::State, event: &Value) {
        if let Some(mode) = event["data"]["mode"].as_str().and_then(SandboxMode::parse) {
            *state = Some(mode);
        }
    }
}

/// Validate and detach configured extra writable directories
/// (`resolveAdditionalWritableRoots`): `None` when there are none.
pub(crate) fn resolve_additional_writable_roots(
    roots: &[String],
) -> Result<Option<Vec<String>>, String> {
    if roots.is_empty() {
        return Ok(None);
    }
    if roots.iter().any(|root| !is_execution_world_path(root)) {
        return Err(
            "sandbox-policy: writable directories must be absolute execution-world paths without NUL bytes"
                .into(),
        );
    }
    let mut out: Vec<String> = Vec::new();
    for root in roots {
        if !out.contains(root) {
            out.push(root.clone());
        }
    }
    Ok(Some(out))
}

/// `renderPolicyContext`: the policy without a capability inventory.
pub fn render_policy_context(policy: &SandboxExecutionPolicy) -> String {
    match policy.mode {
        SandboxMode::ReadOnly => "Current DSH file policy: read-only. Any available operation enforced by the DSH file sandbox cannot modify files in the standing mode. Do not refuse a required modification from this policy alone: try an available tool normally and follow any denial and escalation guidance it returns.".to_owned(),
        SandboxMode::WorkspaceWrite => {
            let extra = match &policy.additional_writable_roots {
                None => String::new(),
                Some(roots) => format!(
                    " Additional writable directories: {}. On Windows, these additional grants apply to file tools only, not sandboxed processes.",
                    json!(roots)
                ),
            };
            format!(
                "Current DSH file policy: workspace-write. Any available operation enforced by the DSH file sandbox may modify files under the session workspace: {}.{extra} Some platform temporary areas may also be writable.",
                Value::String(policy.workspace_root.clone())
            )
        }
        SandboxMode::DangerFullAccess => "Current DSH file policy: danger-full-access. The DSH file sandbox does not restrict file modifications by available operations.".to_owned(),
    }
}

struct Registration {
    key: u64,
    session: Weak<dyn crate::plugin_host::registries::AgentHandle>,
    directory: String,
}

/// The `sandboxPolicy` service.
pub struct SandboxPolicyService {
    ctx: Context,
    /// The deployment default mode beneath a session override.
    pub default_mode: SandboxMode,
    /// The absolute fallback root for calls without a session directory.
    pub workspace_root: String,
    /// The configured extra writable directories, or `None`.
    pub additional_writable_roots: Option<Vec<String>>,
    registrations: Mutex<(u64, Vec<Registration>)>,
}

impl SandboxPolicyService {
    /// Resolve the complete policy for one capability call (`resolve`): an
    /// approved explicit `mode` outranks the session's last `sandbox/mode`,
    /// which outranks the deployment default. The session's working
    /// directory is its boundary; configured and registered extra roots are
    /// snapshotted together.
    pub fn resolve(
        &self,
        session: Option<&AgentRef>,
        mode: Option<SandboxMode>,
    ) -> Result<SandboxExecutionPolicy, SandboxError> {
        let registered: Vec<String> = match session {
            None => Vec::new(),
            Some(session) => self.registered(session),
        };
        let additional = if registered.is_empty() {
            self.additional_writable_roots.clone()
        } else {
            let mut all = self.additional_writable_roots.clone().unwrap_or_default();
            all.extend(registered);
            // Registered entries were validated when they were installed.
            resolve_additional_writable_roots(&all).unwrap_or(None)
        };
        let override_mode = match (mode, session) {
            (Some(_), _) | (None, None) => None,
            // An unreadable log fails the call; it never falls to the default.
            (None, Some(session)) => self.override_of(session).map_err(SandboxError::state)?,
        };
        Ok(SandboxExecutionPolicy {
            mode: mode.or(override_mode).unwrap_or(self.default_mode),
            workspace_root: self.session_workspace_root(session)?,
            additional_writable_roots: additional,
            session_id: session.map(|session| session.id()),
        })
    }

    /// The session's directory (working-directory service, else its header
    /// directory); the configured root only when it records none. An empty
    /// directory is not "none": it fails absolute-path validation.
    fn session_workspace_root(&self, session: Option<&AgentRef>) -> Result<String, SandboxError> {
        let Some(session) = session else {
            return Ok(self.workspace_root.clone());
        };
        let Some(cwd) = session_directory(&self.ctx, session.as_ref()) else {
            return Ok(self.workspace_root.clone());
        };
        if !is_execution_world_path(&cwd) {
            return Err(SandboxError::invalid_root(
                &cwd,
                "the Session working directory must be an absolute execution-world path without NUL bytes",
                "sandbox workspace root",
            ));
        }
        Ok(cwd)
    }

    fn registered(&self, session: &AgentRef) -> Vec<String> {
        let mut registrations = self.registrations.lock().unwrap();
        registrations.1.retain(|entry| entry.session.strong_count() > 0);
        let target = Arc::downgrade(session);
        registrations
            .1
            .iter()
            .filter(|entry| Weak::ptr_eq(&entry.session, &target))
            .map(|entry| entry.directory.clone())
            .collect()
    }

    /// Permit writes under `directory` in this live Session's future
    /// `workspace-write` operations (`registerWritableRoot`). The calling
    /// context owns the grant; disposing the returned effect removes only
    /// this registration. Grants are runtime-only.
    pub fn register_writable_root(
        self: &Arc<Self>,
        caller: &Context,
        session: &AgentRef,
        directory: &str,
    ) -> Result<Effect, String> {
        resolve_additional_writable_roots(&[directory.to_owned()])?;
        let key = {
            let mut registrations = self.registrations.lock().unwrap();
            registrations.0 += 1;
            let key = registrations.0;
            registrations.1.push(Registration {
                key,
                session: Arc::downgrade(session),
                directory: directory.to_owned(),
            });
            key
        };
        let this = Arc::downgrade(self);
        let effect = caller.effect(move || {
            if let Some(this) = this.upgrade() {
                this.registrations
                    .lock()
                    .unwrap()
                    .1
                    .retain(|entry| entry.key != key);
            }
        });
        if effect.is_err() {
            self.registrations
                .lock()
                .unwrap()
                .1
                .retain(|entry| entry.key != key);
        }
        effect
    }

    /// The session override without the deployment default (`overrideOf`):
    /// `Ok(None)` when the log records none, `Err` when it is unreadable.
    pub fn override_of(&self, session: &AgentRef) -> Result<Option<SandboxMode>, String> {
        session_log::fold::<SandboxModeFold>(session.as_ref())
    }
}

/// `ctx.sandboxPolicy` for expressions and JavaScript plugins.
struct Bridge(Weak<SandboxPolicyService>);

impl ServiceBridge for Bridge {
    fn project(&self) -> Option<Value> {
        let service = self.0.upgrade()?;
        let mut view = json!({
            "defaultMode": service.default_mode.as_str(),
            "workspaceRoot": service.workspace_root,
        });
        if let Some(roots) = &service.additional_writable_roots {
            view["additionalWritableRoots"] = json!(roots);
        }
        Some(view)
    }
    fn call(
        &self,
        caller: Context,
        method: String,
        args: Vec<Value>,
    ) -> BoxFuture<'static, Result<Value, String>> {
        let service = self.0.upgrade();
        Box::pin(async move {
            let service = service.ok_or("the sandboxPolicy service is unavailable")?;
            let call = JsCall::new(&caller, "sandboxPolicy", &method, &args);
            match method.as_str() {
                "resolve" => {
                    let request = args.first().cloned().unwrap_or(Value::Null);
                    let session = match request.get("session") {
                        Some(session) if !session.is_null() => Some(call.agent(Some(session))?),
                        _ => None,
                    };
                    let mode = match request.get("mode").and_then(Value::as_str) {
                        Some(mode) => Some(
                            SandboxMode::parse(mode)
                                .ok_or_else(|| format!("unknown sandbox mode {mode:?}"))?,
                        ),
                        None => None,
                    };
                    service
                        .resolve(session.as_ref(), mode)
                        .map(|policy| policy.to_json())
                        .map_err(|error| error.message)
                }
                "overrideOf" => {
                    let session = call.agent(args.first())?;
                    Ok(service
                        .override_of(&session)?
                        .map_or(Value::Null, |mode| mode.as_str().into()))
                }
                _ => Err(call.unavailable()),
            }
        })
    }
}

/// The `sandbox:policy` context, registered while `systemPrompt` is present
/// (`ctx.inject(['systemPrompt'], ...)`).
struct PolicyContext(Weak<SandboxPolicyService>);

impl Plugin for PolicyContext {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-sandbox-policy#systemPrompt"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["systemPrompt"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("the systemPrompt service is unavailable")?;
        let service = self.0.clone();
        prompt.context(
            ctx,
            PromptContext {
                name: "sandbox:policy".into(),
                order: context_order("SANDBOX_POLICY")?,
                // A policy that cannot resolve fails the assembly, as the
                // original's throwing provider does.
                text: Text::Fallible(Arc::new(move |context: &AssembleContext| {
                    let (Some(agent), Some(service)) = (&context.agent, service.upgrade()) else {
                        return Ok(String::new());
                    };
                    service.resolve(Some(agent), None).map(|policy| render_policy_context(&policy)).map_err(|error| error.message)
                })),
                interpolate: false,
            },
        )?;
        Ok(())
    }
}

/// The plugin config, validated as the original's schema does.
fn configure(ctx: &Context, config: &Value) -> Result<(SandboxMode, String, Option<Vec<String>>), String> {
    let mode = match config.get("mode") {
        None | Some(Value::Null) => SandboxMode::ReadOnly,
        Some(Value::String(mode)) => SandboxMode::parse(mode).ok_or_else(|| {
            format!("expected \"read-only\", \"workspace-write\" or \"danger-full-access\" at mode but got {}", Value::String(mode.clone()))
        })?,
        Some(other) => {
            return Err(format!(
                "expected \"read-only\", \"workspace-write\" or \"danger-full-access\" at mode but got {other}"
            ))
        }
    };
    let workspace_root = match config.get("workspaceRoot") {
        None | Some(Value::Null) => ctx.facts().cwd.clone(),
        Some(Value::String(root)) => root.clone(),
        Some(other) => return Err(format!("expected string at workspaceRoot but got {other}")),
    };
    if !is_execution_world_path(&workspace_root) {
        return Err(
            "sandbox-policy: workspace root must be an absolute execution-world path without NUL bytes"
                .into(),
        );
    }
    let roots: Vec<String> = match config.get("additionalWritableRoots") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(roots)) => roots
            .iter()
            .map(|root| {
                root.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| format!("expected string at additionalWritableRoots but got {root}"))
            })
            .collect::<Result<_, _>>()?,
        Some(other) => {
            return Err(format!("expected array at additionalWritableRoots but got {other}"))
        }
    };
    Ok((mode, workspace_root, resolve_additional_writable_roots(&roots)?))
}

struct SandboxPolicyPlugin;

impl Plugin for SandboxPolicyPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let (default_mode, workspace_root, additional_writable_roots) = configure(ctx, &config)?;
        let service = Arc::new(SandboxPolicyService {
            ctx: ctx.clone(),
            default_mode,
            workspace_root,
            additional_writable_roots,
            registrations: Mutex::default(),
        });
        ctx.provide(
            "sandboxPolicy",
            service.clone(),
            Some(Arc::new(Bridge(Arc::downgrade(&service)))),
        )?;
        ctx.plugin(
            Arc::new(PolicyContext(Arc::downgrade(&service))),
            Value::Null,
            Default::default(),
        )?;
        Ok(())
    }
}

pub(super) fn plugin() -> Arc<dyn Plugin> {
    Arc::new(SandboxPolicyPlugin)
}

/// `ctx.get('workingDirectory')?.get(session) ?? session.header.cwd`: the
/// host `workingDirectory` service decides what a Host move changes and what
/// a Session with no recorded directory falls back to; without the service
/// the header's `cwd` is used, and a header with none is `None` (the
/// policy's own `workspaceRoot`).
fn session_directory(ctx: &Context, session: &dyn AgentHandle) -> Option<String> {
    match working_directory(ctx) {
        Some(service) => Some(service.get(session)),
        None => session.header()["cwd"].as_str().map(str::to_owned),
    }
}
