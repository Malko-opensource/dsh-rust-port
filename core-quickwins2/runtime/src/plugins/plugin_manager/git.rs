//! git-transport.ts (`sshGitSpec`, `chooseGitTransport`) and
//! github-connection.ts (`checkGithubConnection`, `checkGitConnection`):
//! read-only `git ls-remote` probes before pnpm starts.
use super::install_failure::{classify_install_failure, InstallFailureFacts};
use super::install_spec::{strip_user_info, ParsedInstallSpec};
use super::operations::scrubbed_parent_env;
use super::process::{self, Bounds, Spawn};
use crate::plugin_host::registries::Signal;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

static HTTP_GIT_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:git\+)?https?://").unwrap());
static GIT_PLUS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^git\+").unwrap());

/// The hosts `hosted-git-info` knows, for which pnpm tries HTTPS and SSH itself.
const HOSTED: [&str; 5] = ["github.com", "gitlab.com", "bitbucket.org", "gist.github.com", "git.sr.ht"];

/// `hostedGitInfo.fromUrl(spec) !== undefined` for an http(s) Git URL.
fn hosted(url: &url::Url) -> bool {
    let host = url.host_str().unwrap_or_default().to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    HOSTED.contains(&host) && url.path_segments().is_some_and(|segments| segments.filter(|s| !s.is_empty()).count() >= if host == "gist.github.com" { 1 } else { 2 })
}

/// `sshGitSpec(spec)`.
pub fn ssh_git_spec(spec: &ParsedInstallSpec) -> Option<String> {
    let ParsedInstallSpec::Git { spec, .. } = spec else { return None };
    if !HTTP_GIT_URL.is_match(spec) {
        return None;
    }
    let url = url::Url::parse(&GIT_PLUS.replace(spec, "")).ok()?;
    if hosted(&url) || !url.username().is_empty() || url.password().is_some() || url.query().is_some() {
        return None;
    }
    let hash = spec.find('#').map_or("", |at| &spec[at..]);
    Some(format!("git+ssh://git@{}{}{hash}", url.host_str().unwrap_or_default(), url.path()))
}

fn git_env(extra: &[(String, String)], askpass_config: bool) -> Vec<(String, String)> {
    let mut env = scrubbed_parent_env();
    let mut set = |key: &str, value: &str| {
        env.retain(|(k, _)| k != key);
        env.push((key.into(), value.into()));
    };
    for (key, value) in extra {
        set(key, value);
    }
    set("LC_ALL", "C");
    set("GIT_TERMINAL_PROMPT", "0");
    if askpass_config {
        set("GCM_INTERACTIVE", "never");
    }
    set("GIT_ASKPASS", "");
    set("SSH_ASKPASS", "");
    set("SSH_ASKPASS_REQUIRE", "never");
    env
}

/// `readable(repository, dir, options)`.
async fn readable(repository: &str, dir: &Path, timeout_ms: u64, signal: &Signal, env: &[(String, String)]) -> bool {
    let outcome = process::run(
        Spawn {
            program: "git".into(),
            args: ["-c", "core.askPass=", "ls-remote", "--exit-code", "--", repository, "HEAD"].map(String::from).to_vec(),
            cwd: dir.into(),
            env: git_env(env, true),
            capture: false,
            group: true,
        },
        Bounds { timeout: Some(Duration::from_millis(timeout_ms)), signal: Some(signal.clone()), kill_hard: true, ..Default::default() },
        |_, _| Ok(()),
        |_| Ok(()),
    )
    .await;
    !outcome.failed()
}

/// `chooseGitTransport(spec, dir, options)`.
pub async fn choose_git_transport(spec: &ParsedInstallSpec, dir: &Path, timeout_ms: u64, signal: &Signal, env: &[(String, String)]) -> String {
    let Some(ssh) = ssh_git_spec(spec) else { return spec.spec().to_owned() };
    let strip = |value: &str| {
        let value = GIT_PLUS.replace(value, "").into_owned();
        value.split('#').next().unwrap_or(&value).to_owned()
    };
    if readable(&strip(spec.spec()), dir, timeout_ms, signal, env).await {
        return spec.spec().to_owned();
    }
    if *signal.borrow() || !readable(&strip(&ssh), dir, timeout_ms, signal, env).await {
        return spec.spec().to_owned();
    }
    ssh
}

/// A failed check: its `PackageResult` and the command line it ran (`GithubConnectionFailure`).
#[derive(Clone, Debug)]
pub struct ConnectionFailure {
    pub argv: Vec<String>,
    pub result: Map<String, Value>,
}

