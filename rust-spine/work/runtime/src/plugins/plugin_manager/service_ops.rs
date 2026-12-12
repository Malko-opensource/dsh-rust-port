//! The package operations of `PluginManager` (index.ts): `installBundle`,
//! `removeBundle`, `updateBundle`, `inspect`, `listVersions`, and the
//! registry and pnpm plumbing they share.
use super::build_approval::{approve_builds, record_pending_builds};
use super::events::{self, InstallState, UpdateState};
use super::failure::{management_error, Failure};
use super::git::{check_git_connection, check_github_connection, choose_git_transport, ssh_git_spec};
use super::install_failure::{classify_install_failure, InstallFailureFacts};
use super::install_spec::{dependency_spec, parse_install_spec, pinned_git_origin, ParsedInstallSpec, SpecError};
use super::operations::{registry_arguments, run_profile_pnpm, view_profile_package, RunOptions};
use super::process::Stream;
use super::profile;
use super::registry::{attribute_failure, registry_plan, Attribution, Registry};
use super::service::{hold_profile_lock, parsed_for_registry, update_refusal, ChangeResult, PluginManager, UpdateTarget};
use super::versions::{self, newer_versions, version_facts, VERSION_FIELDS, VERSION_LIST_FIELDS};
use crate::plugin_host::registries::Signal;
use serde_json::{json, Map, Value};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

const INSPECT_FIELDS: [&str; 4] = ["name", "version", "description", "dsh"];

/// `InstallBundleOptions`.
#[derive(Clone, Debug, Default)]
pub struct InstallOptions {
    pub enabled: Option<bool>,
    pub save_exact: bool,
    pub request_id: Option<String>,
    pub approved_builds: Option<Vec<String>>,
    /// `Some(None)` asks pnpm's own registry first.
    pub registry: Option<Registry>,
    pub expected: Option<(String, String)>,
}

/// `UpdateBundleOptions`.
#[derive(Clone, Debug, Default)]
pub struct UpdateOptions {
    pub registry: Option<Registry>,
    pub spec: Option<String>,
    pub request_id: Option<String>,
    pub approved_builds: Option<Vec<String>>,
}

/// What asking registries answered (`RegistryAnswer`).
enum RegistryAnswer {
    Answered { answer: Value, registry: Registry, attempts: Vec<Value> },
    Refused { problem: &'static str, reason: String, attempts: Vec<Value> },
}

fn attempt(registry: &Registry, problem: Option<&str>, reason: Option<&str>) -> Value {
    let mut out = Map::new();
    out.insert("registry".into(), json!(registry));
    if let Some(problem) = problem {
        out.insert("problem".into(), json!(problem));
    }
    if let Some(reason) = reason {
        out.insert("reason".into(), json!(reason));
    }
    Value::Object(out)
}

/// `printedError(printed)`.
fn printed_error(printed: &str) -> String {
    let text = if printed.is_empty() { "null" } else { printed };
    let Ok(parsed) = serde_json::from_str::<Value>(text) else { return String::new() };
    let Some(error) = parsed.get("error").filter(|e| e.is_object()) else { return String::new() };
    [error.get("code"), error.get("message")].into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join("  ")
}

fn strip_ansi(text: &str) -> String {
    use regex::Regex;
    use std::sync::LazyLock;
    static ANSI: LazyLock<Regex> = LazyLock::new(|| Regex::new("\x1b\\[[0-9;]*m").unwrap());
    ANSI.replace_all(text, "").into_owned()
}

fn refused(problem: &str, reason: &str) -> Value {
    json!({"status": "refused", "problem": problem, "reason": reason})
}

/// `inspectionOf(kind, manifest, registry)`.
fn inspection_of(kind: &str, manifest: &Value, registry: &Registry) -> Map<String, Value> {
    let bundle = manifest.get("dsh").filter(|d| d.is_object()).and_then(|d| d.get("bundle")).is_some_and(Value::is_object);
    let mut out = Map::new();
    out.insert("status".into(), json!("accepted"));
    out.insert("kind".into(), json!(kind));
    out.insert("bundle".into(), json!(bundle));
    out.insert("registry".into(), json!(registry));
    for field in ["name", "version"] {
        if let Some(value) = manifest.get(field).and_then(Value::as_str) {
            out.insert(field.into(), json!(value));
        }
    }
    if let Some(description) = manifest.get("description").and_then(Value::as_str).filter(|d| !d.is_empty()) {
        out.insert("description".into(), json!(description));
    }
    out
}

/// A signal that fires when any of `signals` fires.
fn any_signal(signals: Vec<Signal>) -> Signal {
    let (tx, rx) = watch::channel(signals.iter().any(|s| *s.borrow()));
    if !*rx.borrow() {
        tokio::spawn(async move {
            let waits = signals.into_iter().map(|mut s| Box::pin(async move { if s.wait_for(|v| *v).await.is_err() { std::future::pending::<()>().await } }) as std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>);
            futures_select_any(waits.collect()).await;
            let _ = tx.send(true);
        });
    }
    rx
}

async fn futures_select_any(mut futures: Vec<std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>>) {
    std::future::poll_fn(move |cx| {
        for future in futures.iter_mut() {
            if future.as_mut().poll(cx).is_ready() {
                return std::task::Poll::Ready(());
            }
        }
        std::task::Poll::Pending
    })
    .await
}

impl PluginManager {
    fn known_names(&self) -> Result<Vec<String>, Failure> {
        let manifest = profile::read_manifest(&self.profile.dir)?;
        let installation = profile::installation_manifest()?;
        let mut known = profile::bundle_selection(&manifest);
        known.extend(profile::dependencies(&manifest).keys().cloned());
        known.extend(profile::dependencies(&installation).keys().cloned());
        Ok(known)
    }

