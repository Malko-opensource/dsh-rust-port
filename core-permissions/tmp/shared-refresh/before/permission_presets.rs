//! `@deepseek-ai/dsh-permission-presets` (packages/interaction/permission-presets):
//! the `permissionPresets` service — user-facing presets over the
//! independent sandbox-mode and approval-policy knobs. A switch records the
//! selected preset (`permission/preset`), then writes each changed knob
//! through its canonical setter. New agents get every missing permission
//! fact pinned at creation. The write side ships as the `/permission`
//! command and the `set` Remote (here [`PermissionPresetService::set_preset`]).
use super::sandbox::SandboxMode;
use super::sandbox_policy::set_sandbox_mode;
use super::session_log::{self, Fold};
use super::user_approval::{set_approval_policy, ApprovalPolicy, ApprovalService};
use super::{js_trim, shell_sandbox_mode, JsCall};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::AgentCreated;
use crate::plugin_host::registries::commands::{
    CommandDefinition, CommandInvocation, CommandResult, Commands,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context, Effect, Event, ServiceBridge};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

pub const PACKAGE: &str = "@deepseek-ai/dsh-permission-presets";

/// The derived not-a-preset current value (`CUSTOM_PRESET`).
pub const CUSTOM_PRESET: &str = "custom";
/// The Auto review integration's preset (`AUTO_PRESET`).
pub const AUTO_PRESET: &str = "auto";

/// One preset's knob bundle and optional presentation (`PresetSpec`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetSpec {
    pub sandbox: SandboxMode,
    pub approval: ApprovalPolicy,
    pub name: Option<String>,
    pub description: Option<String>,
}

impl PresetSpec {
    pub fn to_json(&self) -> Value {
        let mut out = Map::new();
        out.insert("sandbox".into(), self.sandbox.as_str().into());
        out.insert("approval".into(), self.approval.as_str().into());
        if let Some(name) = &self.name {
            out.insert("name".into(), name.clone().into());
        }
        if let Some(description) = &self.description {
            out.insert("description".into(), description.clone().into());
        }
        Value::Object(out)
    }
}

/// The fixed Auto bundle (`AUTO_PRESET_SPEC`).
fn auto_spec() -> PresetSpec {
    PresetSpec {
        sandbox: SandboxMode::DangerFullAccess,
        approval: ApprovalPolicy::Ask,
        name: None,
        description: None,
    }
}

/// The `permissions` unit's knob state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnobState {
    pub preset: Option<String>,
    pub sandbox: Option<SandboxMode>,
    pub approval: Option<ApprovalPolicy>,
    /// Whether the log contains a constructor-seed boundary.
    pub seeded: bool,
}

pub(crate) struct PermissionFold;

impl Fold for PermissionFold {
    type State = KnobState;
    const KINDS: &'static [&'static str] = &[
        "permission/preset",
        "sandbox/mode",
        "approval/policy",
        "session/end-seed",
    ];
    fn apply(state: &mut KnobState, event: &Value) {
        let data = &event["data"];
        match event["type"].as_str() {
            Some("permission/preset") => {
                if let Some(preset) = data["preset"].as_str() {
                    state.preset = Some(preset.to_owned());
                }
            }
            Some("sandbox/mode") => {
                if let Some(mode) = data["mode"].as_str().and_then(SandboxMode::parse) {
                    state.sandbox = Some(mode);
                }
            }
            Some("approval/policy") => {
                if let Some(policy) = data["policy"].as_str().and_then(ApprovalPolicy::parse) {
                    state.approval = Some(policy);
                }
            }
            Some("session/end-seed") => state.seeded = true,
            _ => {}
        }
    }
}

/// `permission-presets/catalog-changed` (emit, payload-free, non-vetoing).
/// A listener may finish synchronously (a ready future) or asynchronously;
/// an `Err` or a panic, immediate or later, is contained and logged. The
/// emitter never waits for a pending listener.
pub struct CatalogChanged;
impl Event for CatalogChanged {
    const NAME: &'static str = "permission-presets/catalog-changed";
    type Listener = dyn Fn() -> BoxFuture<'static, Result<(), String>> + Send + Sync;
}

fn panic_text(panic: &(dyn std::any::Any + Send)) -> String {
    panic
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).to_owned()))
        .unwrap_or_default()
}

