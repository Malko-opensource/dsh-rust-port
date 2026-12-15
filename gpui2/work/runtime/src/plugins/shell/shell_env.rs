//! `@deepseek-ai/dsh-shell-env` (packages/shell/shell-env): the `shellEnv`
//! registry of trusted per-execution `DSH_*` variables the model-facing shell
//! tools inject. Built-in facts belong to the registry; plugins register
//! further declared facts whose registration is withdrawn with their fiber.
use super::subprocess::DSH_ENV_PREFIX;
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{Context, Effect, ServiceBridge};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const DSH_HOME_ENV: &str = "DSH_HOME";
const DSH_SHELL_KEY: &str = "DSH_SHELL";
const DSH_SESSION_ID_KEY: &str = "DSH_SESSION_ID";
const DSH_PROFILE_KEY: &str = "DSH_PROFILE";
const DSH_PROFILE_DIR_KEY: &str = "DSH_PROFILE_DIR";
const DSH_INSTALL_DIR_KEY: &str = "DSH_INSTALL_DIR";
const DSH_NODE_EXECUTABLE_KEY: &str = "DSH_NODE_EXECUTABLE";
const RESERVED: [&str; 7] = [
    DSH_HOME_ENV,
    DSH_SHELL_KEY,
    DSH_SESSION_ID_KEY,
    DSH_PROFILE_KEY,
    DSH_PROFILE_DIR_KEY,
    DSH_INSTALL_DIR_KEY,
    DSH_NODE_EXECUTABLE_KEY,
];

/// A machine-routable failure (`ShellEnvError`, `SHELL_ENV_CONTRIBUTION_INVALID`).
#[derive(Clone, Debug, PartialEq)]
pub struct ShellEnvError {
    pub message: String,
    pub code: &'static str,
}

/// The calling execution a contributor resolves for (`ToolExecution`'s relevant part).
#[derive(Clone)]
pub struct ShellEnvExecution {
    pub agent: Option<AgentRef>,
    pub call_id: String,
    pub name: String,
}

/// Values a contributor returns: `None` for a non-string value.
pub type Resolved = BTreeMap<String, Option<String>>;

/// A plugin contribution (`BashEnvContributor`).
pub struct BashEnvContributor {
    pub name: String,
    /// Declared key → description.
    pub variables: BTreeMap<String, String>,
    pub resolve: Arc<dyn Fn(&ShellEnvExecution) -> Resolved + Send + Sync>,
}

/// One enumerable declaration (`BashEnvVariableInfo`).
#[derive(Clone, Debug, PartialEq)]
pub struct BashEnvVariableInfo {
    pub contributor: String,
    pub description: String,
    pub key: String,
}

/// The launcher-provided profile facts (`ctx.profileContext`).
#[derive(Clone, Debug)]
pub struct ProfileFacts {
    pub name: String,
    pub dir: String,
    pub install_anchor: String,
}

#[derive(Default)]
struct Registrations {
    contributors: BTreeMap<String, Arc<BashEnvContributor>>,
    key_owners: BTreeMap<String, String>,
}

/// `ctx.shellEnv` (`ShellEnvRegistry`).
pub struct ShellEnvRegistry {
    dsh_home: String,
    /// The Node executable fact, absent in a single-executable application.
    node_executable: Option<String>,
    profile: Mutex<Option<Arc<dyn Fn() -> Option<ProfileFacts> + Send + Sync>>>,
    state: Arc<Mutex<Registrations>>,
}

fn valid_suffix(suffix: &str) -> bool {
    let mut chars = suffix.chars();
    matches!(chars.next(), Some('A'..='Z'))
        && chars.all(|c| matches!(c, 'A'..='Z' | '0'..='9' | '_'))
}

/// `String.prototype.localeCompare` on the ASCII names these keys use.
fn locale_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    let fold = |text: &str| text.to_lowercase();
    fold(left).cmp(&fold(right)).then_with(|| right.cmp(left))
}

impl ShellEnvRegistry {
    pub fn new(dsh_home: String, node_executable: Option<String>) -> Self {
        Self {
            dsh_home,
            node_executable,
            profile: Mutex::default(),
            state: Arc::default(),
        }
    }

    /// Read profile facts at collection time (`ctx.get('profileContext')`).
    pub fn set_profile_source(&self, source: Arc<dyn Fn() -> Option<ProfileFacts> + Send + Sync>) {
        *self.profile.lock().unwrap() = Some(source);
    }

