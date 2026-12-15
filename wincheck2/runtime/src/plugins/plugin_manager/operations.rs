//! packages/boot/plugin-manager/src/operations.ts, the service side the
//! running manager uses: `runProfilePnpm` (execution `service`, captured
//! output, the pre-install compatibility lookup, the post-install
//! compatibility and `expected` checks with restoration, the run record and
//! the silence bound), `viewProfilePackage`, `readProfileRegistry`,
//! `registryArguments` and `saveManifest`. The CLI execution
//! (`runPluginCommand`, inherited descriptors, `activateNewBundles`) belongs
//! to `dsh plugin` and is not ported here.
use super::failure::Failure;
use super::install_spec::{parse_install_spec, ParsedInstallSpec};
use super::process::{self, Bounds, Spawn, Stream};
use super::profile::{self, read_manifest, Row};
use super::registry::Registry;
use super::run_tree::{await_tree_gone, leads_own_group, tree_alive, RunTree, RunTreeInternals};
use crate::plugin_host::registries::Signal;
use serde_json::{json, Map, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How long the pipes keep draining after their process exited.
const DRAIN_AFTER_EXIT_MS: u64 = 2_000;
/// Bound on a pre-install registry lookup when the caller names none.
const LOOKUP_TIMEOUT_MS: u64 = 20_000;

/// The package manager the profile runs (`profile.packageManager`, or the
/// configured `pnpmCommand`).
#[derive(Clone, Debug, Default)]
pub struct PackageManager {
    pub command: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

/// `PackageOperationOptions` of a service run.
pub struct RunOptions<'a> {
    pub manager: &'a PackageManager,
    pub signal: Option<Signal>,
    pub output_bytes: usize,
    pub on_output: &'a mut (dyn FnMut(&str, Stream) + Send),
    pub idle_timeout_ms: Option<u64>,
    pub lookup_timeout_ms: Option<u64>,
    pub expected: Option<(String, String)>,
}

/// `PackageResult` before `kind` is added by the manager.
pub type PackageResult = Map<String, Value>;

/// The service environment: the scrubbed parent environment, then the
/// application's own (`{ ...scrubbedParentEnv(), ...options.env }`).
pub fn service_env(extra: &[(String, String)]) -> Vec<(String, String)> {
    let mut env = scrubbed_parent_env();
    for (key, value) in extra {
        env.retain(|(k, _)| k != key);
        env.push((key.clone(), value.clone()));
    }
    env
}

/// `scrubbedParentEnv()`: the ambient environment minus credential-shaped
/// (`KEY`, `PASSWORD`, `SECRET`, `TOKEN`) and `DSH_*` names.
/// DEDUP at integration: copy of `plugins::shell::subprocess::scrubbed_parent_env` (not mounted in the shared crate yet).
pub fn scrubbed_parent_env() -> Vec<(String, String)> {
    std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .filter(|(key, _)| {
            let upper = key.to_uppercase();
            !["KEY", "PASSWORD", "SECRET", "TOKEN"].iter().any(|word| upper.contains(word)) && !upper.starts_with("DSH_")
        })
        .collect()
}

/// `anchorPathSpec(argument, cwd)`.
pub fn anchor_path_spec(argument: &str, cwd: &str) -> String {
    use regex::Regex;
    use std::sync::LazyLock;
    static PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^((?:file|link):)?(\.{1,2}(?:[/\\][\s\S]*)?)$").unwrap());
    match PATH.captures(argument) {
        Some(caps) => format!(
            "{}{}",
            caps.get(1).map_or("", |m| m.as_str()),
            super::install_spec::node_resolve(cwd, &caps[2])
        ),
        None => argument.to_owned(),
    }
}

/// `registryArguments(registry)`.
pub fn registry_arguments(registry: &Registry) -> Vec<String> {
    registry.as_ref().map(|url| vec![format!("--registry={url}")]).unwrap_or_default()
}

/// `saveManifest(dir, manifest)`.
pub fn save_manifest(dir: &Path, manifest: &Value) -> Result<(), Failure> {
    let mut text = serde_json::to_string_pretty(manifest).map_err(|e| Failure::Other(e.to_string()))?;
    text.push('\n');
    let path = dir.join("package.json");
    crate::atomic_write::write_file_atomic(&path, text.as_bytes(), 0o600, None)
        .map_err(|e| Failure::Other(super::io_message(&e, "open", &path)))
}

fn optional_file(path: &Path) -> Result<Option<String>, Failure> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Failure::Other(super::io_message(&error, "open", path))),
    }
}