/// A refused `set` Remote call (`RemoteError`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteError {
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for RemoteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

fn bad_request(message: impl Into<String>) -> RemoteError {
    RemoteError {
        code: "gateway/bad-request",
        message: message.into(),
    }
}

/// A per-Session gate, reentrant on its owning thread.
#[derive(Default)]
struct SwitchGate {
    /// The owning thread and its nesting depth.
    owner: Mutex<Option<(std::thread::ThreadId, usize)>>,
    released: std::sync::Condvar,
}

struct SwitchGuard<'a>(&'a SwitchGate);

impl SwitchGate {
    fn enter(&self) -> SwitchGuard<'_> {
        let me = std::thread::current().id();
        let mut owner = self.owner.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        loop {
            match owner.as_mut() {
                None => {
                    *owner = Some((me, 1));
                    break;
                }
                Some((thread, depth)) if *thread == me => {
                    *depth += 1;
                    break;
                }
                Some(_) => {
                    owner = self.released.wait(owner).unwrap_or_else(|poisoned| poisoned.into_inner());
                }
            }
        }
        SwitchGuard(self)
    }
}

impl Drop for SwitchGuard<'_> {
    fn drop(&mut self) {
        let mut owner = self.0.owner.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((_, depth)) = owner.as_mut() {
            *depth -= 1;
            if *depth == 0 {
                *owner = None;
                self.0.released.notify_one();
            }
        }
    }
}

/// Synchronous admission gate of the Auto integration.
pub type AutoAdmit = Arc<dyn Fn() -> Result<(), String> + Send + Sync>;

/// The `permissionPresets` service.
pub struct PermissionPresetService {
    ctx: Context,
    presets: Vec<(String, PresetSpec)>,
    configured_default: Option<String>,
    inferred_default: String,
    auto_admit: Mutex<Option<(u64, AutoAdmit)>>,
    /// Per-Session switch gates: one switch's knob writes never interleave
    /// with another thread's on the same Session. A nested switch on the
    /// owning thread (from the admission callback or a synchronous append
    /// observer) re-enters, as the original's synchronous nesting does.
    switches: Mutex<HashMap<String, Arc<SwitchGate>>>,
}

impl PermissionPresetService {
    fn approval_default(&self) -> ApprovalPolicy {
        self.ctx
            .get::<ApprovalService>("approval")
            .map_or(ApprovalPolicy::Ask, |approval| approval.policy)
    }

    fn sandbox_default(&self) -> Option<SandboxMode> {
        shell_sandbox_mode(&self.ctx)
    }

    fn auto(&self) -> Option<AutoAdmit> {
        self.auto_admit
            .lock()
            .unwrap()
            .as_ref()
            .map(|(_, admit)| admit.clone())
    }