    fn check(&self, contributor: &BashEnvContributor) -> Result<(), String> {
        let state = self.state.lock().unwrap();
        if contributor.name.trim().is_empty() {
            return Err("bash env contributor name must be non-empty".into());
        }
        if state.contributors.contains_key(&contributor.name) {
            return Err(format!(
                "bash env contributor \"{}\" is already registered",
                contributor.name
            ));
        }
        for (key, description) in &contributor.variables {
            if !key.starts_with(DSH_ENV_PREFIX) || !valid_suffix(&key[DSH_ENV_PREFIX.len()..]) {
                return Err(format!(
                    "bash env contributor \"{}\" declared invalid key \"{key}\"",
                    contributor.name
                ));
            }
            if RESERVED.contains(&key.as_str()) {
                return Err(format!(
                    "bash env contributor \"{}\" cannot own reserved key \"{key}\"",
                    contributor.name
                ));
            }
            if description.trim().is_empty() {
                return Err(format!(
                    "bash env contributor \"{}\" must describe \"{key}\"",
                    contributor.name
                ));
            }
            if let Some(owner) = state.key_owners.get(key) {
                return Err(format!(
                    "bash env key \"{key}\" is already owned by contributor \"{owner}\"; contributor \"{}\" cannot also own it",
                    contributor.name
                ));
            }
        }
        Ok(())
    }

    /// Register one contributor, withdrawn with `ctx`'s fiber (`register`).
    pub fn register(&self, ctx: &Context, contributor: BashEnvContributor) -> Result<Effect, String> {
        self.check(&contributor)?;
        let name = contributor.name.clone();
        let keys: Vec<String> = contributor.variables.keys().cloned().collect();
        {
            let mut state = self.state.lock().unwrap();
            for key in &keys {
                state.key_owners.insert(key.clone(), name.clone());
            }
            state.contributors.insert(name.clone(), Arc::new(contributor));
        }
        let weak = Arc::downgrade(&self.state);
        let withdraw = move || {
            if let Some(state) = weak.upgrade() {
                let mut state = state.lock().unwrap();
                state.contributors.remove(&name);
                for key in &keys {
                    state.key_owners.remove(key);
                }
            }
        };
        let undo = withdraw.clone();
        ctx.effect(withdraw).inspect_err(|_| undo())
    }

    /// Build the trusted `DSH_*` snapshot for one execution (`collect`), sorted by key.
    pub fn collect(&self, execution: &ShellEnvExecution) -> Result<BTreeMap<String, String>, ShellEnvError> {
        let mut values: BTreeMap<String, String> = BTreeMap::new();
        values.insert(DSH_HOME_ENV.into(), self.dsh_home.clone());
        values.insert(DSH_SHELL_KEY.into(), "1".into());
        if let Some(node) = &self.node_executable {
            values.insert(DSH_NODE_EXECUTABLE_KEY.into(), node.clone());
        }
        if let Some(agent) = &execution.agent {
            values.insert(DSH_SESSION_ID_KEY.into(), agent.id());
        }
        let profile = self.profile.lock().unwrap().clone().and_then(|source| source());
        if let Some(profile) = profile {
            values.insert(DSH_PROFILE_KEY.into(), profile.name);
            values.insert(DSH_PROFILE_DIR_KEY.into(), profile.dir);
            let anchor = Path::new(&profile.install_anchor);
            let dir = anchor
                .parent()
                .map_or_else(|| ".".into(), |parent| parent.to_string_lossy().into_owned());
            values.insert(
                DSH_INSTALL_DIR_KEY.into(),
                if dir.is_empty() { ".".into() } else { dir },
            );
        }
        let mut contributors: Vec<Arc<BashEnvContributor>> =
            self.state.lock().unwrap().contributors.values().cloned().collect();
        contributors.sort_by(|left, right| locale_cmp(&left.name, &right.name));
        for contributor in contributors {
            for (key, value) in (contributor.resolve)(execution) {
                if !contributor.variables.contains_key(&key) {
                    return Err(ShellEnvError {
                        message: format!(
                            "bash env contributor \"{}\" returned undeclared key \"{key}\"",
                            contributor.name
                        ),
                        code: "SHELL_ENV_CONTRIBUTION_INVALID",
                    });
                }
                let Some(value) = value else {
                    return Err(ShellEnvError {
                        message: format!(
                            "bash env contributor \"{}\" returned a non-string value for \"{key}\"",
                            contributor.name
                        ),
                        code: "SHELL_ENV_CONTRIBUTION_INVALID",
                    });
                };
                values.insert(key, value);
            }
        }
        Ok(values)
    }

