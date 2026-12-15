//! `@deepseek-ai/dsh-skill-filesystem` (packages/skill/skill-filesystem):
//! skills discovered from `SKILL.md` front matter under project, custom,
//! user and bundled roots, served through the `skills` provider registry.
//!
//! Roots are watched by [`super::watch`] (the original's Chokidar
//! `SkillWatchManager`), and first-party `write`/`edit` observations on
//! `fs/observed` invalidate synchronously. Roots under the packaged root read
//! the packaged file catalog, as the interim provider did; that catalog is
//! immutable, so those roots are not watched.
use super::registry::{
    is_skill_name, skills, Invocation, LookupOptions, Observation, ProviderControl, ResourceBase, SkillCandidate,
    SkillDefinition, SkillProvider, SkillSummary, BUNDLED_SKILL_RANK,
};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::fs::paths;
use crate::plugins::fs::service::{FileType, FsErrorCode, FsService, ObservedEvent};
use serde_json::{json, Map, Value};
use std::sync::{Arc, Mutex};

const PROJECT_DSH_RANK: f64 = 100.0;
const PROJECT_AGENTS_RANK: f64 = 200.0;
const CUSTOM_RANK: f64 = 300.0;
const USER_DSH_RANK: f64 = 400.0;
const USER_AGENTS_RANK: f64 = 500.0;

/// One skill root.
#[derive(Clone, Debug)]
pub struct SkillRoot {
    pub path: String,
    pub source: &'static str,
    pub rank: f64,
    pub skip_system: bool,
    pub trusted_host: bool,
    pub project_root: Option<String>,
}

/// Resolved configuration.
#[derive(Clone, Debug)]
pub struct FilesystemConfig {
    pub provider_name: String,
    pub include_default_roots: bool,
    pub dsh_home: String,
    pub agents_home: String,
    pub custom_skill_dirs: Vec<String>,
    pub bundled_skill_dir: Option<String>,
    pub watch: super::watch::WatchConfig,
}

fn string_field(config: &Value, key: &str) -> Result<Option<String>, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(other) => Err(format!("$.{key} expected string but got {other}")),
    }
}

impl FilesystemConfig {
    /// The schema of skill-filesystem against the process facts.
    pub fn parse(config: &Value, env: &std::collections::HashMap<String, String>, os_home: &str) -> Result<Self, String> {
        let provider_name = string_field(config, "providerName")?.unwrap_or_else(|| "filesystem".into());
        if provider_name.is_empty() {
            return Err("$.providerName expected string with length >= 1 but got ".into());
        }
        let include = match config.get("includeDefaultRoots") {
            None | Some(Value::Null) => true,
            Some(Value::Bool(b)) => *b,
            Some(other) => return Err(format!("$.includeDefaultRoots expected boolean but got {other}")),
        };
        let custom = match config.get("customSkillDirs") {
            None | Some(Value::Null) => vec![],
            Some(Value::Array(items)) => items
                .iter()
                .map(|i| i.as_str().map(|s| resolve_root(s)))
                .collect::<Option<Vec<_>>>()
                .ok_or("$.customSkillDirs expected string")?,
            Some(other) => return Err(format!("$.customSkillDirs expected array but got {other}")),
        };
        let home = |configured: Option<String>, env_name: &str, fallback: &str| {
            let selected = configured.unwrap_or_else(|| match env.get(env_name) {
                Some(value) if !value.trim().is_empty() => value.clone(),
                _ => paths::join(&[os_home, fallback]),
            });
            let expanded = if selected == "~" {
                os_home.to_owned()
            } else if let Some(rest) = selected.strip_prefix("~/") {
                paths::join(&[os_home, rest])
            } else {
                selected
            };
            paths::resolve(&[&expanded])
        };
        // `resolveWatchConfig`.
        let mut numbers = [0.0; 3];
        for (slot, (key, default)) in [("watchStabilityThresholdMs", 200.0), ("watchPollIntervalMs", 100.0), ("watchMaxProjects", 128.0)].into_iter().enumerate() {
            let value = match config.get(key) {
                None | Some(Value::Null) => default,
                Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
                Some(other) => return Err(format!("$.{key} expected number but got {other}")),
            };
            if value.fract() != 0.0 || value < 1.0 {
                return Err(format!("skill-filesystem: {key} must be a positive integer"));
            }
            numbers[slot] = value;
        }
        let mut flags = [true, false, true];
        for (slot, key) in ["watch", "watchUsePolling", "watchFollowSymlinks"].into_iter().enumerate() {
            match config.get(key) {
                None | Some(Value::Null) => {}
                Some(Value::Bool(flag)) => flags[slot] = *flag,
                Some(other) => return Err(format!("$.{key} expected boolean but got {other}")),
            }
        }
        let watch = super::watch::WatchConfig {
            enabled: flags[0],
            use_polling: flags[1],
            stability: std::time::Duration::from_millis(numbers[0].min(u64::MAX as f64) as u64),
            poll: std::time::Duration::from_millis(numbers[1].min(u64::MAX as f64) as u64),
            max_projects: numbers[2].min(usize::MAX as f64) as usize,
            follow_symlinks: flags[2],
        };
        let bundled = string_field(config, "bundledSkillDir")?
            .or_else(|| include.then(|| env.get("DSH_BUNDLED_SKILL_DIR").cloned()).flatten())
            .map(|dir| resolve_root(&dir));
        Ok(Self {
            provider_name,
            include_default_roots: include,
            dsh_home: home(string_field(config, "dshHome")?, "DSH_HOME", ".dsh"),
            agents_home: home(string_field(config, "agentsHome")?, "DSH_AGENTS_HOME", ".agents"),
            custom_skill_dirs: custom,
            bundled_skill_dir: bundled,
            watch,
        })
    }
}