    /// The advertised names: configured entries in declaration order, then
    /// Auto while its integration is live.
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.presets.iter().map(|(name, _)| name.clone()).collect();
        if self.auto().is_some() {
            names.push(AUTO_PRESET.into());
        }
        names
    }

    fn spec_of(&self, name: &str) -> Option<PresetSpec> {
        self.presets
            .iter()
            .find(|(entry, _)| entry == name)
            .map(|(_, spec)| spec.clone())
            .or_else(|| (name == AUTO_PRESET && self.auto().is_some()).then(auto_spec))
    }

    /// Resolve an available preset's bundle (`resolve`).
    pub fn resolve(&self, name: &str) -> Result<PresetSpec, String> {
        self.spec_of(name).ok_or_else(|| self.unknown_preset(name))
    }

    fn unknown_preset(&self, name: &str) -> String {
        format!(
            "permission: unknown preset \"{name}\" (known: {})",
            self.names().join(", ")
        )
    }

    /// The client option for an available preset or `custom` (`optionOf`).
    pub fn option_of(&self, name: &str) -> Result<Value, String> {
        if name == CUSTOM_PRESET {
            return Ok(json!({
                "value": CUSTOM_PRESET,
                "name": "Custom",
                "description": "Current sandbox and approval settings do not match a preset.",
            }));
        }
        let spec = self.resolve(name)?;
        let mut option = json!({"value": name, "name": spec.name.clone().unwrap_or_else(|| name.to_owned())});
        if let Some(description) = spec.description {
            option["description"] = description.into();
        }
        Ok(option)
    }

    /// The process-level catalog (the `catalog` Remote).
    pub fn catalog(&self) -> Result<Value, String> {
        let options = self
            .names()
            .iter()
            .map(|name| self.option_of(name))
            .collect::<Result<Vec<_>, _>>()?;
        let default_options = self
            .presets
            .iter()
            .map(|(name, _)| self.option_of(name))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(json!({
            "options": options,
            "defaultOptions": default_options,
            "defaultPreset": self.default_preset()?,
        }))
    }

    /// The default for future sessions (`defaultPreset`).
    pub fn default_preset(&self) -> Result<String, String> {
        let name = self
            .configured_default
            .clone()
            .unwrap_or_else(|| self.inferred_default.clone());
        if !self.presets.iter().any(|(entry, _)| *entry == name) {
            return Err(format!("permission: unknown default preset \"{name}\""));
        }
        Ok(name)
    }

    fn state(&self, session: &AgentRef) -> Result<KnobState, String> {
        session_log::fold::<PermissionFold>(session.as_ref())
    }

    /// The preset matching the effective knobs, or `custom` (`current`).
    pub fn current(&self, session: &AgentRef) -> Result<String, String> {
        Ok(self.derive(&self.state(session)?))
    }

    /// `derive`: a still-matching last selection wins bundle ties; a selected
    /// Auto also matches `never`; otherwise the first configured match.
    pub fn derive(&self, state: &KnobState) -> String {
        let sandbox = state.sandbox.or_else(|| self.sandbox_default());
        let approval = state.approval.unwrap_or_else(|| self.approval_default());
        let matches = |spec: &PresetSpec| Some(spec.sandbox) == sandbox && spec.approval == approval;
        if let Some(preset) = &state.preset {
            let spec = self.spec_of(preset);
            if spec.as_ref().is_some_and(matches) {
                return preset.clone();
            }
            if preset == AUTO_PRESET
                && spec.as_ref().is_some_and(|spec| Some(spec.sandbox) == sandbox)
                && approval == ApprovalPolicy::Never
            {
                return AUTO_PRESET.into();
            }
        }
        for (name, spec) in &self.presets {
            if matches(spec) {
                return name.clone();
            }
        }
        CUSTOM_PRESET.into()
    }

    /// Record a changed preset, then update each changed knob through its
    /// own setter (`set`); the approval knob is written directly.
    pub fn set(&self, session: &AgentRef, name: &str) -> Result<(), String> {
        let target = session.clone();
        self.apply(session, name, &move |policy| {
            set_approval_policy(&target, policy).map(drop)
        })
    }

    /// `set` for a caller holding the live agent: the approval knob goes
    /// through `approval.setPolicy`, which queues the model-visible notice
    /// (the `/permission` command's path).
    pub fn set_with_notice(&self, agent: &AgentRef, name: &str) -> Result<(), String> {
        let approval = self
            .ctx
            .get::<ApprovalService>("approval")
            .ok_or("the approval service is unavailable")?;
        let target = agent.clone();
        self.apply(agent, name, &move |policy| approval.set_policy(&target, policy))
    }

    fn apply(
        &self,
        session: &AgentRef,
        name: &str,
        set_approval: &dyn Fn(ApprovalPolicy) -> Result<(), String>,
    ) -> Result<(), String> {
        // Auto's bundle and its admission gate come from one lookup, so an
        // integration registering or unloading mid-switch can never pair the
        // Auto bundle with no admission. ("auto" cannot name a configured
        // preset, so it never resolves through the table.)
        let (spec, admit) = if name == AUTO_PRESET {
            let admit = self.auto().ok_or_else(|| self.unknown_preset(name))?;
            (auto_spec(), Some(admit))
        } else {
            (self.resolve(name)?, None)
        };
        let gate = self.switch_gate(&session.id());
        let _switching = gate.enter();
        // Outside the catalog mutex: the gate may call back into this service.
        if let Some(admit) = admit {
            admit()?;
        }
        let knobs = self.state(session)?;
        let current = self.derive(&knobs);
        if current != name {
            session.append("permission/preset", json!({"preset": name}), None, false)?;
        }
        if Some(spec.sandbox) != knobs.sandbox.or_else(|| self.sandbox_default()) {
            set_sandbox_mode(session, spec.sandbox)?;
        }
        if spec.approval != knobs.approval.unwrap_or_else(|| self.approval_default()) {
            set_approval(spec.approval)?;
        }
        Ok(())
    }

    fn switch_gate(&self, session_id: &str) -> Arc<SwitchGate> {
        let mut switches = self.switches.lock().unwrap();
        switches.retain(|_, gate| Arc::strong_count(gate) > 1);
        switches.entry(session_id.to_owned()).or_default().clone()
    }

    /// Switch one live Session by id (the `set` Remote). Unknown presets and
    /// Sessions this process does not hold live are refused without writing.
    pub fn set_preset(&self, session_id: &str, preset: &str) -> Result<Value, RemoteError> {
        let session = session_log::live_session(&self.ctx, session_id)
            .ok_or_else(|| bad_request(format!("permission: no live session \"{session_id}\"")))?;
        self.set(&session, preset).map_err(bad_request)?;
        let current = self.current(&session).map_err(bad_request)?;
        Ok(json!({"currentValue": current}))
    }

    /// Publish the fixed current-session Auto preset for the caller's effect
    /// lifetime (`registerAuto`).
    pub fn register_auto(self: &Arc<Self>, caller: &Context, admit: AutoAdmit) -> Result<Effect, String> {
        let key = {
            let mut slot = self.auto_admit.lock().unwrap();
            if slot.is_some() {
                return Err("permission: preset \"auto\" is already registered".into());
            }
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let key = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            *slot = Some((key, admit));
            key
        };
        let this = Arc::downgrade(self);
        let effect = caller.effect(move || {
            if let Some(this) = this.upgrade() {
                let removed = {
                    let mut slot = this.auto_admit.lock().unwrap();
                    let ours = slot.as_ref().is_some_and(|(entry, _)| *entry == key);
                    if ours {
                        *slot = None;
                    }
                    ours
                };
                if removed {
                    this.emit_catalog_changed();
                }
            }
        });
        match effect {
            Ok(effect) => {
                self.emit_catalog_changed();
                Ok(effect)
            }
            Err(error) => {
                *self.auto_admit.lock().unwrap() = None;
                Err(error)
            }
        }
    }

    fn emit_catalog_changed(&self) {
        let warn = |ctx: &Context, failure: String| {
            ctx.warn(format!("permission: catalog-changed listener failed: {failure}"));
        };
        for listener in self.ctx.listeners::<CatalogChanged>() {
            let started = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut returned = listener();
                let mut task = std::task::Context::from_waker(std::task::Waker::noop());
                match std::future::Future::poll(returned.as_mut(), &mut task) {
                    std::task::Poll::Ready(result) => (Some(result), None),
                    std::task::Poll::Pending => (None, Some(returned)),
                }
            }));
            match started {
                Err(panic) => warn(&self.ctx, panic_text(panic.as_ref())),
                Ok((Some(Err(error)), _)) => warn(&self.ctx, error),
                Ok((Some(Ok(())), _)) | Ok((None, None)) => {}
                Ok((None, Some(pending))) => {
                    let ctx = self.ctx.clone();
                    match tokio::runtime::Handle::try_current() {
                        Ok(runtime) => {
                            let running = runtime.spawn(pending);
                            runtime.spawn(async move {
                                match running.await {
                                    Ok(Ok(())) => {}
                                    Ok(Err(error)) => warn(&ctx, error),
                                    Err(join) if join.is_panic() => {
                                        warn(&ctx, panic_text(join.into_panic().as_ref()))
                                    }
                                    Err(join) => warn(&ctx, join.to_string()),
                                }
                            });
                        }
                        Err(_) => warn(&ctx, "no async runtime to complete the listener".into()),
                    }
                }
            }
        }
    }

    /// Fill every missing permission fact during agent creation
    /// (`pinInitialPermission`).
    pub fn pin_initial_permission(&self, session: &AgentRef) -> Result<(), String> {
        let state = self.state(session)?;
        if state.preset.as_deref() == Some(AUTO_PRESET) {
            let admit = self.auto().ok_or(
                "permission: cannot restore preset \"auto\" without its active integration",
            )?;
            admit()?;
        }
        if state.preset.is_none() && state.sandbox.is_none() && state.approval.is_none() && !state.seeded {
            let name = self.default_preset()?;
            let spec = self.resolve(&name)?;
            session.append("permission/preset", json!({"preset": name}), None, false)?;
            set_sandbox_mode(session, spec.sandbox)?;
            set_approval_policy(session, spec.approval)?;
            return Ok(());
        }
        let effective = self.derive(&state);
        if state.preset.is_none() && effective != CUSTOM_PRESET {
            session.append("permission/preset", json!({"preset": effective}), None, false)?;
        }
        if state.sandbox.is_none() {
            let mode = self
                .sandbox_default()
                .ok_or("permission: the mounted bash executor does not confine (no sandboxMode)")?;
            set_sandbox_mode(session, mode)?;
        }
        if state.approval.is_none() {
            set_approval_policy(session, self.approval_default())?;
        }
        Ok(())
    }
}