    /// Enumerate plugin-contributed declarations sorted by key (`list`).
    pub fn list(&self) -> Vec<BashEnvVariableInfo> {
        let state = self.state.lock().unwrap();
        let mut out: Vec<BashEnvVariableInfo> = state
            .contributors
            .values()
            .flat_map(|contributor| {
                contributor
                    .variables
                    .iter()
                    .map(|(key, description)| BashEnvVariableInfo {
                        contributor: contributor.name.clone(),
                        description: description.clone(),
                        key: key.clone(),
                    })
            })
            .collect();
        out.sort_by(|left, right| locale_cmp(&left.key, &right.key));
        out
    }
}

/// `resolveDshHome(configured)`: configured path, else `$DSH_HOME`, else `~/.dsh`.
pub fn resolve_dsh_home(home: &Path, configured: Option<&str>, env: Option<&str>) -> Result<String, String> {
    crate::home_paths::resolve_home(
        home,
        configured.map(Path::new),
        env.map(Path::new),
    )
    .map(|path: PathBuf| path.to_string_lossy().into_owned())
}

struct Opaque;
impl ServiceBridge for Opaque {}

fn profile_facts(ctx: &Context) -> Option<ProfileFacts> {
    let bridge = ctx.bridge("profileContext")?;
    let value = bridge.project()?;
    Some(ProfileFacts {
        name: value.get("name")?.as_str()?.to_owned(),
        dir: value.get("dir")?.as_str()?.to_owned(),
        install_anchor: value.get("installAnchor")?.as_str()?.to_owned(),
    })
}

struct ShellEnvPlugin;

impl Plugin for ShellEnvPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-shell-env"
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let configured = match config.get("dshHome") {
            None | Some(Value::Null) => None,
            Some(Value::String(home)) => Some(home.clone()),
            Some(other) => return Err(format!("expected string at dshHome but got {other}")),
        };
        let facts = ctx.facts();
        let dsh_home = resolve_dsh_home(
            &facts.home,
            configured.as_deref(),
            facts.env.get(DSH_HOME_ENV).map(String::as_str),
        )?;
        // The native runtime is a single executable: no Node executable fact.
        let registry = ShellEnvRegistry::new(dsh_home, None);
        let lookup = ctx.clone();
        registry.set_profile_source(Arc::new(move || profile_facts(&lookup)));
        ctx.provide("shellEnv", Arc::new(registry), Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-shell-env").then(|| Arc::new(ShellEnvPlugin) as Arc<dyn Plugin>)
}

#[cfg(test)]
mod tests {
    // packages/shell/shell-env/tests/shell-env.spec.ts
    use super::*;

    fn execution() -> ShellEnvExecution {
        ShellEnvExecution {
            agent: None,
            call_id: "call-1".into(),
            name: "bash".into(),
        }
    }

    fn contributor(name: &str, keys: &[(&str, &str)], values: &[(&str, Option<&str>)]) -> BashEnvContributor {
        let values: Resolved = values
            .iter()
            .map(|(key, value)| ((*key).to_owned(), value.map(str::to_owned)))
            .collect();
        BashEnvContributor {
            name: name.into(),
            variables: keys
                .iter()
                .map(|(key, description)| ((*key).to_owned(), (*description).to_owned()))
                .collect(),
            resolve: Arc::new(move |_| values.clone()),
        }
    }

    fn root() -> Context {
        crate::plugin_host::Root::new(crate::plugin_host::RootFacts {
            home: "/home/test".into(),
            cwd: "/".into(),
            env: Default::default(),
            platform: "linux",
            resolve_package: Box::new(|_| None),
        })
    }