impl ConnectionFailure {
    pub fn kind(&self) -> &str {
        self.result.get("kind").and_then(Value::as_str).unwrap_or_default()
    }
    pub fn output(&self) -> &str {
        self.result.get("output").and_then(Value::as_str).unwrap_or_default()
    }
}

/// `checkGithubConnection(spec, dir, options)`.
pub async fn check_github_connection(
    spec: &ParsedInstallSpec,
    dir: &Path,
    timeout_ms: u64,
    output_bytes: usize,
    signal: &Signal,
    env: &[(String, String)],
) -> Result<Option<ConnectionFailure>, String> {
    let ParsedInstallSpec::Git { host, .. } = spec else { return Ok(None) };
    let host = host.to_lowercase();
    let host = host.split(':').next().unwrap_or(&host);
    if host != "github.com" && !host.ends_with(".github.com") {
        return Ok(None);
    }
    check_git_connection(spec, dir, timeout_ms, output_bytes, signal, env).await
}

/// `checkGitConnection(spec, dir, options)`.
pub async fn check_git_connection(
    spec: &ParsedInstallSpec,
    dir: &Path,
    timeout_ms: u64,
    output_bytes: usize,
    signal: &Signal,
    env: &[(String, String)],
) -> Result<Option<ConnectionFailure>, String> {
    static SHORTHAND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:github|gitlab|bitbucket|gist):").unwrap());
    let ParsedInstallSpec::Git { spec, host } = spec else { return Ok(None) };
    let without_hash = spec.split('#').next().unwrap_or(spec);
    let repository = SHORTHAND.replace(without_hash, format!("https://{host}/").as_str()).into_owned();
    let repository = GIT_PLUS.replace(&repository, "").into_owned();
    let log_root = dir.join(".plugin-manager").join("logs");
    std::fs::create_dir_all(&log_root).map_err(|e| super::io_message(&e, "mkdir", &log_root))?;
    let log_dir = tempfile::Builder::new()
        .prefix("github-connection-")
        .rand_bytes(6)
        .tempdir_in(&log_root)
        .map_err(|e| super::io_message(&e, "mkdtemp", &log_root))?
        .keep();
    let log_path = log_dir.join("git.log");
    let argv: Vec<String> = ["git", "-c", "credential.helper=", "ls-remote", "--", &repository, "HEAD"].map(String::from).to_vec();
    let recorded: Vec<String> = argv.iter().map(|a| strip_user_info(a)).collect();
    let outcome = process::run(
        Spawn { program: argv[0].clone(), args: argv[1..].to_vec(), cwd: dir.into(), env: git_env(env, false), capture: true, group: true },
        Bounds { timeout: Some(Duration::from_millis(timeout_ms)), signal: Some(signal.clone()), kill_hard: true, ..Default::default() },
        |_, _| Ok(()),
        |_| Ok(()),
    )
    .await;
    let mut log = outcome.stderr.clone();
    if !outcome.failed() {
        let _ = std::fs::write(&log_path, &log);
        return Ok(None);
    }
    if outcome.timed_out {
        log.extend_from_slice(format!("dsh: connection to {host} timed out after {timeout_ms}ms\n").as_bytes());
    }
    if log.is_empty() {
        let command = argv.join(" ");
        log.extend_from_slice(outcome.short_message(&command, "git").as_bytes());
    }
    std::fs::write(&log_path, &log).map_err(|e| super::io_message(&e, "open", &log_path))?;
    let size = log.len();
    let tail = &log[size - size.min(output_bytes)..];
    let output = String::from_utf8_lossy(tail).into_owned();
    let mut result = Map::new();
    result.insert("exitCode".into(), json!(outcome.exit_code.unwrap_or(if outcome.spawn_code == Some("ENOENT") { 127 } else { 1 })));
    result.insert("output".into(), json!(output));
    result.insert("truncated".into(), json!(size > output_bytes));
    result.insert("logPath".into(), json!(log_path.to_string_lossy()));
    result.insert("kind".into(), json!(classify_install_failure(&InstallFailureFacts { log: &output, timed_out: outcome.timed_out, cause_code: None })));
    if outcome.timed_out {
        result.insert("timedOut".into(), json!(true));
    }
    Ok(Some(ConnectionFailure { argv: recorded, result }))
}

#[cfg(all(test, unix))]
mod tests;