/// `join(parent, name)`; under the packaged virtual root the namespace stays
/// in `/` form on every host (a host join would turn it into `\\$dsh-packaged`
/// on Windows and miss the packaged lookup).
fn child_path(parent: &str, name: &str) -> String {
    if parent.starts_with(crate::plugins::PACKAGED_ROOT) {
        format!("{}/{name}", parent.trim_end_matches('/'))
    } else {
        paths::join(&[parent, name])
    }
}

fn resolve_root(path: &str) -> String {
    if path.starts_with(crate::plugins::PACKAGED_ROOT) {
        path.to_owned()
    } else {
        paths::resolve(&[path])
    }
}

/// The parsed front matter of one skill file.
#[derive(Clone, Debug)]
pub struct ParsedSkill {
    pub path: String,
    pub name: String,
    pub description: String,
    pub when_to_use: Option<String>,
    pub invocation: Invocation,
    pub metadata: Option<Map<String, Value>>,
    pub content: String,
}

/// `parseFrontmatter`: (data, body).
pub fn parse_frontmatter(raw: &str) -> Result<Option<(Map<String, Value>, String)>, String> {
    let Some(first_end) = raw.find('\n') else {
        return Ok(None);
    };
    let first = &raw[..first_end];
    if first.strip_suffix('\r').unwrap_or(first) != "---" {
        return Ok(None);
    }
    let start = first_end + 1;
    let mut line_start = start;
    loop {
        let next = raw[line_start..].find('\n').map(|i| i + line_start);
        let line_end = next.unwrap_or(raw.len());
        let line = &raw[line_start..line_end];
        if line.strip_suffix('\r').unwrap_or(line) == "---" {
            let yaml = &raw[start..line_start];
            let body = next.map_or("", |n| &raw[n + 1..]);
            let parsed = crate::profile_yaml::document(yaml)?;
            return Ok(match parsed {
                Value::Object(map) => Some((map, body.to_owned())),
                _ => None,
            });
        }
        match next {
            None => return Ok(None),
            Some(n) => line_start = n + 1,
        }
    }
}

fn frontmatter_boolean(data: &Map<String, Value>, key: &str) -> Result<Option<bool>, String> {
    let Some(value) = data.get(key) else {
        return Ok(None);
    };
    match value {
        Value::Bool(b) => return Ok(Some(*b)),
        Value::Number(n) if n.as_f64() == Some(1.0) => return Ok(Some(true)),
        Value::Number(n) if n.as_f64() == Some(0.0) => return Ok(Some(false)),
        Value::String(s) => match s.to_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => return Ok(Some(true)),
            "0" | "false" | "no" | "off" => return Ok(Some(false)),
            _ => {}
        },
        _ => {}
    }
    Err(format!("TypeError: frontmatter field \"{key}\" must be a boolean"))
}