fn run_record_path(dir: &Path) -> PathBuf {
    dir.join(".plugin-manager").join("run.json")
}

/// `recordRun(dir, tree)`; a failed write fails the run.
fn record_run(dir: &Path, tree: RunTree) -> Result<(), String> {
    if tree.pid.is_none() {
        return Ok(());
    }
    let text = format!("{}\n", serde_json::to_string(&tree).expect("run tree"));
    let path = run_record_path(dir);
    crate::atomic_write::write_file_atomic(&path, text.as_bytes(), 0o600, Some(0o700)).map_err(|e| super::io_message(&e, "open", &path))
}

/// Removes the run record however the run ends (the original's `finally`).
struct RecordGuard(PathBuf);

impl Drop for RecordGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// `activeRecordedRun(dir)`: the diagnostic of a still-active recorded run.
async fn active_recorded_run(dir: &Path) -> Result<Option<String>, Failure> {
    let path = run_record_path(dir);
    let Some(text) = optional_file(&path)? else { return Ok(None) };
    let tree = serde_json::from_str::<Value>(&text).ok().and_then(|value| {
        let pid = value.get("pid")?.as_f64()?;
        let grouped = value.get("grouped")?.as_bool()?;
        (pid.fract() == 0.0 && pid > 0.0 && pid <= 9007199254740991.0).then_some(RunTree { pid: Some(pid as i64), grouped })
    });
    let Some(tree) = tree else {
        return Ok(Some(format!(
            "dsh: {} does not name a package run; delete it once no earlier package operation is still running in this profile\n",
            path.display()
        )));
    };
    await_tree_gone(tree, RunTreeInternals::default()).await;
    if tree_alive(tree, &mut RunTreeInternals::default()) {
        let pid = tree.pid.unwrap_or_default();
        return Ok(Some(format!(
            "dsh: process {pid}, started by an earlier package operation whose own process ended, is still running in this profile; wait for it or stop it, then retry. If process {pid} is not that package run, delete {}.\n",
            path.display()
        )));
    }
    match std::fs::remove_file(&path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(Failure::Other(super::io_message(&error, "rm", &path))),
        _ => Ok(None),
    }
}

/// Direct dependencies in pnpm's fields (`directDependencies`).
fn direct_dependencies(manifest: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    for field in ["devDependencies", "dependencies", "optionalDependencies"] {
        if let Some(map) = manifest.get(field).and_then(Value::as_object) {
            for (key, value) in map {
                out.insert(key.clone(), value.clone());
            }
        }
    }
    out
}

/// Package specs an install command names explicitly (`namedSpecs`).
fn named_specs(args: &[String]) -> Vec<String> {
    let Some(index) = args.iter().position(|a| !a.starts_with('-')) else { return Vec::new() };
    if !matches!(args[index].as_str(), "add" | "install" | "i") {
        return Vec::new();
    }
    args[index + 1..].iter().filter(|a| !a.starts_with('-')).cloned().collect()
}