/// `ctx.permissionPresets` for expressions and JavaScript plugins.
struct Bridge(Weak<PermissionPresetService>);

impl ServiceBridge for Bridge {
    fn project(&self) -> Option<Value> {
        let service = self.0.upgrade()?;
        let mut view = json!({"names": service.names()});
        if let Ok(default) = service.default_preset() {
            view["defaultPreset"] = default.into();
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
            let service = service.ok_or("the permissionPresets service is unavailable")?;
            let call = JsCall::new(&caller, "permissionPresets", &method, &args);
            let text = |index: usize| args.get(index).and_then(Value::as_str).unwrap_or_default().to_owned();
            match method.as_str() {
                "catalog" => service.catalog(),
                "set" if args.len() == 1 && args[0].is_object() => {
                    let request = &args[0];
                    service
                        .set_preset(
                            request["sessionId"].as_str().unwrap_or_default(),
                            request["preset"].as_str().unwrap_or_default(),
                        )
                        .map_err(|error| error.message)
                }
                "set" => {
                    let session = call.agent(args.first())?;
                    service.set(&session, &text(1)).map(|()| Value::Null)
                }
                "current" => Ok(service.current(&call.agent(args.first())?)?.into()),
                "resolve" => service.resolve(&text(0)).map(|spec| spec.to_json()),
                "optionOf" => service.option_of(&text(0)),
                _ => Err(call.unavailable()),
            }
        })
    }
}