    /// `inspect(spec, options, signal)`.
    pub async fn inspect(&self, spec: &str, registry: Option<Registry>, signal: Option<Signal>) -> Result<Value, Failure> {
        let parsed = match parse_install_spec(spec) {
            Ok(parsed) => parsed,
            Err(SpecError::Invalid { reason, .. }) => return Ok(refused("invalid-spec", &reason)),
            Err(SpecError::Url(message)) => return Err(Failure::Other(message)),
        };
        let known = self.known_names()?;
        let plan = registry_plan(registry.as_ref(), &self.registries().await)?;
        let first = plan[0].clone();
        match &parsed {
            ParsedInstallSpec::Git { host, .. } => Ok(json!({"status": "accepted", "kind": "git", "bundle": null, "registry": first, "host": host})),
            ParsedInstallSpec::Tarball { path, host, .. } => {
                if path.as_ref().is_some_and(|p| !Path::new(p).exists()) {
                    return Ok(refused("not-a-package", "the tarball does not exist"));
                }
                let mut out = Map::new();
                out.insert("status".into(), json!("accepted"));
                out.insert("kind".into(), json!("tarball"));
                out.insert("bundle".into(), Value::Null);
                out.insert("registry".into(), json!(first));
                if let Some(host) = host {
                    out.insert("host".into(), json!(host));
                }
                Ok(Value::Object(out))
            }
            ParsedInstallSpec::Path { path, .. } => {
                if !Path::new(path).exists() {
                    return Ok(refused("not-a-package", "the path does not exist"));
                }
                let file = Path::new(path).join("package.json");
                let read = std::fs::read_to_string(&file)
                    .map_err(|e| super::io_message(&e, "open", &file))
                    .and_then(|text| serde_json::from_str::<Value>(&text).map_err(|e| e.to_string()));
                let read = match read {
                    Ok(read) => read,
                    Err(message) => return Ok(refused("not-a-package", &format!("no readable package.json at the path: {message}"))),
                };
                let inspection = inspection_of("path", &read, &first);
                let Some(name) = inspection.get("name").and_then(Value::as_str) else {
                    return Ok(refused("not-a-package", "the package.json names no package"));
                };
                if known.iter().any(|k| k == name) {
                    return Ok(refused("already-installed", &format!("{name} is already installed")));
                }
                if inspection["bundle"] != true {
                    return Ok(refused("not-a-bundle", &format!("{name} declares no dsh.bundle")));
                }
                Ok(Value::Object(inspection))
            }
            ParsedInstallSpec::Registry { name, .. } => {
                if known.contains(name) {
                    return Ok(refused("already-installed", &format!("{name} is already installed")));
                }
                let asked = self.ask_registries(super::install_spec::js_trim(spec), &INSPECT_FIELDS, &plan, &parsed, signal).await?;
                let (answer, registry, attempts) = match asked {
                    RegistryAnswer::Refused { problem, reason, attempts } => {
                        let registries: Vec<Value> = attempts.iter().map(|a| a["registry"].clone()).collect();
                        return Ok(json!({"status": "refused", "problem": problem, "reason": reason, "registries": registries}));
                    }
                    RegistryAnswer::Answered { answer, registry, attempts } => (answer, registry, attempts),
                };
                let registries: Vec<Value> = attempts.iter().map(|a| a["registry"].clone()).collect();
                let latest = match answer {
                    Value::Array(mut items) => items.pop().unwrap_or(Value::Null),
                    other => other,
                };
                if !latest.is_object() {
                    return Ok(json!({"status": "refused", "problem": "unknown", "reason": "pnpm view answered no package", "registries": registries}));
                }
                let mut named = inspection_of("registry", &latest, &registry);
                if !named.contains_key("name") {
                    named.insert("name".into(), json!(name));
                }
                if named["bundle"] != true {
                    let reason = format!("{} declares no dsh.bundle", named["name"].as_str().unwrap_or_default());
                    return Ok(json!({"status": "refused", "problem": "not-a-bundle", "reason": reason, "registries": registries}));
                }
                Ok(Value::Object(named))
            }
        }
    }

    /// `registryFor(name, requested)`.
    fn registry_for(&self, name: &str, requested: Option<Registry>) -> Option<Registry> {
        requested.or_else(|| self.installed_from.lock().unwrap().get(name).cloned())
    }