/// The manifests of the plugin rows a bundle contributes (`bundleComponentManifests`).
fn bundle_component_manifests(manifest: &Value, package_dir: &Path, profile_dir: &Path) -> Result<Vec<Value>, String> {
    let Some(bundle) = manifest.pointer("/dsh/bundle") else { return Ok(Vec::new()) };
    let patches = local_bundle_patches(package_dir, bundle)?;
    let inserts: Vec<Row> = patches.into_iter().filter(|patch| patch.contains_key("insert")).collect();
    let mut names: Vec<String> = Vec::new();
    fn visit(rows: &[Value], names: &mut Vec<String>) {
        for row in rows {
            if crate::profile_tree::truthy(row.get("group")) {
                if let Some(children) = row.get("config").and_then(Value::as_array) {
                    visit(children, names);
                }
            }
            let Some(name) = row.get("name").and_then(Value::as_str) else { continue };
            if name.starts_with('.') || name.starts_with('/') || name.contains(':') {
                continue;
            }
            let parts: Vec<&str> = name.split('/').collect();
            let take = if name.starts_with('@') { 2 } else { 1 };
            let package = parts[..take.min(parts.len())].join("/");
            if !names.contains(&package) {
                names.push(package);
            }
        }
    }
    visit(&profile::compose_entries(&inserts)?, &mut names);
    let mut manifests = Vec::new();
    for name in names {
        let Ok(dir) = profile::resolve_bundle_dir(&name, profile_dir) else { continue };
        manifests.push(dir.manifest()?);
    }
    Ok(manifests)
}

/// `bundlePatchPaths(dir, bundle).flatMap(loadOverlayPatches)` for a package directory.
pub fn local_bundle_patches(dir: &Path, bundle: &Value) -> Result<Vec<Row>, String> {
    let paths: Vec<&str> = match &bundle["patch"] {
        Value::String(path) => vec![path.as_str()],
        Value::Array(items) => items
            .iter()
            .map(Value::as_str)
            .collect::<Option<_>>()
            .ok_or("dsh.bundle.patch must be a file path or a list of file paths")?,
        _ => return Err("dsh.bundle.patch must be a file path or a list of file paths".into()),
    };
    let mut patches = Vec::new();
    for path in paths {
        let file = PathBuf::from(super::install_spec::node_resolve(&dir.to_string_lossy(), path));
        patches.extend(crate::profile_preflight::patch_inputs::load_overlay_patches("dsh", &file).map_err(|e| e.to_string())?);
    }
    Ok(patches)
}