fn invocation_policy(data: &Map<String, Value>) -> Result<Invocation, String> {
    for (legacy, canonical) in [
        ("disableModelInvocation", "disable-model-invocation"),
        ("modelInvocable", "disable-model-invocation"),
        ("userInvocable", "user-invocable"),
    ] {
        if data.contains_key(legacy) {
            return Err(format!("Error: frontmatter field \"{legacy}\" is unsupported; use \"{canonical}\""));
        }
    }
    Ok(Invocation {
        model_invocable: frontmatter_boolean(data, "disable-model-invocation")? != Some(true),
        user_invocable: frontmatter_boolean(data, "user-invocable")? != Some(false),
    })
}

/// `parseSkillFile` over already-read text; `None` (with a warning) when ignored.
pub fn parse_skill_text(path: &str, raw: &str, warn: &dyn Fn(String)) -> Option<ParsedSkill> {
    let parsed = match parse_frontmatter(raw) {
        Err(error) => {
            warn(format!("skill file {path} ignored: invalid YAML frontmatter: {error}"));
            return None;
        }
        Ok(None) => {
            warn(format!("skill file {path} ignored: missing YAML frontmatter"));
            return None;
        }
        Ok(Some(parsed)) => parsed,
    };
    let (data, body) = parsed;
    let text = |key: &str| data.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
    let (Some(name), Some(description)) = (text("name"), text("description")) else {
        warn(format!("skill file {path} ignored: frontmatter requires name and description"));
        return None;
    };
    if !is_skill_name(&name) {
        warn(format!("skill file {path} ignored: invalid skill name \"{name}\""));
        return None;
    }
    let invocation = match invocation_policy(&data) {
        Ok(policy) => policy,
        Err(error) => {
            warn(format!("skill file {path} ignored: invalid invocation frontmatter: {error}"));
            return None;
        }
    };
    Some(ParsedSkill {
        path: path.into(),
        name,
        description,
        when_to_use: text("whenToUse"),
        invocation,
        metadata: data.get("metadata").and_then(Value::as_object).cloned(),
        content: crate::plugins::fs::schema::js_trim(&body).to_owned(),
    })
}

/// The file-system skill provider.
pub struct FileSystemSkillProvider {
    ctx: Context,
    config: FilesystemConfig,
    _control: ProviderControl,
    watch: Arc<super::watch::WatchManager>,
}

impl Drop for FileSystemSkillProvider {
    fn drop(&mut self) {
        self.watch.dispose();
    }
}

enum EntryKind {
    Directory,
    File,
    Other,
}

struct RootEntry {
    name: String,
    kind: EntryKind,
    path: String,
}

fn packaged_files() -> &'static Map<String, Value> {
    static EMPTY: std::sync::LazyLock<Map<String, Value>> = std::sync::LazyLock::new(Map::new);
    crate::plugins::captured::CATALOG["packagedFiles"].as_object().unwrap_or(&EMPTY)
}

impl FileSystemSkillProvider {
    fn fs(&self, root: &SkillRoot) -> Option<Arc<FsService>> {
        if root.trusted_host {
            return None;
        }
        self.ctx.get::<FsService>("fs")
    }