    /// `listVersions(name, options, signal)`.
    pub async fn list_versions(&self, name: &str, registry: Option<Registry>, signal: Option<Signal>) -> Result<Value, Failure> {
        let target = update_refusal(self.listed(name)?.as_ref(), name);
        let target = match target {
            Err(reason) => return Ok(json!({"status": "refused", "problem": "not-updatable", "reason": reason, "attempts": []})),
            Ok(UpdateTarget::Git { .. }) => {
                return Ok(json!({"status": "refused", "problem": "not-updatable", "reason": format!("{name} is installed from Git, which lists no versions"), "attempts": []}))
            }
            Ok(target) => target,
        };
        let UpdateTarget::Registry { installed, spec: parsed, .. } = &target else { unreachable!() };
        let plan = registry_plan(self.registry_for(name, registry).as_ref(), &self.registries().await)?;
        let listing = self.ask_registries(name, &VERSION_LIST_FIELDS, &plan, parsed, signal.clone()).await?;
        let (answer, listed_registry, attempts) = match listing {
            RegistryAnswer::Refused { problem, reason, attempts } => return Ok(json!({"status": "refused", "problem": problem, "reason": reason, "attempts": attempts})),
            RegistryAnswer::Answered { answer, registry, attempts } => (answer, registry, attempts),
        };
        let newer = match newer_versions(&answer, installed) {
            Ok(newer) => newer,
            Err(reason) => return Ok(json!({"status": "refused", "problem": "unknown", "reason": reason, "attempts": attempts})),
        };
        let listed: Vec<_> = newer.iter().take(self.config.version_list_limit).cloned().collect();
        // Lookups run in order, at most `versionLookupConcurrency` at a time; a refusal stops the rest.
        let mut versions = Vec::new();
        for chunk in listed.chunks(self.config.version_lookup_concurrency.max(1)) {
            let mut answers = Vec::new();
            for published in chunk {
                let spec = format!("{name}@{}", published.version);
                let parsed = ParsedInstallSpec::Registry { spec: spec.clone(), name: name.into(), range: None };
                answers.push((published.clone(), self.ask_registries(&spec, &VERSION_FIELDS, std::slice::from_ref(&listed_registry), &parsed, signal.clone()).await?));
            }
            for (published, answer) in answers {
                let (answer, version_attempts) = match answer {
                    RegistryAnswer::Refused { problem, reason, attempts: refused_attempts } => {
                        let mut all: Vec<Value> = attempts[..attempts.len() - 1].to_vec();
                        all.extend(refused_attempts);
                        return Ok(json!({"status": "refused", "problem": problem, "reason": reason, "attempts": all}));
                    }
                    RegistryAnswer::Answered { answer, attempts, .. } => (answer, attempts),
                };
                let facts = version_facts(&answer, name, &published.version);
                let incompatible = match profile::incompatibility(&facts.manifest, &self.profile.dir) {
                    Ok(issue) => issue,
                    Err(error) => {
                        let mut all: Vec<Value> = attempts[..attempts.len() - 1].to_vec();
                        all.extend(version_attempts);
                        return Ok(json!({"status": "refused", "problem": "unknown", "reason": error.message(), "attempts": all}));
                    }
                };
                let mut version = published.to_json();
                version.insert("bundle".into(), json!(facts.bundle));
                if let Some(deprecated) = facts.deprecated {
                    version.insert("deprecated".into(), json!(deprecated));
                }
                if let Some(issue) = incompatible {
                    version.insert("incompatible".into(), issue);
                }
                versions.push(Value::Object(version));
            }
        }
        Ok(json!({
            "status": "listed", "installed": installed, "registry": listed_registry, "attempts": attempts,
            "versions": versions, "omitted": newer.len() - listed.len(),
        }))
    }

    /// `askRegistries(spec, fields, plan, parsed, signal)`.
    async fn ask_registries(&self, spec: &str, fields: &[&str], plan: &[Registry], parsed: &ParsedInstallSpec, signal: Option<Signal>) -> Result<RegistryAnswer, Failure> {
        let mut attempts = Vec::new();
        for (index, registry) in plan.iter().enumerate() {
            let view = view_profile_package(&self.profile.dir, spec, &self.package_manager, fields, registry, self.config.inspect_timeout_ms, signal.clone()).await;
            let printed = super::install_spec::js_trim(&strip_ansi(&view.stdout)).to_owned();
            if view.exit_code != Some(0) || view.cause.is_some() || view.timed_out {
                let log = [
                    super::install_spec::js_trim(&view.stderr).to_owned(),
                    printed_error(&printed),
                    view.cause.as_ref().map(|c| c.0.clone()).unwrap_or_default(),
                ]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
                let kind = classify_install_failure(&InstallFailureFacts { log: &log, timed_out: view.timed_out, cause_code: view.cause.as_ref().and_then(|c| c.1) });
                let reason = if view.timed_out {
                    format!("pnpm view timed out after {}ms", self.config.inspect_timeout_ms)
                } else if !log.is_empty() {
                    log.clone()
                } else if !printed.is_empty() {
                    printed.clone()
                } else {
                    format!("pnpm view exited with {}", view.exit_code.map_or("null".to_owned(), |c| c.to_string()))
                };
                let problem = match kind {
                    "not-found" | "no-matching-version" => "not-found",
                    "network" | "timeout" => "network",
                    _ => "unknown",
                };
                attempts.push(attempt(registry, Some(problem), Some(&reason)));
                let aborted = signal.as_ref().is_some_and(|s| *s.borrow());
                if index < plan.len() - 1 && !aborted && attribute_failure(kind, &log, parsed) == Attribution::Registry {
                    continue;
                }
                return Ok(RegistryAnswer::Refused { problem, reason, attempts });
            }
            let text = if printed.is_empty() { "null" } else { &printed };
            match serde_json::from_str::<Value>(text) {
                Ok(answer) => {
                    attempts.push(attempt(registry, None, None));
                    return Ok(RegistryAnswer::Answered { answer, registry: registry.clone(), attempts });
                }
                Err(error) => {
                    let reason = format!("unreadable pnpm view output: {error}");
                    attempts.push(attempt(registry, Some("unknown"), Some(&reason)));
                    return Ok(RegistryAnswer::Refused { problem: "unknown", reason, attempts });
                }
            }
        }
        Err(Failure::Other("no registry was asked".into()))
    }