/// One `pnpm view` answer (`PackageViewResult`).
#[derive(Debug, Default, Clone)]
pub struct PackageViewResult {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    /// The failure to start pnpm: message and code.
    pub cause: Option<(String, Option<&'static str>)>,
}

fn strip_final_newline(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let text = text.strip_suffix('\n').unwrap_or(&text);
    text.strip_suffix('\r').unwrap_or(text).to_owned()
}

/// `viewProfilePackage(dir, spec, options)`.
pub async fn view_profile_package(
    dir: &Path,
    spec: &str,
    manager: &PackageManager,
    fields: &[&str],
    registry: &Registry,
    timeout_ms: u64,
    signal: Option<Signal>,
) -> PackageViewResult {
    let mut args = manager.args.clone();
    args.extend(["view".to_owned(), spec.to_owned()]);
    args.extend(fields.iter().map(|f| f.to_string()));
    args.push("--json".into());
    args.extend(registry_arguments(registry));
    args.push("--config.fetch-retries=0".into());
    let outcome = process::run(
        Spawn { program: manager.command.clone(), args: args.clone(), cwd: dir.into(), env: service_env(&manager.env), capture: true, group: false },
        Bounds { timeout: Some(Duration::from_millis(timeout_ms)), signal, ..Default::default() },
        |_, _| Ok(()),
        |_| Ok(()),
    )
    .await;
    let cause = (outcome.exit_code.is_none() && !outcome.timed_out && !outcome.cancelled).then(|| {
        let command = std::iter::once(manager.command.clone()).chain(args).collect::<Vec<_>>().join(" ");
        (outcome.short_message(&command, &manager.command), outcome.spawn_code)
    });
    PackageViewResult {
        exit_code: outcome.exit_code,
        stdout: strip_final_newline(&outcome.stdout),
        stderr: strip_final_newline(&outcome.stderr),
        timed_out: outcome.timed_out,
        cause,
    }
}

/// `readProfileRegistry(dir, options)`.
pub async fn read_profile_registry(dir: &Path, manager: &PackageManager, timeout_ms: u64) -> Option<String> {
    let mut args = manager.args.clone();
    args.extend(["config", "get", "registry"].map(String::from));
    let outcome = process::run(
        Spawn { program: manager.command.clone(), args, cwd: dir.into(), env: service_env(&manager.env), capture: true, group: false },
        Bounds { timeout: Some(Duration::from_millis(timeout_ms)), ..Default::default() },
        |_, _| Ok(()),
        |_| Ok(()),
    )
    .await;
    if outcome.exit_code != Some(0) {
        return None;
    }
    let stdout = strip_final_newline(&outcome.stdout);
    let trimmed = super::install_spec::js_trim(&stdout);
    let last = trimmed.rsplit_once('\n').map_or(trimmed, |(_, last)| last);
    let answer = super::install_spec::js_trim(last);
    super::registry::REGISTRY_URL.is_match(answer).then(|| answer.to_owned())
}

/// `namedSpecManifest`: the manifest a named spec would install, without installing it.
async fn named_spec_manifest(dir: &Path, spec: &str, manager: &PackageManager, signal: Option<Signal>, lookup_timeout_ms: Option<u64>, flags: &[String]) -> Result<Option<Value>, String> {
    match parse_install_spec(spec).map_err(|e| e.message())? {
        ParsedInstallSpec::Path { path, .. } => {
            let file = Path::new(&path).join("package.json");
            if !file.exists() {
                return Ok(None);
            }
            let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
            serde_json::from_str(&text).map(Some).map_err(|e| e.to_string())
        }
        ParsedInstallSpec::Registry { spec, .. } => {
            let mut args = manager.args.clone();
            args.extend(["view", &spec, "name", "version", "engines", "peerDependencies", "--json"].map(String::from));
            args.extend(flags.iter().cloned());
            args.push("--config.fetch-retries=0".into());
            let outcome = process::run(
                Spawn {
                    program: manager.command.clone(),
                    args,
                    cwd: dir.into(),
                    env: service_env(&manager.env),
                    capture: true,
                    group: false,
                },
                Bounds {
                    timeout: Some(Duration::from_millis(lookup_timeout_ms.unwrap_or(LOOKUP_TIMEOUT_MS))),
                    signal,
                    ..Default::default()
                },
                |_, _| Ok(()),
                |_| Ok(()),
            )
            .await;
            if outcome.exit_code != Some(0) {
                return Ok(None);
            }
            let value: Value = serde_json::from_str(&strip_final_newline(&outcome.stdout)).map_err(|e| e.to_string())?;
            Ok(Some(match value {
                Value::Array(mut items) => items.pop().unwrap_or(Value::Null),
                other => other,
            }))
        }
        _ => Ok(None),
    }
}

/// The bounded diagnostic output a run keeps (the tail of `outputBytes`).
struct Output {
    bytes: Vec<u8>,
    truncated: bool,
    limit: usize,
}

impl Output {
    fn append(&mut self, chunk: &[u8]) {
        self.bytes.extend_from_slice(chunk);
        if self.bytes.len() > self.limit {
            self.truncated = true;
            let cut = self.bytes.len() - self.limit;
            self.bytes.drain(..cut);
        }
    }
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }
}