    #[test]
    fn collects_unconditional_facts_and_profile_facts() {
        let registry = ShellEnvRegistry::new("/home/test/.dsh".into(), None);
        let values = registry.collect(&execution()).unwrap();
        assert_eq!(
            values.into_iter().collect::<Vec<_>>(),
            vec![
                ("DSH_HOME".to_owned(), "/home/test/.dsh".to_owned()),
                ("DSH_SHELL".to_owned(), "1".to_owned())
            ]
        );
        registry.set_profile_source(Arc::new(|| {
            Some(ProfileFacts {
                name: "sdk".into(),
                dir: "/profiles/sdk".into(),
                install_anchor: "/opt/dsh/bin/dsh".into(),
            })
        }));
        let values = registry.collect(&execution()).unwrap();
        assert_eq!(values["DSH_PROFILE"], "sdk");
        assert_eq!(values["DSH_PROFILE_DIR"], "/profiles/sdk");
        assert_eq!(values["DSH_INSTALL_DIR"], "/opt/dsh/bin");
    }

    #[test]
    fn resolves_dsh_home_from_override_env_or_default() {
        // Absolute paths on each platform: `path.win32.resolve` would give a
        // rooted `/home/test` the current drive.
        #[cfg(unix)]
        let (home, dsh, custom, configured) = ("/home/test", "/home/test/.dsh", "/custom", "/configured");
        #[cfg(windows)]
        let (home, dsh, custom, configured) = (r"C:\home\test", r"C:\home\test\.dsh", r"C:\custom", r"C:\configured");
        let home = Path::new(home);
        assert_eq!(resolve_dsh_home(home, None, None).unwrap(), dsh);
        assert_eq!(resolve_dsh_home(home, None, Some(custom)).unwrap(), custom);
        assert_eq!(resolve_dsh_home(home, Some(configured), Some(custom)).unwrap(), configured);
    }

    #[test]
    fn registration_rules_and_contributed_values() {
        let ctx = root();
        let registry = ShellEnvRegistry::new("/h".into(), None);
        registry
            .register(&ctx, contributor("b", &[("DSH_B", "b fact"), ("DSH_C", "c fact")], &[("DSH_B", Some("1"))]))
            .unwrap();
        let values = registry.collect(&execution()).unwrap();
        assert_eq!(values["DSH_B"], "1");
        assert!(!values.contains_key("DSH_C"));
        let duplicate = registry.register(&ctx, contributor("a", &[("DSH_B", "again")], &[]));
        assert_eq!(
            duplicate.err().unwrap(),
            "bash env key \"DSH_B\" is already owned by contributor \"b\"; contributor \"a\" cannot also own it"
        );
        assert_eq!(
            registry.register(&ctx, contributor("b", &[], &[])).err().unwrap(),
            "bash env contributor \"b\" is already registered"
        );
        assert_eq!(
            registry.register(&ctx, contributor(" ", &[], &[])).err().unwrap(),
            "bash env contributor name must be non-empty"
        );
        assert_eq!(
            registry.register(&ctx, contributor("x", &[("DSH_lower", "d")], &[])).err().unwrap(),
            "bash env contributor \"x\" declared invalid key \"DSH_lower\""
        );
        assert_eq!(
            registry.register(&ctx, contributor("x", &[("DSH_HOME", "d")], &[])).err().unwrap(),
            "bash env contributor \"x\" cannot own reserved key \"DSH_HOME\""
        );
        assert_eq!(
            registry.register(&ctx, contributor("x", &[("DSH_X", " ")], &[])).err().unwrap(),
            "bash env contributor \"x\" must describe \"DSH_X\""
        );
        assert_eq!(registry.list().len(), 2);
    }

    #[test]
    fn rejects_undeclared_and_non_string_values_and_disposes_registrations() {
        let ctx = root();
        let registry = ShellEnvRegistry::new("/h".into(), None);
        let effect = registry
            .register(&ctx, contributor("u", &[("DSH_U", "u")], &[("DSH_V", Some("1"))]))
            .unwrap();
        let error = registry.collect(&execution()).unwrap_err();
        assert_eq!(error.message, "bash env contributor \"u\" returned undeclared key \"DSH_V\"");
        assert_eq!(error.code, "SHELL_ENV_CONTRIBUTION_INVALID");
        effect.dispose();
        assert!(registry.list().is_empty());
        registry
            .register(&ctx, contributor("n", &[("DSH_N", "n")], &[("DSH_N", None)]))
            .unwrap();
        assert_eq!(
            registry.collect(&execution()).unwrap_err().message,
            "bash env contributor \"n\" returned a non-string value for \"DSH_N\""
        );
    }
}
