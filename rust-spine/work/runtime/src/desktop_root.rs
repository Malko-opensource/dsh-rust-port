//! The desktop's plugin-host root (desktop-on-plugin_host, stage 1).
//!
//! Design note (original 841f76d → Rust; integrator/briefs/desktop-on-plugin-host.md):
//! - apps/desktop-host/src/index.ts boots the `desktop` profile through
//!   `runProfile` (apps/cli/src/profile-boot.ts): the composed tree of the
//!   profile's bundles (dsh-base + dsh-web-app), its patch, the home patch,
//!   mounted by one Cordis loader, with `profileContext`, the launch
//!   environment and `appReady` provided by the launcher. The Rust desktop
//!   composes the same tree (`DesktopProfile`) and, here, mounts it with the
//!   spine's `plugin_host::loader::LiveLoader` on the `dsh-host` thread, as
//!   `sdk_cli` does for `dsh --profile`.
//! - Rows the Tauri shell serves itself (the Web server, the gateway and
//!   Remote controllers, the client modules) do not start in the root; they
//!   are reported as unsupported ([`SHELL_SERVED`]).
//! - `@deepseek-ai/dsh-session-persistence-jsonl` provides the store the
//!   Host already reads and its one live writer registry
//!   ([`DesktopRootParts::persistence`]), so spine Agents and the Host's
//!   readers share the writers (ask 26), and the Session host attaches to
//!   the root's Agents ([`DesktopRoot::attach_session_host`]).
//! - `profileRecomposer` is the hmr `LiveRecomposer` over the root's live
//!   loader; `appReady` fires once the shell publishes its window
//!   ([`DesktopRoot::ready`]).
use crate::desktop_profile::DesktopProfile;
use crate::mailbox::Mailbox;
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::loader::{Catalog, LiveLoader, MountReport};
use crate::plugin_host::{Context, Effect, Root, RootFacts, ServiceBridge};
use crate::plugins::hmr::live::{ComposeRows, LiveRecomposer};
use crate::plugins::hmr::{AppReady, AppReadyService, RecomposerService, APP_READY_SERVICE, RECOMPOSER_SERVICE};
use crate::plugins::session_host::SessionHost;
use crate::plugins::session_persistence_jsonl::SessionPersistence;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Packages the desktop shell serves natively; their rows do not start in
/// the plugin root. `@deepseek-ai/dsh-client-*` (WebView modules) are
/// included by prefix.
pub const SHELL_SERVED: &[&str] = &[
    "@deepseek-ai/dsh-web-app",
    "@deepseek-ai/dsh-host-webserver",
    "@deepseek-ai/dsh-host-authentication-token",
    "@deepseek-ai/dsh-host-directory-picker-auto",
    "@deepseek-ai/dsh-host-open-in-app",
    "@deepseek-ai/dsh-cordis-client-runner",
    "@deepseek-ai/dsh-api-gateway",
    "@deepseek-ai/dsh-api-remotes",
    "@deepseek-ai/dsh-api-remote-access",
    "@deepseek-ai/dsh-api-session-controller",
    "@deepseek-ai/dsh-api-workspace-controller",
    "@deepseek-ai/dsh-api-workspace-files",
    "@deepseek-ai/dsh-api-job-controller",
    "@deepseek-ai/dsh-api-settings-controller",
    "@deepseek-ai/dsh-api-terminal-controller",
    "@deepseek-ai/dsh-session-query-sqlite",
    "@deepseek-ai/dsh-workspace",
    "@deepseek-ai/dsh-schedule",
    "@deepseek-ai/dsh-jobs-local",
    "@deepseek-ai/dsh-office-kit",
];

/// Whether the desktop shell serves `name` itself.
pub fn shell_served(name: &str) -> bool {
    name.starts_with("@deepseek-ai/dsh-client-") || SHELL_SERVED.contains(&name)
}

