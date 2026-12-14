//! `@deepseek-ai/dsh-pwsh-local` (packages/shell/pwsh-local): the local
//! PowerShell executor. A call-for-call mirror of `dsh-bash-local` with its
//! own argv (`pwsh -NoLogo -NoProfile -NonInteractive -Command`, UTF-8
//! preamble), terminal overrides without `TERM`, `pwsh-local:` messages, and
//! the executable resolution of `resolve.ts`.
use super::bash_local::{ArgvSource, BashConfig, LocalBashExecutor};
use super::shell::{ShellExecRequest, ShellExecSpec, ShellExecution, ShellExecutor, ShellService};
use super::subprocess::{ErrorValue, Rejection, SubprocessService};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::{BoxFuture, Context};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// `ENV_OVERRIDES` of pwsh-local.
pub const PWSH_ENV_OVERRIDES: [(&str, &str); 3] = [("NO_COLOR", "1"), ("PAGER", "cat"), ("GIT_PAGER", "cat")];

/// `ENCODING_PREAMBLE`.
pub const ENCODING_PREAMBLE: &str = "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false); $OutputEncoding = [System.Text.UTF8Encoding]::new($false); ";

/// `path.join` with Windows separators (the candidates are Windows paths).
fn win_join(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts.iter().filter(|part| !part.is_empty()) {
        if !out.is_empty() && !out.ends_with(['\\', '/']) {
            out.push('\\');
        }
        out.push_str(part);
    }
    out.replace('/', "\\")
}

/// A Windows environment read (`process.env.NAME` is case-insensitive there):
/// the exact name first, then any spelling of it.
fn env_value<'a>(env: &'a HashMap<String, String>, name: &str) -> Option<&'a str> {
    env.get(name)
        .or_else(|| {
            env.iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value)
        })
        .map(String::as_str)
}

/// `candidatePwshPaths(env)`.
pub fn candidate_pwsh_paths(env: &HashMap<String, String>) -> Vec<String> {
    let program_files = env_value(env, "ProgramFiles").unwrap_or("C:\\Program Files");
    let system_root = env_value(env, "SystemRoot").unwrap_or("C:\\Windows");
    let mut candidates = vec![win_join(&[program_files, "PowerShell", "7", "pwsh.exe"])];
    for entry in env_value(env, "PATH").unwrap_or("").split(';') {
        let trimmed = entry.trim();
        let trimmed = trimmed.strip_prefix('"').unwrap_or(trimmed);
        let trimmed = trimmed.strip_suffix('"').unwrap_or(trimmed);
        if trimmed.is_empty() {
            continue;
        }
        candidates.push(win_join(&[trimmed, "pwsh.exe"]));
    }
    candidates.push(win_join(&[system_root, "System32", "WindowsPowerShell", "v1.0", "powershell.exe"]));
    candidates
}

fn candidate_exists(candidate: &str) -> bool {
    std::fs::symlink_metadata(candidate)
        .is_ok_and(|meta| meta.file_type().is_file() || meta.file_type().is_symlink())
}

/// `resolvePwshPath(configured, env, platform)`.
pub fn resolve_pwsh_path(configured: Option<&str>, env: &HashMap<String, String>, windows: bool) -> String {
    if let Some(configured) = configured.filter(|configured| !configured.is_empty()) {
        return configured.to_owned();
    }
    if windows {
        if let Some(found) = candidate_pwsh_paths(env).into_iter().find(|candidate| candidate_exists(candidate)) {
            return found;
        }
    }
    "pwsh".into()
}

/// The local PowerShell executor (`PwshLocalExecutor`).
#[derive(Clone)]
pub struct PwshLocalExecutor {
    inner: LocalBashExecutor,
    /// Declared `pwshPath` and its resolution, re-resolved when the declaration changes.
    pwsh_path: Arc<Mutex<(Option<String>, String)>>,
}

impl PwshLocalExecutor {
    pub fn new(subprocess: Arc<SubprocessService>, config: BashConfig, pwsh_path: Option<String>) -> Self {
        let env: HashMap<String, String> = std::env::vars().collect();
        let resolved = resolve_pwsh_path(pwsh_path.as_deref(), &env, cfg!(windows));
        Self {
            inner: LocalBashExecutor::with_identity(
                subprocess,
                config,
                "pwsh-local",
                "BASH_TIMEOUT",
                &PWSH_ENV_OVERRIDES,
            ),
            pwsh_path: Arc::new(Mutex::new((pwsh_path, resolved))),
        }
    }

    /// The resolved executable (`pwshPath`).
    pub fn pwsh_path(&self) -> String {
        self.pwsh_path.lock().unwrap().1.clone()
    }

    /// Change the declared executable (the original's volatile `pwshPath`).
    pub fn set_pwsh_path(&self, declared: Option<String>) {
        let mut state = self.pwsh_path.lock().unwrap();
        if state.0 != declared {
            let env: HashMap<String, String> = std::env::vars().collect();
            state.1 = resolve_pwsh_path(declared.as_deref(), &env, cfg!(windows));
            state.0 = declared;
        }
    }