    /// `runPnpm(args, signal, requestId, expected)`.
    async fn run_pnpm(&self, args: Vec<String>, signal: Option<Signal>, request_id: Option<&str>, expected: Option<(String, String)>) -> Result<Map<String, Value>, Failure> {
        let job_id = crate::plugins::new_id();
        let argv: Vec<String> = std::iter::once("pnpm".to_owned()).chain(args.iter().cloned()).collect();
        let cwd = self.profile.dir.to_string_lossy().into_owned();
        let identity = |chunk: &mut Map<String, Value>| {
            if let Some(id) = request_id {
                chunk.insert("requestId".into(), json!(id));
            }
        };
        let chunk = |stream: &str, text: &str, exit: Option<Value>| {
            let mut out = Map::new();
            identity(&mut out);
            out.insert("jobId".into(), json!(job_id));
            out.insert("argv".into(), json!(argv));
            out.insert("cwd".into(), json!(cwd));
            out.insert("stream".into(), json!(stream));
            out.insert("text".into(), json!(text));
            if let Some(exit) = exit {
                out.insert("exitCode".into(), exit);
            }
            Value::Object(out)
        };
        let lifetime = self.lifetime();
        let caller_aborted = signal.clone();
        let combined = match signal {
            Some(signal) => any_signal(vec![lifetime, signal]),
            None => lifetime,
        };
        let _operation = self.operations.read().await;
        let result = run_profile_pnpm(
            &self.profile.dir,
            &self.profile.cwd,
            &args,
            RunOptions {
                manager: &self.package_manager,
                signal: Some(combined),
                output_bytes: self.config.output_bytes,
                on_output: &mut |text, stream: Stream| self.install_log(chunk(stream.as_str(), text, None)),
                idle_timeout_ms: Some(self.config.idle_timeout_ms),
                lookup_timeout_ms: Some(self.config.inspect_timeout_ms),
                expected,
            },
        )
        .await;
        match result {
            Ok(mut result) => {
                let aborted = caller_aborted.as_ref().is_some_and(|s| *s.borrow());
                self.install_log(chunk("stdout", "", Some(if aborted { Value::Null } else { result["exitCode"].clone() })));
                let succeeded = result["exitCode"] == 0 && result.get("timedOut") != Some(&Value::Bool(true));
                if !succeeded {
                    let kind = classify_install_failure(&InstallFailureFacts {
                        log: result["output"].as_str().unwrap_or_default(),
                        timed_out: result.get("timedOut") == Some(&Value::Bool(true)),
                        cause_code: None,
                    });
                    result.insert("kind".into(), json!(kind));
                }
                Ok(result)
            }
            Err(error) => {
                self.install_log(chunk("stderr", &error.message(), Some(Value::Null)));
                Err(error)
            }
        }
    }

    fn read_restored_files(&self) -> Result<Vec<(std::path::PathBuf, Option<String>)>, Failure> {
        ["package.json", "pnpm-lock.yaml"]
            .iter()
            .map(|name| {
                let path = self.profile.dir.join(name);
                let text = match std::fs::read_to_string(&path) {
                    Ok(text) => Some(text),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                    Err(error) => return Err(Failure::Other(super::io_message(&error, "open", &path))),
                };
                Ok((path, text))
            })
            .collect()
    }