    fn roots(&self, cwd: Option<&str>) -> Vec<SkillRoot> {
        let root = |path: String, source: &'static str, rank: f64| SkillRoot {
            path,
            source,
            rank,
            skip_system: false,
            trusted_host: false,
            project_root: None,
        };
        let mut roots = Vec::new();
        if let (true, Some(cwd)) = (self.config.include_default_roots, cwd) {
            let project = self.find_project_root(&paths::resolve(&[cwd]));
            for (child, source, rank) in [(".dsh/skills", "project-dsh", PROJECT_DSH_RANK), (".agents/skills", "project-agents", PROJECT_AGENTS_RANK)] {
                let mut entry = root(paths::join(&[&project, child]), source, rank);
                entry.project_root = Some(project.clone());
                roots.push(entry);
            }
        }
        roots.extend(self.config.custom_skill_dirs.iter().map(|p| root(p.clone(), "custom", CUSTOM_RANK)));
        if self.config.include_default_roots {
            let mut user = root(paths::join(&[&self.config.dsh_home, "skills"]), "user-dsh", USER_DSH_RANK);
            user.skip_system = true;
            roots.push(user);
            roots.push(root(paths::join(&[&self.config.agents_home, "skills"]), "user-agents", USER_AGENTS_RANK));
        }
        if let Some(bundled) = &self.config.bundled_skill_dir {
            let mut bundled = root(bundled.clone(), "bundled", BUNDLED_SKILL_RANK);
            bundled.trusted_host = true;
            roots.push(bundled);
        }
        roots
    }

    fn find_project_root(&self, cwd: &str) -> String {
        let fs = self.ctx.get::<FsService>("fs");
        let mut current = cwd.to_owned();
        loop {
            let marker = paths::join(&[&current, ".git"]);
            let exists = match &fs {
                Some(fs) => fs.resolve(&marker, None, None).ok().is_some_and(|t| matches!(fs.stat(&t, None), Ok(Some(_)))),
                None => std::fs::metadata(&marker).is_ok(),
            };
            if exists {
                return current;
            }
            let parent = paths::dirname(&current);
            if parent == current {
                return cwd.to_owned();
            }
            current = parent;
        }
    }

    fn list_entries(&self, root: &SkillRoot) -> Result<Vec<RootEntry>, String> {
        if let Some(relative) = root.path.strip_prefix(crate::plugins::PACKAGED_ROOT) {
            let prefix = format!("{}/", relative.trim_start_matches('/'));
            let mut names: Vec<(String, EntryKind)> = Vec::new();
            for path in packaged_files().keys() {
                let Some(rest) = path.strip_prefix(&prefix) else { continue };
                let (first, deeper) = match rest.split_once('/') {
                    Some((first, _)) => (first, true),
                    None => (rest, false),
                };
                if !names.iter().any(|(n, _)| n == first) {
                    names.push((first.to_owned(), if deeper { EntryKind::Directory } else { EntryKind::File }));
                }
            }
            return Ok(names
                .into_iter()
                .map(|(name, kind)| RootEntry { path: child_path(&root.path, &name), name, kind })
                .collect());
        }
        if let Some(fs) = self.fs(root) {
            let listed = fs.resolve(&root.path, None, None).and_then(|target| fs.list_dir(&target, None));
            return match listed {
                Ok(entries) => Ok(entries
                    .into_iter()
                    .map(|entry| RootEntry {
                        name: entry.name.clone(),
                        kind: match entry.file_type {
                            FileType::Directory => EntryKind::Directory,
                            FileType::File => EntryKind::File,
                            FileType::Other => EntryKind::Other,
                        },
                        path: entry.target.display_path,
                    })
                    .collect()),
                Err(error) if matches!(error.code, FsErrorCode::NotFound | FsErrorCode::NotDirectory) => Ok(vec![]),
                Err(error) => Err(error.message),
            };
        }
        let entries = match std::fs::read_dir(&root.path) {
            Ok(entries) => entries,
            Err(error) if matches!(crate::plugins::fs::service::errno_code(&error), Some("ENOENT" | "ENOTDIR")) => return Ok(vec![]),
            Err(error) => return Err(crate::plugins::spill::cleanup::error_text(&error, "scandir", std::path::Path::new(&root.path))),
        };
        let mut result = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = paths::join(&[&root.path, &name]);
            let kind = match entry.file_type() {
                Ok(t) if t.is_dir() => EntryKind::Directory,
                Ok(t) if t.is_file() => EntryKind::File,
                Ok(t) if t.is_symlink() => match std::fs::metadata(&path) {
                    Ok(m) if m.is_dir() => EntryKind::Directory,
                    Ok(m) if m.is_file() => EntryKind::File,
                    Ok(_) => EntryKind::Other,
                    Err(error) => {
                        self.ctx.warn(format!(
                            "skill entry {path} ignored: failed to follow symbolic link: {}",
                            crate::plugins::spill::cleanup::error_text(&error, "stat", std::path::Path::new(&path))
                        ));
                        EntryKind::Other
                    }
                },
                _ => EntryKind::Other,
            };
            result.push(RootEntry { name, kind, path });
        }
        Ok(result)
    }

    /// `readSkillText`: (resolved path, text), `None` when absent.
    fn read_text(&self, path: &str, trusted: bool) -> Result<Option<(String, String)>, String> {
        if let Some(relative) = path.strip_prefix(crate::plugins::PACKAGED_ROOT) {
            return Ok(packaged_files()
                .get(relative.trim_start_matches('/'))
                .and_then(Value::as_str)
                .map(|text| (path.to_owned(), text.to_owned())));
        }
        let fs = if trusted { None } else { self.ctx.get::<FsService>("fs") };
        if let Some(fs) = fs {
            let absent = |code: FsErrorCode| matches!(code, FsErrorCode::NotFound | FsErrorCode::NotDirectory);
            let target = match fs.resolve(path, None, None) {
                Ok(target) => target,
                Err(error) if absent(error.code) => return Ok(None),
                Err(error) => return Err(error.message),
            };
            match fs.stat(&target, None) {
                Ok(Some(info)) if info.file_type == FileType::File => {}
                Ok(_) => return Ok(None),
                Err(error) if absent(error.code) => return Ok(None),
                Err(error) => return Err(error.message),
            }
            return match fs.read_text(&target, None) {
                Ok(text) => Ok(Some((fs.process_path(&target), text))),
                Err(error) if absent(error.code) => Ok(None),
                Err(error) if error.code == FsErrorCode::NotText => {
                    self.ctx.warn(format!(
                        "skill file {path} ignored: failed to read text file at {}: {}: {}",
                        target.display_path, "FsError", error.message
                    ));
                    Ok(None)
                }
                Err(error) => Err(error.message),
            };
        }
        // `realpath`: Node's spelling, without the `\\?\` prefix Windows returns.
        let resolved = match std::fs::canonicalize(path) {
            Ok(resolved) => {
                let text = resolved.to_string_lossy().into_owned();
                if cfg!(windows) {
                    crate::plugins::permissions::sandbox::node_realpath_spelling(&text)
                } else {
                    text
                }
            }
            Err(error) if matches!(crate::plugins::fs::service::errno_code(&error), Some("ENOENT" | "ENOTDIR")) => return Ok(None),
            Err(error) => {
                return Err(format!(
                    "failed to read skill file {path}: {}",
                    crate::plugins::spill::cleanup::error_text(&error, "realpath", std::path::Path::new(path))
                ))
            }
        };
        match std::fs::read(&resolved) {
            Ok(bytes) => Ok(Some((resolved, String::from_utf8_lossy(&bytes).into_owned()))),
            Err(error) if matches!(crate::plugins::fs::service::errno_code(&error), Some("ENOENT" | "ENOTDIR")) => Ok(None),
            Err(error) => Err(format!(
                "failed to read skill file {path}: {}",
                crate::plugins::spill::cleanup::error_text(&error, "open", std::path::Path::new(&resolved))
            )),
        }
    }

    fn parse_file(&self, path: &str, trusted: bool) -> Result<Option<ParsedSkill>, String> {
        let Some((resolved, raw)) = self.read_text(path, trusted)? else {
            return Ok(None);
        };
        let ctx = self.ctx.clone();
        Ok(parse_skill_text(&resolved, &raw, &move |message| ctx.warn(message)))
    }

    fn discover_root(&self, root: &SkillRoot) -> Result<Vec<SkillCandidate>, String> {
        let mut entries = self.list_entries(root)?;
        // `a.name.localeCompare(b.name)`: ICU collation in the host's default
        // locale, as V8 resolves it (`crate::js_text`).
        match crate::js_text::collator(&crate::js_text::host_locale()) {
            Ok(collator) => entries.sort_by(|a, b| collator.compare(&a.name, &b.name)),
            Err(_) => entries.sort_by(|a, b| a.name.cmp(&b.name)),
        }
        let mut skills = Vec::new();
        for entry in entries {
            if root.skip_system && entry.name == ".system" {
                continue;
            }
            let (path, directory) = match entry.kind {
                EntryKind::Directory => (child_path(&entry.path, "SKILL.md"), entry.path.clone()),
                EntryKind::File if entry.name.ends_with(".md") => (entry.path.clone(), root.path.clone()),
                _ => continue,
            };
            let Some(parsed) = self.parse_file(&path, root.trusted_host)? else { continue };
            skills.push(SkillCandidate {
                summary: SkillSummary {
                    path: Some(parsed.path),
                    name: parsed.name,
                    description: parsed.description,
                    when_to_use: parsed.when_to_use,
                    invocation: parsed.invocation,
                    source: root.source.into(),
                    provider: self.config.provider_name.clone(),
                    resource_base: Some(ResourceBase::Directory(directory.clone())),
                },
                rank: root.rank,
                locator: json!({"path": path, "directory": directory}),
                metadata: parsed.metadata,
            });
        }
        Ok(skills)
    }
}