/// The `/permission` command, registered while `commands` is present.
struct PermissionCommand(Weak<PermissionPresetService>);

impl Plugin for PermissionCommand {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-permission-presets#commands"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["commands"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let commands = ctx
            .get::<Commands>("commands")
            .ok_or("the commands service is unavailable")?;
        let service = self.0.clone();
        commands.register(
            ctx,
            CommandDefinition {
                definition_id: Some(PACKAGE.into()),
                name: "permission".into(),
                description: "Switch the permission preset (sandbox mode + approval policy)".into(),
                accepts_attachments: false,
                record_input: true,
                handler: Arc::new(move |invocation: CommandInvocation| {
                    let service = service.upgrade();
                    Box::pin(async move {
                        let service = service.ok_or("the permissionPresets service is unavailable")?;
                        let agent = invocation.agent;
                        let name = js_trim(&invocation.raw_input).to_owned();
                        let names = service.names().join(", ");
                        if name.is_empty() {
                            let current = service.current(&agent)?;
                            return Ok(CommandResult::Success {
                                text: Some(format!("current preset {current} (available: {names})")),
                                source_event_seq: None,
                            });
                        }
                        if !service.names().contains(&name) {
                            return Ok(CommandResult::Error {
                                text: format!("unknown preset \"{name}\" (available: {names})"),
                            });
                        }
                        service.set_with_notice(&agent, &name)?;
                        Ok(CommandResult::Success {
                            text: Some(format!("preset {name}")),
                            source_event_seq: None,
                        })
                    }) as BoxFuture<'static, Result<CommandResult, String>>
                }),
            },
        )?;
        Ok(())
    }
}