    fn restore_files(files: &[(std::path::PathBuf, Option<String>)]) -> Result<(), Failure> {
        for (path, text) in files {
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
    }

    /// `specPackageName(spec, dependencies, profileDir)`.
    fn spec_package_name(&self, spec: &str, dependencies: &Map<String, Value>) -> Result<Option<String>, Failure> {
        let parsed = parsed_for_registry(spec)?;
        match &parsed {
            ParsedInstallSpec::Registry { name, .. } => return Ok(Some(name.clone())),
            ParsedInstallSpec::Path { path, .. } => return Ok(profile::read_manifest(Path::new(path)).ok().and_then(|m| m.get("name").and_then(Value::as_str).map(str::to_owned))),
            _ => {}
        }
        let alternative = match &parsed {
            ParsedInstallSpec::Tarball { path: Some(path), .. } => Some(format!("file:{path}")),
            _ => ssh_git_spec(&parsed),
        };
        let specs: Vec<String> = std::iter::once(spec.to_owned()).chain(alternative).collect();
        let dir = self.profile.dir.to_string_lossy();
        Ok(dependencies
            .iter()
            .find(|(dependency, saved)| specs.contains(&dependency_spec(dependency, saved.as_str().unwrap_or_default(), &dir, None)))
            .map(|(dependency, _)| dependency.clone()))
    }

    /// `installBundle(spec, options)`.
    pub async fn install_bundle(self: &Arc<Self>, spec: &str, options: InstallOptions) -> Result<ChangeResult, Failure> {
        let request_id = options.request_id.clone();
        let (abort_rx, result_tx) = match &request_id {
            Some(id) => {
                let (abort, result) = self.track_install(id);
                (Some(abort), Some(result))
            }
            None => (None, None),
        };
        let install_abort = abort_rx.clone().unwrap_or_else(|| watch::channel(false).1);
        let outcome = self.install_inner(spec, options, install_abort).await;
        if let Some(tx) = &result_tx {
            let _ = tx.send(Some(outcome.as_ref().map(Clone::clone).map_err(|e| e.message())));
        }
        if let Some(id) = &request_id {
            self.untrack_install(id);
        }
        outcome
    }

    fn announce_install(&self, request_id: Option<&str>, phase: &str, attempt: Option<Value>) {
        if let Some(id) = request_id {
            let mut out = Map::new();
            out.insert("requestId".into(), json!(id));
            out.insert("phase".into(), json!(phase));
            if let Some(attempt) = attempt {
                out.insert("attempt".into(), attempt);
            }
            events::emit::<InstallState>(&self.ctx, &Value::Object(out));
        }
    }

    async fn install_inner(self: &Arc<Self>, spec: &str, options: InstallOptions, install_abort: Signal) -> Result<ChangeResult, Failure> {
        let request_id = options.request_id.clone();
        let stopped = {
            let install_abort = install_abort.clone();
            let manager = self.clone();
            move || *install_abort.borrow() || manager.aborted()
        };
        let enabled = options.enabled != Some(false);
        self.change(("install", spec, Some(enabled)), "install", None, |result: Arc<Mutex<ChangeResult>>| {
            let manager = self.clone();
            let options = options.clone();
            let request_id = request_id.clone();
            async move {
                let rid = request_id.as_deref();
                if super::install_spec::js_trim(spec).is_empty() || spec.starts_with('-') {
                    return Err(Failure::management("invalid-spec"));
                }
                if stopped() {
                    return Err(Failure::Cancelled);
                }
                let before = profile::dependencies(&profile::read_manifest(&manager.profile.dir)?);
                let known = manager.spec_package_name(spec, &before)?;
                if manager.hmr().is_some() && known.as_ref().is_some_and(|k| before.contains_key(k)) {
                    return Err(Failure::management("already-installed"));
                }
                if let Some(approved) = &options.approved_builds {
                    approve_builds(&manager.profile.dir, approved)?;
                    result.lock().unwrap().insert("approvedBuilds".into(), json!(approved));
                }
                let files = manager.read_restored_files()?;
                let installed = async {
                    result.lock().unwrap().insert("registries".into(), json!([]));
                    let parsed = parsed_for_registry(spec)?;
                    let signal = any_signal(vec![manager.lifetime(), install_abort.clone()]);
                    // Git checks are package operations: disposal waits for them.
                    let git_operation = manager.operations.read().await;
                    let connection = check_github_connection(&parsed, &manager.profile.dir, manager.config.github_connection_timeout_ms, manager.config.output_bytes, &signal, &manager.package_manager.env).await?;
                    if stopped() {
                        return Err(Failure::Cancelled);
                    }
                    if let Some(failure) = connection.filter(|f| matches!(f.kind(), "network" | "timeout")) {
                        {
                            let mut result = result.lock().unwrap();
                            result.insert("packageResult".into(), Value::Object(failure.result.clone()));
                            result.insert("failedAt".into(), json!("spec-host"));
                        }
                        if let Some(id) = rid {
                            let exit = if failure.result.get("timedOut") == Some(&Value::Bool(true)) { Value::Null } else { failure.result["exitCode"].clone() };
                            manager.install_log(json!({
                                "requestId": id, "jobId": crate::plugins::new_id(), "argv": failure.argv, "cwd": manager.profile.dir.to_string_lossy(),
                                "stream": "stderr", "text": failure.output(), "exitCode": exit,
                            }));
                        }
                        return Err(Failure::Other(failure.output().to_owned()));
                    }
                    let install_spec = choose_git_transport(&parsed, &manager.profile.dir, manager.config.git_transport_timeout_ms, &signal, &manager.package_manager.env).await;
                    drop(git_operation);
                    if stopped() {
                        return Err(Failure::Cancelled);
                    }
                    let plan = registry_plan(options.registry.as_ref(), &manager.registries().await)?;
                    let mut run: Option<Map<String, Value>> = None;
                    let mut used: Registry = None;
                    for (index, registry) in plan.iter().enumerate() {
                        if index > 0 {
                            PluginManager::restore_files(&files)?;
                        }
                        if stopped() {
                            return Err(Failure::Cancelled);
                        }
                        result.lock().unwrap()["registries"].as_array_mut().expect("registries").push(json!(registry));
                        used = registry.clone();
                        manager.announce_install(rid, "installing", Some(json!({"registry": registry, "index": index + 1, "total": plan.len()})));
                        let mut args = vec!["add".to_owned(), install_spec.clone()];
                        if options.save_exact {
                            args.push("--save-exact".into());
                        }
                        args.extend(registry_arguments(registry));
                        let current = manager.run_pnpm(args, Some(install_abort.clone()), rid, options.expected.clone()).await?;
                        result.lock().unwrap().insert("packageResult".into(), Value::Object(current.clone()));
                        if stopped() {
                            return Err(Failure::Cancelled);
                        }
                        if let Some(incompatible) = current.get("incompatible").and_then(Value::as_array) {
                            return Err(Failure::incompatible(incompatible.clone()));
                        }
                        if let Some(unmet) = current.get("unmet").and_then(Value::as_str) {
                            return Err(Failure::management(if unmet == "not-bundle" { "not-bundle" } else { "unexpected-package" }));
                        }
                        let timed_out = current.get("timedOut") == Some(&Value::Bool(true));
                        let done = current["exitCode"] == 0 && !timed_out;
                        let kind = current.get("kind").and_then(Value::as_str).map(str::to_owned);
                        run = Some(current.clone());
                        if done || kind.is_none() {
                            break;
                        }
                        result.lock().unwrap().shift_remove("failedAt");
                        if timed_out {
                            break;
                        }
                        let failed_at = attribute_failure(kind.as_deref().unwrap_or_default(), current["output"].as_str().unwrap_or_default(), &parsed_for_registry(&install_spec)?);
                        if failed_at != Attribution::Other {
                            result.lock().unwrap().insert("failedAt".into(), json!(if failed_at == Attribution::Registry { "registry" } else { "spec-host" }));
                        }
                        if failed_at != Attribution::Registry || index == plan.len() - 1 {
                            break;
                        }
                    }
                    let run = run.ok_or("no registry was asked")?;
                    let succeeded = run["exitCode"] == 0 && run.get("timedOut") != Some(&Value::Bool(true));
                    if succeeded {
                        result.lock().unwrap().shift_remove("failedAt");
                    } else {
                        match record_pending_builds(&manager.profile.dir, run["output"].as_str().unwrap_or_default()) {
                            Ok(pending) => {
                                result.lock().unwrap().insert("pendingBuilds".into(), json!(pending));
                            }
                            Err(error) => manager.ctx.warn(format!("Could not read pending build approvals after pnpm failed {error}")),
                        }
                        return Err(Failure::Other(run["output"].as_str().unwrap_or_default().to_owned()));
                    }
                    let after = profile::dependencies(&profile::read_manifest(&manager.profile.dir)?);
                    let mut installed: Vec<String> = after.iter().filter(|(name, spec)| before.get(*name) != Some(spec)).map(|(name, _)| name.clone()).collect();
                    if installed.is_empty() {
                        if let Some(local) = manager.spec_package_name(spec, &after)? {
                            if after.contains_key(&local) {
                                installed.push(local);
                            }
                        }
                    }
                    if installed.len() != 1 {
                        return Err(Failure::management("ambiguous-install"));
                    }
                    let name = installed.remove(0);
                    let manifest = profile::bundle_manifest(&name, &manager.profile.dir)?;
                    let Some(manifest) = manifest.filter(|m| m.pointer("/dsh/bundle").is_some()) else {
                        return Err(Failure::management("not-bundle"));
                    };
                    if let Some(issue) = profile::incompatibility(&manifest, &manager.profile.dir)? {
                        return Err(Failure::incompatible(vec![issue]));
                    }
                    profile::bundle_patches(&name, &manager.profile.dir)?;
                    manager.installed_from.lock().unwrap().insert(name.clone(), used);
                    Ok((name, manifest.get("version").and_then(Value::as_str).map(str::to_owned)))
                }
                .await;
                let (name, version) = match installed {
                    Ok(installed) => installed,
                    Err(error) => {
                        PluginManager::restore_files(&files)?;
                        return Err(error);
                    }
                };
                if let Some(id) = rid {
                    manager.set_applying(id);
                }
                manager.announce_install(rid, "applying", None);
                {
                    let mut result = result.lock().unwrap();
                    result.insert("bundle".into(), json!(name));
                    if let Some(version) = &version {
                        result.insert("version".into(), json!(version));
                    }
                    result.insert("target".into(), json!(name));
                    result.insert("stage".into(), json!("enable"));
                }
                manager
                    .configure(async {
                        if options.enabled != Some(false) {
                            manager.select_bundle(&name, true)?;
                        }
                        if before.contains_key(&name) && manager.hmr().is_none() {
                            return Ok(None);
                        }
                        let selected = profile::bundle_selection(&profile::read_manifest(&manager.profile.dir)?).contains(&name);
                        let ids = if selected {
                            manager.bundle_rows(&name)?.iter().filter_map(|r| r.get("id").and_then(Value::as_str).map(str::to_owned)).collect()
                        } else {
                            Vec::new()
                        };
                        let reload = manager.publish_and_reload(ids).await?;
                        result.lock().unwrap().extend(reload);
                        Ok(None)
                    })
                    .await
            }
        })
        .await
    }

    /// `removeBundle(name)`.
    pub async fn remove_bundle(self: &Arc<Self>, name: &str) -> Result<ChangeResult, Failure> {
        self.change(("remove", name, None), "remove", None, |result: Arc<Mutex<ChangeResult>>| {
            let manager = self.clone();
            async move {
                let installed = manager
                    .configure(async {
                        let bundle = manager.listed(name)?.filter(|b| b["removable"] == true).ok_or(Failure::management("not-removable"))?;
                        let no_error = bundle.get("error").is_none();
                        if manager.hmr().is_none() {
                            let started = manager.profile.started_bundles.iter().any(|b| b == name);
                            let running = no_error && {
                                let rows = manager.bundle_rows(name)?;
                                let entries = crate::plugins::plugin_inventory::loader_entries(&manager.ctx);
                                rows.iter().any(|row| entries.iter().any(|e| e.options.get("id") == row.get("id") && e.fiber.is_some()))
                            };
                            if started || running {
                                return Err(Failure::management("stop-profile"));
                            }
                        }
                        let contributions = if no_error { manager.bundle_rows(name)? } else { Vec::new() };
                        if bundle["enabled"] == true {
                            manager.select_bundle(name, false)?;
                            let reload = manager.reload(Vec::new()).await?;
                            result.lock().unwrap().extend(reload);
                        }
                        let entries = crate::plugins::plugin_inventory::loader_entries(&manager.ctx);
                        if entries.iter().any(|e| {
                            e.fiber.as_ref().is_some_and(|f| f.uid.is_some())
                                && contributions.iter().any(|row| row.get("id") == e.options.get("id") && row.get("name") == e.options.get("name"))
                        }) {
                            return Err(Failure::management("bundle-in-use"));
                        }
                        Ok(bundle["installed"] == true)
                    })
                    .await?;
                if !installed {
                    return Ok(None);
                }
                let registry = {
                    let from = manager.installed_from.lock().unwrap();
                    if from.contains_key(name) { from.get(name).cloned().flatten() } else { manager.configured.0.clone() }
                };
                let mut args = vec!["remove".to_owned(), name.to_owned()];
                if let Some(registry) = registry {
                    args.push(format!("--config.registry={registry}"));
                }
                let run = manager.run_pnpm(args, None, None, None).await?;
                result.lock().unwrap().insert("packageResult".into(), Value::Object(run.clone()));
                if run["exitCode"] != 0 || run.get("timedOut") == Some(&Value::Bool(true)) {
                    return Err(Failure::Other(run["output"].as_str().unwrap_or_default().to_owned()));
                }
                manager.installed_from.lock().unwrap().remove(name);
                let reload = manager.configure(manager.publish_and_reload(Vec::new())).await?;
                result.lock().unwrap().extend(reload);
                Ok(None)
            }
        })
        .await
    }

    /// `updateBundle(name, version, options)`.
    pub async fn update_bundle(self: &Arc<Self>, name: &str, version: &str, options: UpdateOptions) -> Result<Value, Failure> {
        let request_id = options.request_id.clone();
        let announce = |step: &str| {
            if let Some(id) = &request_id {
                events::emit::<UpdateState>(&self.ctx, &json!({"requestId": id, "step": step}));
            }
        };
        announce("checking");
        let target = update_refusal(self.listed(name)?.as_ref(), name);
        let from = target.as_ref().map(|t| t.installed().to_owned()).unwrap_or_default();
        let refused_before = |error: Value| json!({"from": from, "to": version, "step": "check", "result": {"changed": false, "application": "failed", "stage": "install", "target": name, "error": error}});
        let target = match target {
            Err(diagnostic) => return Ok(refused_before(json!({"code": "invalid-spec", "diagnostic": diagnostic}))),
            Ok(target) => target,
        };
        if versions::valid(version).is_none() || !versions::gt(version, &from) {
            return Ok(refused_before(json!({"code": "invalid-spec", "diagnostic": format!("{version} is not a version newer than the installed {from}")})));
        }
        let planned = match &target {
            UpdateTarget::Git { origin, .. } => self.plan_git_update(name, origin, &options),
            UpdateTarget::Registry { .. } => self.check_registry_update(name, version, &options).await?,
        };
        let (spec, registry, save_exact) = match planned {
            Err(error) => return Ok(refused_before(error)),
            Ok(plan) => plan,
        };
        let enabled = target.enabled();
        let approved = options.approved_builds.clone();
        let approve = || async {
            let Some(approved) = &approved else { return None };
            let held = async {
                let _lock = hold_profile_lock(&self.profile.dir.join("package.json"), self.config.lock_wait_ms).await?;
                if self.aborted() {
                    return Err(Failure::Other("This operation was aborted".into()));
                }
                approve_builds(&self.profile.dir, approved)
            }
            .await;
            held.err().map(|error| management_error(&error))
        };
        let settled = |stage: &str, target: &str, outcome: Result<ChangeResult, Failure>| -> Value {
            match outcome {
                Ok(result) => Value::Object(result),
                Err(error) => json!({"changed": false, "application": "failed", "stage": stage, "target": target, "error": management_error(&error)}),
            }
        };
        let install_target = || async {
            let outcome = self
                .install_bundle(
                    &spec,
                    InstallOptions {
                        enabled: Some(enabled),
                        save_exact,
                        request_id: request_id.clone(),
                        approved_builds: None,
                        registry: registry.clone(),
                        expected: Some((name.to_owned(), version.to_owned())),
                    },
                )
                .await;
            let mut result = settled("install", &spec, outcome);
            if let Some(approved) = &approved {
                result.as_object_mut().expect("result").insert("approvedBuilds".into(), json!(approved));
            }
            result
        };
        if self.hmr().is_none() {
            if let Some(refusal) = approve().await {
                return Ok(refused_before(refusal));
            }
            announce("installing");
            return Ok(json!({"from": from, "to": version, "step": "install", "result": install_target().await}));
        }
        if matches!(target, UpdateTarget::Git { .. }) {
            if let Some(unreachable) = self.git_host_unreachable(&spec).await? {
                let output = unreachable["output"].clone();
                return Ok(json!({"from": from, "to": version, "step": "check", "result": {
                    "changed": false, "application": "failed", "stage": "install", "target": name, "failedAt": "spec-host",
                    "packageResult": unreachable, "error": {"code": "operation-error", "diagnostic": output},
                }}));
            }
        }
        if let Some(refusal) = approve().await {
            return Ok(refused_before(refusal));
        }
        let previous_registry = self.installed_from.lock().unwrap().get(name).cloned();
        announce("removing");
        let removal = settled("remove", name, self.remove_bundle(name).await);
        if matches!(removal["application"].as_str(), Some("failed" | "cancelled")) {
            return Ok(json!({"from": from, "to": version, "step": "remove", "result": removal}));
        }
        announce("installing");
        let result = install_target().await;
        if !matches!(result["application"].as_str(), Some("failed" | "cancelled")) {
            return Ok(json!({"from": from, "to": version, "step": "install", "result": result}));
        }
        announce("restoring");
        if result["stage"] == "enable" {
            let _ = settled("remove", name, self.remove_bundle(name).await);
        }
        let previous = match &target {
            UpdateTarget::Git { source, .. } => source.clone(),
            UpdateTarget::Registry { .. } => format!("{name}@{from}"),
        };
        let restore = settled(
            "install",
            &previous,
            self.install_bundle(&previous, InstallOptions { enabled: Some(enabled), save_exact, registry: previous_registry, ..Default::default() }).await,
        );
        Ok(json!({"from": from, "to": version, "step": "install", "result": result, "restore": restore}))
    }

    fn plan_git_update(&self, name: &str, origin: &str, options: &UpdateOptions) -> Result<(String, Option<Registry>, bool), Value> {
        let pinned = options.spec.as_deref().and_then(pinned_git_origin);
        let (Some(spec), Some(pinned)) = (options.spec.clone(), pinned) else {
            return Err(json!({"code": "invalid-spec", "diagnostic": format!("{name} is installed from Git and updates only to a Git spec pinned to a full commit")}));
        };
        if pinned != origin {
            return Err(json!({"code": "invalid-spec", "diagnostic": format!("{spec} is not in the repository directory {name} is installed from, {origin}")}));
        }
        Ok((spec, self.registry_for(name, options.registry.clone()), false))
    }

    async fn check_registry_update(&self, name: &str, version: &str, options: &UpdateOptions) -> Result<Result<(String, Option<Registry>, bool), Value>, Failure> {
        let spec = format!("{name}@{version}");
        if options.spec.is_some() {
            return Ok(Err(json!({"code": "invalid-spec", "diagnostic": format!("{name} is installed from a registry and updates only to {spec}")})));
        }
        let plan = registry_plan(self.registry_for(name, options.registry.clone()).as_ref(), &self.registries().await)?;
        let parsed = ParsedInstallSpec::Registry { spec: spec.clone(), name: name.into(), range: None };
        let (answer, registry) = match self.ask_registries(&spec, &VERSION_FIELDS, &plan, &parsed, None).await? {
            RegistryAnswer::Refused { reason, .. } => return Ok(Err(json!({"code": "operation-error", "diagnostic": reason}))),
            RegistryAnswer::Answered { answer, registry, .. } => (answer, registry),
        };
        let facts = version_facts(&answer, name, version);
        if !facts.bundle {
            return Ok(Err(json!({"code": "not-bundle"})));
        }
        match profile::incompatibility(&facts.manifest, &self.profile.dir) {
            Err(error) => Ok(Err(json!({"code": "operation-error", "diagnostic": error.message()}))),
            Ok(Some(issue)) => Ok(Err(json!({"code": "incompatible-version", "incompatible": [issue]}))),
            Ok(None) => Ok(Ok((spec, Some(registry), true))),
        }
    }

    async fn git_host_unreachable(&self, spec: &str) -> Result<Option<Value>, Failure> {
        let parsed = parse_install_spec(spec).map_err(|e| Failure::Other(e.message()))?;
        if !matches!(parsed, ParsedInstallSpec::Git { .. }) {
            return Ok(None);
        }
        let _git_operation = self.operations.read().await;
        let failure = check_git_connection(&parsed, &self.profile.dir, self.config.github_connection_timeout_ms, self.config.output_bytes, &self.lifetime(), &self.package_manager.env).await?;
        if self.aborted() {
            return Err(Failure::Other("This operation was aborted".into()));
        }
        Ok(failure.filter(|f| matches!(f.kind(), "network" | "timeout")).map(|f| Value::Object(f.result)))
    }
}