impl SkillProvider for FileSystemSkillProvider {
    fn name(&self) -> String {
        self.config.provider_name.clone()
    }

    fn list<'a>(&'a self, options: &'a LookupOptions) -> BoxFuture<'a, Result<Observation, String>> {
        Box::pin(async move {
            let roots = self.roots(options.cwd.as_deref());
            let mut complete = true;
            let watched: Vec<super::watch::WatchRoot> = roots
                .iter()
                .filter(|root| !root.path.starts_with(crate::plugins::PACKAGED_ROOT))
                .map(|root| super::watch::WatchRoot {
                    path: root.path.clone(),
                    skip_system: root.skip_system,
                    project_root: root.project_root.clone(),
                })
                .collect();
            if self.watch.observe_roots(&watched).is_err() {
                complete = false;
            }
            let mut candidates = Vec::new();
            for root in roots {
                if options.signal.as_ref().is_some_and(|s| *s.borrow()) {
                    return Err(crate::plugins::context::instructions::files::ABORTED.into());
                }
                match self.discover_root(&root) {
                    Ok(found) => candidates.extend(found),
                    Err(error) => {
                        complete = false;
                        self.ctx.warn(format!(
                            "skill root \"{}\" skipped: Error: {error}. Other roots remain available; check this directory's permissions and symlinks. Discovery retries on the next lookup.",
                            root.path
                        ));
                    }
                }
            }
            Ok(Observation { candidates, complete })
        })
    }