    /// `argv(spec)`.
    pub fn argv(&self, spec: &ShellExecSpec) -> Vec<String> {
        vec![
            self.pwsh_path(),
            "-NoLogo".into(),
            "-NoProfile".into(),
            "-NonInteractive".into(),
            "-Command".into(),
            format!("{ENCODING_PREAMBLE}{}", spec.command),
        ]
    }

    pub fn executor(&self) -> &LocalBashExecutor {
        &self.inner
    }
}

impl ShellExecutor for PwshLocalExecutor {
    fn resolve(&self, request: ShellExecRequest) -> Result<ShellExecSpec, ErrorValue> {
        self.inner.resolve_request(request)
    }

    fn execute(&self, spec: ShellExecSpec) -> BoxFuture<'static, Result<ShellExecution, Rejection>> {
        let this = self.clone();
        Box::pin(async move {
            let argv = this.argv(&spec);
            this.inner.execute_argv(spec, ArgvSource::Argv(argv), None, None).await
        })
    }
}

/// The executor of a `pwsh-local` config (`pwshPath` plus the local knobs).
pub fn executor_from_config(subprocess: Arc<SubprocessService>, config: &Value) -> Result<PwshLocalExecutor, String> {
    let pwsh_path = match config.get("pwshPath") {
        None | Some(Value::Null) => None,
        Some(Value::String(path)) => Some(path.clone()),
        Some(other) => return Err(format!("expected string at pwshPath but got {other}")),
    };
    let bash = BashConfig::from_value(config, BashConfig::default())?;
    Ok(PwshLocalExecutor::new(subprocess, bash, pwsh_path))
}

struct PwshLocalPlugin;

impl Plugin for PwshLocalPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-pwsh-local"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["subprocess"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let subprocess = ctx
            .get::<SubprocessService>("subprocess")
            .ok_or("the subprocess service is unavailable")?;
        let executor = executor_from_config(subprocess, &config)?;
        let service = Arc::new(ShellService(Arc::new(executor)));
        ctx.provide("shell", service.clone(), Some(ShellService::bridge(&service)))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-pwsh-local").then(|| Arc::new(PwshLocalPlugin) as Arc<dyn Plugin>)
}

#[cfg(test)]
mod tests {
    // packages/shell/pwsh-local/tests (resolve and argv)
    use super::*;

    #[test]
    fn lists_windows_candidates_in_order() {
        let env: HashMap<String, String> = [
            ("ProgramFiles".to_owned(), "D:\\PF".to_owned()),
            ("Path".to_owned(), "C:\\a; \"C:\\b c\" ;;".to_owned()),
        ]
        .into();
        assert_eq!(
            candidate_pwsh_paths(&env),
            vec![
                "D:\\PF\\PowerShell\\7\\pwsh.exe",
                "C:\\a\\pwsh.exe",
                "C:\\b c\\pwsh.exe",
                "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe",
            ]
        );
        assert_eq!(resolve_pwsh_path(Some("/opt/pwsh"), &env, true), "/opt/pwsh");
        assert_eq!(resolve_pwsh_path(Some(""), &env, false), "pwsh");
        assert_eq!(resolve_pwsh_path(None, &env, false), "pwsh");
    }

    #[test]
    fn builds_the_command_argv_and_resolves_with_its_own_prefix() {
        let executor = PwshLocalExecutor::new(
            Arc::new(SubprocessService(super::super::subprocess::LocalSubprocess::new())),
            BashConfig {
                timeout_ms: -1.0,
                ..BashConfig::default()
            },
            Some("pwsh-test".into()),
        );
        let spec = ShellExecSpec {
            command: "Get-Date".into(),
            workdir: "/".into(),
            timeout_ms: 1.0,
            on_expiry: super::super::shell::Expiry::Kill,
            stdout_max_bytes: 1.0,
            signal: None,
            stdin: None,
            env: None,
            dsh_env: None,
            sandbox_policy: None,
        };
        assert_eq!(
            executor.argv(&spec),
            vec![
                "pwsh-test".to_owned(),
                "-NoLogo".into(),
                "-NoProfile".into(),
                "-NonInteractive".into(),
                "-Command".into(),
                format!("{ENCODING_PREAMBLE}Get-Date"),
            ]
        );
        assert_eq!(
            executor
                .resolve(ShellExecRequest {
                    command: "x".into(),
                    ..ShellExecRequest::default()
                })
                .unwrap_err()
                .message,
            "pwsh-local: timeoutMs must be a positive finite number"
        );
        executor.set_pwsh_path(None);
        assert_eq!(executor.pwsh_path(), if cfg!(windows) { executor.pwsh_path() } else { "pwsh".into() });
    }
}