fn parse_spec(name: &str, value: &Value) -> Result<PresetSpec, String> {
    let field = |key: &str| value.get(key).filter(|value| !value.is_null());
    let sandbox = field("sandbox")
        .and_then(Value::as_str)
        .and_then(SandboxMode::parse)
        .ok_or_else(|| format!("expected \"read-only\", \"workspace-write\" or \"danger-full-access\" at presets.{name}.sandbox"))?;
    let approval = field("approval")
        .and_then(Value::as_str)
        .and_then(ApprovalPolicy::parse)
        .ok_or_else(|| format!("expected \"ask\" or \"never\" at presets.{name}.approval"))?;
    let text = |key: &str| -> Result<Option<String>, String> {
        match field(key) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(other) => Err(format!("expected string at presets.{name}.{key} but got {other}")),
        }
    };
    Ok(PresetSpec {
        sandbox,
        approval,
        name: text("name")?,
        description: text("description")?,
    })
}

fn default_table() -> Vec<(String, PresetSpec)> {
    vec![
        (
            "workspace-write".into(),
            PresetSpec {
                sandbox: SandboxMode::WorkspaceWrite,
                approval: ApprovalPolicy::Ask,
                name: Some("workspace-write".into()),
                description: Some("Write inside the workspace and permitted temporary directories; wider retries require approval.".into()),
            },
        ),
        (
            "danger-full-access".into(),
            PresetSpec {
                sandbox: SandboxMode::DangerFullAccess,
                approval: ApprovalPolicy::Never,
                name: Some("danger-full-access".into()),
                description: Some("Full file access without approval prompts.".into()),
            },
        ),
    ]
}

struct PresetsPlugin;

impl Plugin for PresetsPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["shell", "approval", "agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let presets = match config.get("presets") {
            None | Some(Value::Null) => default_table(),
            Some(Value::Object(table)) => table
                .iter()
                .map(|(name, value)| Ok((name.clone(), parse_spec(name, value)?)))
                .collect::<Result<Vec<_>, String>>()?,
            Some(other) => return Err(format!("expected object at presets but got {other}")),
        };
        let configured_default = match config.get("defaultPreset") {
            None | Some(Value::Null) => None,
            Some(Value::String(name)) => Some(name.clone()),
            Some(other) => return Err(format!("expected string at defaultPreset but got {other}")),
        };
        if presets.iter().any(|(name, _)| name == CUSTOM_PRESET) {
            return Err(format!("permission: \"{CUSTOM_PRESET}\" is reserved for the derived not-a-preset state and cannot name a table entry"));
        }
        if presets.iter().any(|(name, _)| name == AUTO_PRESET) {
            return Err(format!(
                "permission: \"{AUTO_PRESET}\" is reserved and cannot name a configured preset"
            ));
        }
        if shell_sandbox_mode(ctx).is_none() {
            return Err("permission: the mounted bash executor does not confine (no sandboxMode) — presets bundle a sandbox mode, so composing this plugin over an unconfined executor is a misconfiguration".into());
        }
        let mut service = PermissionPresetService {
            ctx: ctx.clone(),
            presets,
            configured_default,
            inferred_default: String::new(),
            auto_admit: Mutex::default(),
            switches: Mutex::default(),
        };
        service.inferred_default = service.derive(&KnobState::default());
        let default = service
            .configured_default
            .clone()
            .unwrap_or_else(|| service.inferred_default.clone());
        if default == CUSTOM_PRESET {
            return Err("permission: composed sandbox and approval defaults match no preset; configure defaultPreset explicitly".into());
        }
        service.resolve(&default)?;
        let service = Arc::new(service);
        ctx.provide(
            "permissionPresets",
            service.clone(),
            Some(Arc::new(Bridge(Arc::downgrade(&service)))),
        )?;
        let pin = Arc::downgrade(&service);
        ctx.on_prepend::<AgentCreated>(Arc::new(move |agent: AgentRef| {
            let service = pin.upgrade();
            Box::pin(async move {
                match service {
                    Some(service) => service.pin_initial_permission(&agent),
                    None => Ok(()),
                }
            })
        }))?;
        // Agents already live at mount are pinned now (`ctx.agents.list()`).
        for agent in session_log::live_agents(ctx) {
            service.pin_initial_permission(&agent)?;
        }
        ctx.plugin(
            Arc::new(PermissionCommand(Arc::downgrade(&service))),
            Value::Null,
            Default::default(),
        )?;
        Ok(())
    }
}

pub(super) fn plugin() -> Arc<dyn Plugin> {
    Arc::new(PresetsPlugin)
}