/// The desktop's catalog: shell-served rows refused, the Session store
/// shared with the Host, every other package from the native catalog.
pub struct DesktopCatalog {
    persistence: Option<Arc<SessionPersistence>>,
}

impl Catalog for DesktopCatalog {
    fn resolve(&self, ctx: &Context, name: &str) -> Result<Arc<dyn Plugin>, String> {
        if shell_served(name) {
            return Err(format!("package {name} is served by the desktop shell"));
        }
        if crate::sdk_cli::js_host::is_local(name) {
            // Local JavaScript plugins need the packaged Node runtime
            // (follow-up: desktop JS plugin host).
            return Err(format!("package {name} has no runtime in the desktop build"));
        }
        if name == SharedPersistence::NAME {
            if let Some(persistence) = &self.persistence {
                return Ok(Arc::new(SharedPersistence(persistence.clone())));
            }
        }
        if name == crate::desktop_account::PACKAGE {
            return Ok(Arc::new(crate::desktop_account::DesktopAccountPlugin));
        }
        // Captured contributions register recorded shapes (tool schemas
        // without handlers, guidance for them): a real model must not be
        // offered them (integrator decision Q4). Interim ports keep running:
        // their narrowed runtimes have real handlers (dsh-working-directory
        // is the `workingDirectory` the subagent package injects).
        if crate::plugins::recorded_only(name) {
            return Err(format!("package {name} has only a recorded shape in this build"));
        }
        crate::plugins::ported(name).ok_or_else(|| format!("package {name} has no runtime in this build"))
    }
}


/// `@deepseek-ai/dsh-session-persistence-jsonl` over the Host's store.
struct SharedPersistence(Arc<SessionPersistence>);

impl SharedPersistence {
    const NAME: &'static str = "@deepseek-ai/dsh-session-persistence-jsonl";
}

impl Plugin for SharedPersistence {
    fn name(&self) -> &str {
        Self::NAME
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        crate::plugins::session_persistence_jsonl::provide(ctx, self.0.clone())
    }
}