    fn get<'a>(
        &'a self,
        candidate: &'a SkillCandidate,
        _options: &'a LookupOptions,
    ) -> BoxFuture<'a, Result<Option<SkillDefinition>, String>> {
        Box::pin(async move {
            let path = candidate.locator["path"].as_str().unwrap_or_default();
            let directory = candidate.locator["directory"].as_str().unwrap_or_default();
            let Some(parsed) = self.parse_file(path, candidate.summary.source == "bundled")? else {
                return Ok(None);
            };
            Ok(Some(SkillDefinition {
                summary: SkillSummary {
                    path: Some(parsed.path),
                    name: parsed.name,
                    description: parsed.description,
                    when_to_use: parsed.when_to_use,
                    invocation: parsed.invocation,
                    source: candidate.summary.source.clone(),
                    provider: self.config.provider_name.clone(),
                    resource_base: Some(ResourceBase::Directory(directory.into())),
                },
                content: parsed.content,
                metadata: parsed.metadata,
            }))
        })
    }
}

/// Mount with explicit process facts (test seam).
pub fn mount(ctx: &Context, config: &Value, env: &std::collections::HashMap<String, String>, os_home: &str) -> Result<(), String> {
    let config = FilesystemConfig::parse(config, env, os_home)?;
    let registry = skills(ctx).ok_or("the skills service is unavailable")?;
    let owner = ctx.clone();
    let manager: Arc<Mutex<Option<std::sync::Weak<super::watch::WatchManager>>>> = Arc::default();
    let slot = manager.clone();
    registry.register_provider(ctx, move |control| {
        let invalidator = control.clone();
        let logger = owner.clone();
        let watch = super::watch::WatchManager::new(
            config.watch.clone(),
            move || invalidator.invalidate(),
            move |message| logger.warn(message),
        );
        *slot.lock().unwrap() = Some(Arc::downgrade(&watch));
        Ok(Arc::new(FileSystemSkillProvider { ctx: owner, config, _control: control, watch }) as Arc<dyn SkillProvider>)
    })?;
    let watch = manager.lock().unwrap().clone();
    let teardown = watch.clone();
    ctx.effect(move || {
        if let Some(watch) = teardown.and_then(|weak| weak.upgrade()) {
            watch.dispose();
        }
    })?;
    ctx.on::<ObservedEvent>(Arc::new(move |target, _observation, actor| {
        if matches!(actor.tool_name.as_deref(), Some("edit" | "write")) {
            if let Some(watch) = watch.as_ref().and_then(std::sync::Weak::upgrade) {
                watch.observe_host_mutation(&target.display_path);
            }
        }
        Ok(())
    }))?;
    Ok(())
}

/// `apply` of `@deepseek-ai/dsh-skill-filesystem`.
/// The host's resolved DSH home (`facts.home`) stands in for `$DSH_HOME`
/// when neither the config nor the environment names one.
pub fn apply(ctx: &Context, mut config: Value) -> Result<(), String> {
    let facts = ctx.facts();
    let home = facts.env.get("HOME").cloned().unwrap_or_else(paths::homedir);
    let mut env = facts.env.clone();
    if !env.get("DSH_HOME").is_some_and(|value| !value.trim().is_empty()) && !facts.home.as_os_str().is_empty() {
        env.insert("DSH_HOME".into(), facts.home.to_string_lossy().into_owned());
    }
    if config.is_null() {
        config = Value::Object(Map::new());
    }
    mount(ctx, &config, &env, &home)
}