/// `runProfilePnpm(context, args, options)` with execution `service`, in the
/// profile directory `dir`, `cwd` anchoring relative specs. The caller holds
/// the profile lock.
pub async fn run_profile_pnpm(dir: &Path, cwd: &str, args: &[String], options: RunOptions<'_>) -> Result<PackageResult, Failure> {
    let active = active_recorded_run(dir).await?;
    let log_root = dir.join(".plugin-manager").join("logs");
    crate::atomic_write::mkdir(&log_root, Some(0o700)).map_err(|e| Failure::Other(super::io_message(&e, "mkdir", &log_root)))?;
    let log_dir = tempfile::Builder::new()
        .prefix("operation-")
        .rand_bytes(6)
        .tempdir_in(&log_root)
        .map_err(|e| Failure::Other(super::io_message(&e, "mkdtemp", &log_root)))?
        .keep();
    let log_path = log_dir.join("pnpm.log");
    let mut log = open_log(&log_path)?;
    let mut output = Output { bytes: Vec::new(), truncated: false, limit: options.output_bytes };
    let log_path_text = log_path.to_string_lossy().into_owned();
    let result = |exit_code: i32, output: &Output, extra: Map<String, Value>| {
        let mut out = Map::new();
        out.insert("exitCode".into(), json!(exit_code));
        out.insert("output".into(), json!(output.text()));
        out.insert("truncated".into(), json!(output.truncated));
        out.insert("logPath".into(), json!(log_path_text));
        out.extend(extra);
        out
    };
    if let Some(active) = active {
        let _ = log.write_all(active.as_bytes());
        (options.on_output)(&active, Stream::Stderr);
        output.append(active.as_bytes());
        return Ok(result(1, &output, Map::new()));
    }
    let RunOptions { manager, signal, on_output, idle_timeout_ms, expected, lookup_timeout_ms, .. } = options;
    let before = read_manifest(dir).map_err(Failure::Other)?;
    let saved: Vec<(PathBuf, Option<String>)> = ["package.json", "pnpm-lock.yaml"]
        .iter()
        .map(|name| Ok((dir.join(name), optional_file(&dir.join(name))?)))
        .collect::<Result<_, Failure>>()?;
    let before_dependencies = direct_dependencies(&before);
    let mut installed_before = std::collections::HashMap::new();
    for name in before_dependencies.keys() {
        installed_before.insert(name.clone(), optional_file(&dir.join("node_modules").join(name).join("package.json"))?);
    }
    let restore = || -> Result<(), Failure> {
        for (path, text) in &saved {
            match text {
                None => match std::fs::remove_file(path) {
                    Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                        return Err(Failure::Other(super::io_message(&error, "rm", path)))
                    }
                    _ => {}
                },
                Some(text) => crate::atomic_write::write_file_atomic(path, text.as_bytes(), 0o600, None)
                    .map_err(|e| Failure::Other(super::io_message(&e, "open", path)))?,
            }
        }
        Ok(())
    };
    let mut incompatible: Vec<Value> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut unmet: Option<&'static str> = None;
    // Pre-install: an incompatible version is never installed.
    let mut preflight = Vec::new();
    let registry_flags: Vec<String> = args.iter().filter(|a| a.starts_with("--registry=")).cloned().collect();
    for raw in named_specs(args) {
        let Ok(Some(manifest)) = named_spec_manifest(dir, &anchor_path_spec(&raw, cwd), manager, signal.clone(), lookup_timeout_ms, &registry_flags).await else { continue };
        let Ok(runtime) = profile::runtime_version().map(Value::String) else { continue };
        let Ok(Some(issue)) = crate::profile_compatibility::evaluate(&manifest, &profile::exemptions(dir), &runtime) else { continue };
        if !issue.exempted {
            preflight.push(crate::profile_compatibility::warning(&issue));
            incompatible.push(super::failure::incompatible_plugin(&issue));
        }
    }
    let on_output = on_output;
    let finish_rejected = |log: &mut std::fs::File, output: &mut Output, on_output: &mut (dyn FnMut(&str, Stream) + Send), warnings: &[String], restoration: &str| {
        let diagnostic = format!("\ndsh: installation rejected: {}\ndsh: {restoration}.\n", warnings.join("\n"));
        let _ = log.write_all(diagnostic.as_bytes());
        on_output(&diagnostic, Stream::Stderr);
        output.append(diagnostic.as_bytes());
    };
    if !preflight.is_empty() {
        finish_rejected(&mut log, &mut output, on_output, &preflight, "nothing was installed");
        let mut extra = Map::new();
        extra.insert("incompatible".into(), Value::Array(incompatible));
        return Ok(result(1, &output, extra));
    }
    let grouped = leads_own_group(true, super::run_tree::host_platform());
    let mut run_args = manager.args.clone();
    run_args.extend(args.iter().map(|arg| anchor_path_spec(arg, cwd)));
    let command_line = std::iter::once(manager.command.clone()).chain(run_args.iter().cloned()).collect::<Vec<_>>().join(" ");
    let env = service_env(&manager.env);
    let record_dir = dir.to_path_buf();
    let log_for_chunks = &mut log;
    let output_for_chunks = &mut output;
    let outcome = process::run(
        Spawn { program: manager.command.clone(), args: run_args, cwd: dir.into(), env: env.clone(), capture: true, group: grouped },
        Bounds {
            idle: idle_timeout_ms.map(Duration::from_millis),
            signal,
            drain: Some(Duration::from_millis(DRAIN_AFTER_EXIT_MS)),
            ..Default::default()
        },
        |stream, bytes| {
            log_for_chunks.write_all(bytes).map_err(|e| e.to_string())?;
            on_output(&String::from_utf8_lossy(bytes), stream);
            output_for_chunks.append(bytes);
            Ok(())
        },
        |pid| record_run(&record_dir, RunTree { pid: Some(i64::from(pid)), grouped }),
    )
    .await;
    let _record = RecordGuard(run_record_path(dir));
    // A failed reading, log write or run record is the run's own failure: the
    // tree was terminated, and the caller restores the profile files.
    if let Some(failure) = outcome.failure.clone().filter(|_| !outcome.cut) {
        if let Some(pid) = outcome.pid {
            await_tree_gone(RunTree { pid: Some(i64::from(pid)), grouped }, RunTreeInternals::default()).await;
        }
        return Err(Failure::Other(failure));
    }
    let finish = |exit_code: i32, output: &Output, timed_out: bool, incompatible: Vec<Value>, unmet: Option<&str>| {
        let _ = std::fs::remove_file(run_record_path(dir));
        let mut extra = Map::new();
        if timed_out {
            extra.insert("timedOut".into(), json!(true));
        }
        if !incompatible.is_empty() {
            extra.insert("incompatible".into(), Value::Array(incompatible));
        }
        if let Some(unmet) = unmet {
            extra.insert("unmet".into(), json!(unmet));
        }
        result(exit_code, output, extra)
    };
    // A stalled run stops its whole tree before the caller restores or unlocks.
    if outcome.stalled {
        if let Some(pid) = outcome.pid {
            await_tree_gone(RunTree { pid: Some(i64::from(pid)), grouped }, RunTreeInternals::default()).await;
        }
    }
    if outcome.cut {
        let notice = "dsh: pnpm output was cut short after its process exited\n";
        let _ = log.write_all(notice.as_bytes());
        on_output(notice, Stream::Stderr);
        output.append(notice.as_bytes());
    }
    let mut exit_code = outcome.exit_code.unwrap_or(if outcome.spawn_code == Some("ENOENT") { 127 } else { 1 });
    if outcome.stalled {
        let notice = format!("dsh: pnpm printed nothing for {}ms and was terminated\n", idle_timeout_ms.unwrap_or_default());
        let _ = log.write_all(notice.as_bytes());
        on_output(&notice, Stream::Stderr);
        output.append(notice.as_bytes());
    }
    if outcome.failed() && output.bytes.is_empty() {
        let diagnostic = outcome.short_message(&command_line, &manager.command);
        let _ = log.write_all(diagnostic.as_bytes());
        on_output(&diagnostic, Stream::Stderr);
        output.truncated = diagnostic.len() > output.limit;
        output.bytes = diagnostic.as_bytes()[..diagnostic.len().min(output.limit)].to_vec();
    }
    if exit_code == 0 && !outcome.stalled {
        let after = match read_manifest(dir) {
            Ok(after) => after,
            Err(error) => {
                let _ = std::fs::remove_file(run_record_path(dir));
                return Err(Failure::Other(error));
            }
        };
        let wanted = expected.as_ref().map(|(name, version)| format!("{name}@{version}"));
        let mut seen = false;
        let mut fail = |code: &'static str, warning: String, warnings: &mut Vec<String>| {
            if unmet != Some("unexpected-package") {
                unmet = Some(code);
            }
            warnings.push(warning);
        };
        for (name, spec) in direct_dependencies(&after) {
            let package_dir = dir.join("node_modules").join(&name);
            let Some(installed) = optional_file(&package_dir.join("package.json"))? else { continue };
            let untouched = before_dependencies.get(&name) == Some(&spec)
                && installed_before.get(&name).cloned().flatten().as_deref() == Some(installed.as_str());
            let mut found = Vec::new();
            let mut issues = Vec::new();
            let checked = (|| -> Result<(), String> {
                let manifest = read_manifest(&package_dir)?;
                let version = match manifest.get("version") {
                    Some(Value::String(v)) => v.clone(),
                    None => "undefined".into(),
                    Some(other) => other.to_string(),
                };
                let installed_as = format!("{name}@{version}");
                if expected.as_ref().is_some_and(|(expected_name, _)| *expected_name == name) {
                    seen = true;
                    if Some(&installed_as) != wanted.as_ref() {
                        fail("unexpected-package", format!("{installed_as} is installed where {} was expected", wanted.clone().unwrap_or_default()), &mut warnings);
                    } else if let Some(bundle) = manifest.pointer("/dsh/bundle") {
                        local_bundle_patches(&package_dir, bundle)?;
                    } else {
                        fail("not-bundle", format!("{installed_as} declares no bundle"), &mut warnings);
                    }
                } else if let Some(wanted) = &wanted {
                    if !untouched {
                        fail("unexpected-package", format!("{installed_as} is installed where {wanted} was expected"), &mut warnings);
                    }
                }
                let runtime = Value::String(profile::runtime_version()?);
                for candidate in std::iter::once(manifest.clone()).chain(bundle_component_manifests(&manifest, &package_dir, dir)?) {
                    if let Some(issue) = crate::profile_compatibility::evaluate(&candidate, &profile::exemptions(dir), &runtime)? {
                        if !issue.exempted {
                            found.push(crate::profile_compatibility::warning(&issue));
                            issues.push(super::failure::incompatible_plugin(&issue));
                        }
                    }
                }
                Ok(())
            })();
            if let Err(error) = checked {
                found.push(format!("Cannot validate installed package {name}: Error: {error}"));
            }
            if found.is_empty() {
                continue;
            }
            if !untouched {
                warnings.extend(found);
                incompatible.extend(issues);
            } else {
                let notice = format!(
                    "\ndsh: warning: {}\ndsh: it stays installed but profile startup denies it until you grant an exemption for those exact versions.\n",
                    found.join("\n")
                );
                let _ = log.write_all(notice.as_bytes());
                on_output(&notice, Stream::Stderr);
            }
        }
        if let (Some((name, version)), false) = (&expected, seen) {
            fail("unexpected-package", format!("{name}@{version} is not installed"), &mut warnings);
        }
        if !warnings.is_empty() {
            restore()?;
            let had_lockfile = saved.iter().any(|(path, text)| path.ends_with("pnpm-lock.yaml") && text.is_some());
            let mut repair = manager.args.clone();
            repair.push("install".into());
            repair.push(if had_lockfile { "--frozen-lockfile" } else { "--config.lockfile=false" }.into());
            let repaired = process::run(
                Spawn { program: manager.command.clone(), args: repair, cwd: dir.into(), env, capture: true, group: false },
                Bounds { timeout: idle_timeout_ms.map(Duration::from_millis), ..Default::default() },
                |_, _| Ok(()),
                |pid| record_run(dir, RunTree { pid: Some(i64::from(pid)), grouped: false }),
            )
            .await;
            exit_code = 1;
            let restoration = if repaired.exit_code == Some(0) {
                "restored package.json, pnpm-lock.yaml, and node_modules"
            } else {
                "restored package.json and pnpm-lock.yaml, but node_modules could not be reinstalled; run 'dsh plugin install'"
            };
            finish_rejected(&mut log, &mut output, on_output, &warnings, restoration);
        }
    }
    Ok(finish(exit_code, &output, outcome.stalled, incompatible, unmet))
}

fn open_log(path: &Path) -> Result<std::fs::File, Failure> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path).map_err(|e| Failure::Other(super::io_message(&e, "open", path)))
}

#[cfg(all(test, unix))]
pub(crate) mod tests;