struct Projected(Value);
impl ServiceBridge for Projected {
    fn project(&self) -> Option<Value> {
        Some(self.0.clone())
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

/// `appReady`: listeners registered before [`DesktopRoot::ready`] run then;
/// later ones run at once.
#[derive(Default)]
struct Readiness {
    state: Mutex<ReadyState>,
}

#[derive(Default)]
struct ReadyState {
    ready: bool,
    next: u64,
    listeners: Vec<(u64, Box<dyn FnOnce() + Send>)>,
}

impl Readiness {
    fn fire(&self) {
        let listeners = {
            let mut state = self.state.lock().unwrap();
            if state.ready {
                return;
            }
            state.ready = true;
            std::mem::take(&mut state.listeners)
        };
        for (_, listener) in listeners {
            listener();
        }
    }
}

struct SharedReadiness(Arc<Readiness>);

impl AppReady for SharedReadiness {
    fn on_ready(&self, listener: Box<dyn FnOnce() + Send>) -> Box<dyn FnOnce() + Send> {
        let id = {
            let mut state = self.0.state.lock().unwrap();
            if !state.ready {
                let id = state.next;
                state.next += 1;
                state.listeners.push((id, listener));
                Some(id)
            } else {
                drop(state);
                listener();
                None
            }
        };
        let readiness = self.0.clone();
        Box::new(move || {
            if let Some(id) = id {
                readiness.state.lock().unwrap().listeners.retain(|(entry, _)| *entry != id);
            }
        })
    }
}

/// The desktop profile as the plugin root reads it.
pub struct RootProfile {
    /// Composed rows, expressions unevaluated.
    pub rows: Vec<Value>,
    /// `file:` URL of the profile's root configuration (`ctx.baseUrl`).
    pub base_url: String,
    /// The profile directory: the Host's working directory and `profileContext.dir`.
    pub dir: PathBuf,
    /// The profile patch (`profileContext.patchPath`).
    pub patch_path: PathBuf,
    /// The bundles the profile started (`profileContext.startedBundles`).
    pub started_bundles: Vec<String>,
    /// The profile enables the segmented SQLite Session store
    /// ([`SEGMENTED_SESSIONS`]) instead of the JSONL one.
    pub segmented_sessions: bool,
}

/// The segmented SQLite Session store. The original desktop's default
/// profile (dsh-base + dsh-web-app) stores JSONL; this package has no
/// plugin-host port, so a profile that enables it is refused by the root
/// (integrator decision Q3): its writers would be a second registry over
/// the Host's Session files.
pub const SEGMENTED_SESSIONS: &str = "@deepseek-ai/dsh-session-persistence-sqlite";

impl RootProfile {
    pub fn of(profile: &DesktopProfile, home: &Path) -> Result<Self, String> {
        let dir = crate::desktop_ownership::DesktopPaths::from_home(home).profile;
        let tree = profile.tree()?;
        Ok(Self {
            segmented_sessions: tree.has_service(SEGMENTED_SESSIONS)?,
            rows: tree.rows().to_vec(),
            base_url: crate::sdk_cli::profile::file_url(
                &dir.join(crate::dump_contracts::PROFILE_ROOT_FILENAME),
            ),
            patch_path: dir.join(crate::dump_contracts::PROFILE_PATCH_FILENAME),
            started_bundles: profile.layers.iter().map(|layer| layer.package.clone()).collect(),
            dir,
        })
    }
}

/// What the desktop hands the root.
pub struct DesktopRootParts {
    pub home: PathBuf,
    pub profile: RootProfile,
    /// The Host's inherited environment (`process.env` of the original Host).
    pub env: HashMap<String, String>,
    /// The launch-environment snapshot (`launchEnvironment`), provided before
    /// any row mounts (profile-boot.ts:338-340).
    pub launch_environment: crate::launch_environment::Snapshot,
    /// `DSH_TELEMETRY_DISABLED` of the launch environment.
    pub telemetry_disabled_env: Option<String>,
    /// The `dsh-host` thread's mailbox (`hostMailbox`).
    pub mailbox: Mailbox,
    /// The Host's Session store and live writers; `None` lets the package
    /// open its own (no Host store). A SQLite-store profile is refused.
    pub persistence: Option<Arc<SessionPersistence>>,
    /// Compose the profile's rows again for hmr; `None` leaves hmr pending.
    pub compose: Option<ComposeRows>,
}

/// The mounted root.
pub struct DesktopRoot {
    ctx: Context,
    loader: Arc<LiveLoader>,
    report: MountReport,
    readiness: Arc<Readiness>,
    connection: Arc<crate::plugin_host::registries::connection::Connection>,
    effects: Mutex<Vec<Effect>>,
}

impl DesktopRoot {
    /// Mount the profile on the calling (host) thread, inside its
    /// `LocalSet`.
    pub fn mount(parts: DesktopRootParts) -> Result<Self, String> {
        crate::debug_assert_host_thread!();
        let DesktopRootParts { home, profile, env, launch_environment, telemetry_disabled_env, mailbox, persistence, compose } = parts;
        if profile.segmented_sessions {
            return Err(format!(
                "the desktop's plugin root is refused: the profile enables {SEGMENTED_SESSIONS}, which has no plugin-host port; enable @deepseek-ai/dsh-session-persistence-jsonl instead"
            ));
        }
        let ctx = Root::new(RootFacts {
            home: home.clone(),
            cwd: profile.dir.to_string_lossy().into_owned(),
            env,
            platform: crate::sdk_cli::profile::platform(),
            resolve_package: Box::new(crate::sdk_cli::profile::resolve_packaged),
        });
        ctx.provide("hostMailbox", Arc::new(mailbox), None)?;
        // apps/cli/src/profile-boot.ts:326-334. `cwd` is the Host's working
        // directory, the profile directory (host-process.ts spawns it there).
        // No packageManager: the desktop has no package installs here (follow-up).
        let mut facts = json!({
            "name": "desktop",
            "dir": profile.dir.to_string_lossy(),
            "patchPath": profile.patch_path.to_string_lossy(),
            "startedBundles": profile.started_bundles,
            "cwd": profile.dir.to_string_lossy(),
            "home": home.to_string_lossy(),
            "overlayPaths": [],
        });
        if let Some(anchor) = crate::sdk_cli::profile::resolve_packaged("@deepseek-ai/dsh/package.json") {
            facts["installAnchor"] = Value::String(anchor);
        }
        if let Some(value) = telemetry_disabled_env {
            facts["telemetryDisabledEnv"] = Value::String(value);
        }
        ctx.provide("profileContext", Arc::new(()), Some(Arc::new(Projected(facts))))?;
        ctx.provide(crate::launch_environment::CONTEXT_KEY, Arc::new(launch_environment), None)?;
        ctx.provide("loader", Arc::new(()), Some(Arc::new(Opaque)))?;
        let readiness = Arc::<Readiness>::default();
        ctx.provide(
            APP_READY_SERVICE,
            Arc::new(AppReadyService(Arc::new(SharedReadiness(readiness.clone())))),
            None,
        )?;
        // The shell's Connection (dsh-client-connection is shell-served):
        // its exact `/api` Fetch routes are registered here and dispatched
        // by the shell ([`DesktopRoot::connection`]).
        let connection = crate::plugin_host::registries::connection::Connection::new();
        ctx.provide(crate::plugin_host::registries::connection::SERVICE, connection.clone(), None)?;
        let catalog = Arc::new(DesktopCatalog { persistence });
        let (loader, report) = LiveLoader::mount(&ctx, &profile.rows, catalog, Some(&profile.base_url));
        ctx.provide("liveLoader", loader.clone(), None)?;
        if let Some(compose) = compose {
            let recomposer = LiveRecomposer::native(loader.clone(), compose);
            ctx.provide(RECOMPOSER_SERVICE, Arc::new(RecomposerService(Arc::new(recomposer))), None)?;
        }
        Ok(Self { ctx, loader, report, readiness, connection, effects: Mutex::default() })
    }

    pub fn context(&self) -> &Context {
        &self.ctx
    }

    pub fn loader(&self) -> &Arc<LiveLoader> {
        &self.loader
    }

    /// The Connection's exact Fetch routes (`connection.fetch`): the shell
    /// dispatches an `/api` request no other route claimed here, on the host
    /// thread.
    pub fn connection(&self) -> &Arc<crate::plugin_host::registries::connection::Connection> {
        &self.connection
    }

    /// Mount errors and rows that did not start.
    pub fn report(&self) -> &MountReport {
        &self.report
    }

    /// Compose `host` with the root (`SessionHost::attach_spine`): it reads
    /// `sessionPersistence` and listens to the root's Agents until the root
    /// is disposed.
    pub fn attach_session_host(&self, host: &mut SessionHost) -> Result<(), String> {
        let effects = host.attach_spine(&self.ctx)?;
        self.effects.lock().unwrap().extend(effects);
        Ok(())
    }

    /// The shell published its window (`appReady`).
    pub fn ready(&self) {
        self.readiness.fire();
    }

    /// Unload: the Session host's listeners, then every fiber, newest first.
    pub async fn dispose(&self) {
        let effects = std::mem::take(&mut *self.effects.lock().unwrap());
        for effect in effects.into_iter().rev() {
            effect.dispose();
        }
        self.ctx.dispose_all().await;
    }
}

/// hmr's recomposition for the desktop: the profile composed again from
/// its layers (`readProfilePatches('dsh', profile)`).
pub fn compose_rows() -> ComposeRows {
    Arc::new(|facts| {
        let profile = DesktopProfile::open(&facts.home)?;
        Ok(profile.tree()?.rows().to_vec())
    })
}

#[cfg(test)]
#[path = "desktop_root_tests.rs"]
mod tests;
