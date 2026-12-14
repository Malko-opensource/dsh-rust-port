//! Instruction-file discovery and bounded, abort-aware reads
//! (packages/context/agent-instructions/src/files.ts and config.ts).
use super::render::{
    decode_scope_key, escape_project_display_path, instruction_candidate_group, render_agent_instruction_set,
    scope_for_display_path, InstructionFile, LoadedInstructionFile, RenderedAgentInstructions, AGENTS_GLOBAL_DIRECTORY,
    USER_GLOBAL_DIRECTORIES, USER_GLOBAL_DIRECTORY, USER_GLOBAL_FILE,
};
use crate::plugin_host::registries::Signal;
use crate::plugins::fs::paths;
use crate::plugins::fs::service::{FileSystem, FileType, FsErrorCode, FsTarget};
use std::collections::{HashMap, HashSet};
use std::io::Read;

/// The abort reason text (`signal.throwIfAborted()`).
pub const ABORTED: &str = "This operation was aborted";

fn check(signal: Option<&Signal>) -> Result<(), String> {
    if signal.is_some_and(|signal| *signal.borrow()) {
        return Err(ABORTED.into());
    }
    Ok(())
}

/// Normalized configuration (`ResolvedConfig`).
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedConfig {
    pub dsh_home: String,
    pub agents_home: String,
    /// `os.homedir()`, which decides the `~/.dsh` / `$DSH_HOME` labels.
    pub os_home: String,
    pub project_root_markers: Vec<String>,
    pub instruction_file_candidates: Vec<String>,
    pub local_instruction_file_candidates: Vec<String>,
    pub max_bytes: f64,
    pub max_source_bytes: f64,
}

const DEFAULT_MAX_SOURCE_BYTES: f64 = 1_048_576.0;

fn expand_home(path: &str, home: &str) -> String {
    if path == "~" {
        return home.into();
    }
    if let Some(rest) = path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")) {
        return paths::join(&[home, rest]);
    }
    path.into()
}

/// `resolveRoot` of dsh-home-paths.
fn resolve_root(env: &HashMap<String, String>, name: &str, home: &str, fallback: &str) -> String {
    let selected = match env.get(name) {
        Some(value) if !crate::plugins::fs::schema::js_trim(value).is_empty() => value.clone(),
        _ => paths::join(&[home, fallback]),
    };
    paths::resolve(&[&expand_home(&selected, home)])
}

fn candidates(value: Option<&serde_json::Value>, fallback: &[&str]) -> Result<Vec<String>, String> {
    Ok(match value {
        None | Some(serde_json::Value::Null) => fallback.iter().map(|s| s.to_string()).collect(),
        Some(serde_json::Value::Array(items)) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()
            .ok_or("expected string")?,
        Some(_) => return Err("expected array".into()),
    })
}

fn valid_candidates(list: Vec<String>) -> Vec<String> {
    list.into_iter()
        .filter(|c| !["", ".", ".."].contains(&c.as_str()) && !c.contains(['/', '\\']))
        .collect()
}

impl ResolvedConfig {
    /// `Config` validation plus `resolveConfig` against the process facts.
    pub fn parse(config: &serde_json::Value, env: &HashMap<String, String>, os_home: &str) -> Result<Self, String> {
        let field = |name: &str| config.get(name);
        let max_bytes = match field("maxBytes") {
            Some(serde_json::Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
            None | Some(serde_json::Value::Null) => return Err("$.maxBytes expected number but got undefined".into()),
            Some(other) => return Err(format!("$.maxBytes expected number but got {}", js_text(other))),
        };
        let max_source_bytes = match field("maxSourceBytes") {
            None | Some(serde_json::Value::Null) => DEFAULT_MAX_SOURCE_BYTES,
            Some(serde_json::Value::Number(n)) => {
                let value = n.as_f64().unwrap_or(f64::NAN);
                if value.fract() != 0.0 {
                    return Err(format!("$.maxSourceBytes expected number multiple of 1 but got {}", js_text(&serde_json::json!(value))));
                }
                if value < 1.0 {
                    return Err(format!("$.maxSourceBytes expected number >= 1 but got {}", js_text(&serde_json::json!(value))));
                }
                value
            }
            Some(other) => return Err(format!("$.maxSourceBytes expected number but got {}", js_text(other))),
        };
        let markers = candidates(field("projectRootMarkers"), &[".git"]).map_err(|e| format!("$.projectRootMarkers {e}"))?;
        let base = candidates(field("instructionFileCandidates"), &["AGENTS.md", "CLAUDE.md"])
            .map_err(|e| format!("$.instructionFileCandidates {e}"))?;
        let local = candidates(field("localInstructionFileCandidates"), &["AGENTS.local.md", "CLAUDE.local.md"])
            .map_err(|e| format!("$.localInstructionFileCandidates {e}"))?;
        Ok(Self {
            dsh_home: resolve_root(env, "DSH_HOME", os_home, ".dsh"),
            agents_home: resolve_root(env, "DSH_AGENTS_HOME", os_home, ".agents"),
            os_home: os_home.into(),
            project_root_markers: markers,
            instruction_file_candidates: valid_candidates(base),
            local_instruction_file_candidates: valid_candidates(local),
            max_bytes,
            max_source_bytes,
        })
    }

    fn dsh_home_display(&self) -> String {
        if self.dsh_home == paths::resolve(&[&paths::join(&[&self.os_home, ".dsh"])]) {
            "~/.dsh".into()
        } else {
            "$DSH_HOME".into()
        }
    }

    fn agents_home_display(&self) -> String {
        if self.agents_home == paths::resolve(&[&paths::join(&[&self.os_home, ".agents"])]) {
            "~/.agents".into()
        } else {
            "$DSH_AGENTS_HOME".into()
        }
    }

    /// `userGlobalRoots`: (scope directory, home, display label).
    fn user_global_roots(&self) -> Vec<(&'static str, String, String)> {
        USER_GLOBAL_DIRECTORIES
            .iter()
            .map(|directory| match *directory {
                USER_GLOBAL_DIRECTORY => (USER_GLOBAL_DIRECTORY, self.dsh_home.clone(), self.dsh_home_display()),
                _ => (AGENTS_GLOBAL_DIRECTORY, self.agents_home.clone(), self.agents_home_display()),
            })
            .collect()
    }

    /// `workspaceBaselineIdentity`.
    pub fn baseline_identity(&self, cwd: &str, project_root: &str) -> String {
        let number = |value: f64| serde_json::Value::from(value);
        let int_or = |value: f64| {
            if value.fract() == 0.0 && value.abs() < 9e15 {
                serde_json::Value::from(value as i64)
            } else if value.is_finite() {
                number(value)
            } else {
                serde_json::Value::Null
            }
        };
        let mut map = serde_json::Map::new();
        map.insert("projectRoot".into(), paths::relative(cwd, project_root).into());
        map.insert("projectRootMarkers".into(), serde_json::json!(self.project_root_markers));
        map.insert("maxBytes".into(), int_or(self.max_bytes));
        map.insert("maxSourceBytes".into(), int_or(self.max_source_bytes));
        map.insert("instructionFileCandidates".into(), serde_json::json!(self.instruction_file_candidates));
        map.insert("localInstructionFileCandidates".into(), serde_json::json!(self.local_instruction_file_candidates));
        serde_json::Value::Object(map).to_string()
    }
}

fn js_text(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Number(n) => crate::plugins::fs::schema::js_number(n.as_f64().unwrap_or(f64::NAN)),
        other => other.to_string(),
    }
}

/// Provider metadata of a present candidate.
#[derive(Clone, Debug, Default)]
struct StatInfo {
    target: Option<FsTarget>,
    size: Option<u64>,
    version: Option<String>,
}

enum StatProbe {
    Present(StatInfo),
    Absent,
    Unavailable,
}

fn host_stat_file(path: &str, signal: Option<&Signal>) -> Result<StatProbe, String> {
    check(signal)?;
    let result = std::fs::metadata(path);
    check(signal)?;
    Ok(match result {
        Ok(info) if info.is_file() => StatProbe::Present(StatInfo {
            size: Some(info.len()),
            ..StatInfo::default()
        }),
        Ok(_) => StatProbe::Absent,
        Err(error) if is_missing(&error) => StatProbe::Absent,
        Err(_) => StatProbe::Unavailable,
    })
}

fn is_missing(error: &std::io::Error) -> bool {
    matches!(crate::plugins::fs::service::errno_code(error), Some("ENOENT" | "ENOTDIR"))
}

fn fs_stat_file(path: &str, fs: &dyn FileSystem, signal: Option<&Signal>) -> Result<StatProbe, String> {
    let probe = (|| {
        let target = fs.resolve(path, None, signal).ok()?;
        let info = fs.stat(&target, signal).ok()?;
        Some((target, info))
    })();
    check(signal)?;
    Ok(match probe {
        None => StatProbe::Unavailable,
        Some((target, Some(info))) if info.file_type == FileType::File => StatProbe::Present(StatInfo {
            target: Some(target),
            size: info.size,
            version: Some(info.version),
        }),
        Some(_) => StatProbe::Absent,
    })
}

fn stat_file(path: &str, fs: Option<&dyn FileSystem>, signal: Option<&Signal>) -> Result<StatProbe, String> {
    match fs {
        None => host_stat_file(path, signal),
        Some(fs) => fs_stat_file(path, fs, signal),
    }
}

fn exists_as_marker(path: &str, fs: Option<&dyn FileSystem>, signal: Option<&Signal>) -> Result<bool, String> {
    if let Some(fs) = fs {
        let result = fs.resolve(path, None, signal).and_then(|target| fs.stat(&target, signal));
        return match result {
            Ok(info) => Ok(info.is_some()),
            Err(error) => {
                check(signal)?;
                if error.code == FsErrorCode::NotFound {
                    Ok(false)
                } else {
                    Err(error.message)
                }
            }
        };
    }
    check(signal)?;
    match std::fs::metadata(path) {
        Ok(_) => {
            check(signal)?;
            Ok(true)
        }
        Err(error) => {
            check(signal)?;
            if is_missing(&error) {
                Ok(false)
            } else {
                Err(crate::plugins::spill::cleanup::error_text(&error, "stat", std::path::Path::new(path)))
            }
        }
    }
}

/// `findProjectRoot`: the first ancestor holding a marker, else `cwd`.
pub fn find_project_root(
    cwd: &str,
    markers: &[String],
    fs: Option<&dyn FileSystem>,
    signal: Option<&Signal>,
) -> Result<String, String> {
    let mut current = paths::resolve(&[cwd]);
    loop {
        for marker in markers {
            if exists_as_marker(&paths::join(&[&current, marker]), fs, signal)? {
                return Ok(current);
            }
        }
        let parent = paths::dirname(&current);
        if parent == current {
            return Ok(paths::resolve(&[cwd]));
        }
        current = parent;
    }
}

/// `ancestorChain`: root-to-cwd directories, broadest first.
pub fn ancestor_chain(root: &str, cwd: &str) -> Vec<String> {
    let mut chain = Vec::new();
    let mut current = paths::resolve(&[cwd]);
    let root = paths::resolve(&[root]);
    while current != root {
        chain.push(current.clone());
        let parent = paths::dirname(&current);
        if parent == current {
            break;
        }
        current = parent;
    }
    chain.push(root);
    chain.reverse();
    chain
}

/// `descendantDirsBetween`.
pub fn descendant_dirs_between(root: &str, touched: &str) -> Vec<String> {
    let root = paths::resolve(&[root]);
    let target = if paths::is_absolute(touched) {
        paths::resolve(&[touched])
    } else {
        paths::resolve(&[&root, touched])
    };
    let target_dir = paths::dirname(&target);
    let rel = paths::relative(&root, &target_dir);
    if rel.is_empty() || rel.starts_with("..") || paths::is_absolute(&rel) {
        return vec![];
    }
    ancestor_chain(&root, &target_dir).split_off(1)
}

/// `relativeDisplay`.
pub fn relative_display(root: &str, path: &str) -> String {
    escape_project_display_path(&paths::relative(root, path))
}

#[derive(Clone, Debug)]
struct Discovered {
    absolute_path: String,
    display_path: String,
    info: StatInfo,
}

fn discover(
    config: &ResolvedConfig,
    cwd: &str,
    project_root: Option<&str>,
    fs: Option<&dyn FileSystem>,
    signal: Option<&Signal>,
) -> Result<Vec<Discovered>, String> {
    let mut files: Vec<Discovered> = Vec::new();
    let mut seen = HashSet::new();
    let mut add = |file: Discovered| {
        if seen.insert(file.absolute_path.clone()) {
            files.push(file);
        }
    };
    for (_, home, display) in config.user_global_roots() {
        let absolute_path = paths::join(&[&home, USER_GLOBAL_FILE]);
        if let StatProbe::Present(info) = stat_file(&absolute_path, fs, signal)? {
            add(Discovered {
                absolute_path,
                display_path: format!("{display}/{USER_GLOBAL_FILE}"),
                info,
            });
        }
    }
    let cwd = paths::resolve(&[cwd]);
    let project_root = match project_root {
        Some(root) => root.to_owned(),
        None => find_project_root(&cwd, &config.project_root_markers, fs, signal)?,
    };
    for dir in ancestor_chain(&project_root, &cwd) {
        for list in [&config.instruction_file_candidates, &config.local_instruction_file_candidates] {
            for candidate in list {
                let path = paths::join(&[&dir, candidate]);
                if let StatProbe::Present(info) = stat_file(&path, fs, signal)? {
                    add(Discovered {
                        display_path: relative_display(&project_root, &path),
                        absolute_path: path,
                        info,
                    });
                }
            }
        }
    }
    Ok(files)
}

/// `discoverBaselineInstructionFiles` (host reads).
pub fn discover_baseline_instruction_files(config: &ResolvedConfig, cwd: &str) -> Result<Vec<InstructionFile>, String> {
    Ok(discover(config, cwd, None, None, None)?
        .into_iter()
        .map(|file| InstructionFile {
            absolute_path: file.absolute_path,
            display_path: file.display_path,
        })
        .collect())
}

/// `readBounded`: the content, or `None` when over the cap or unreadable.
fn read_bounded(
    absolute_path: &str,
    info: &StatInfo,
    max_source_bytes: f64,
    fs: Option<&dyn FileSystem>,
    signal: Option<&Signal>,
) -> Result<Option<String>, String> {
    check(signal)?;
    if info.size.is_some_and(|size| size as f64 > max_source_bytes) {
        return Ok(None);
    }
    let within = match (fs, &info.target) {
        (Some(fs), Some(target)) => {
            let Ok(chunks) = fs.stream_text(target, signal) else {
                check(signal)?;
                return Ok(None);
            };
            let mut parts = String::new();
            let mut bytes = 0_f64;
            for chunk in chunks {
                check(signal)?;
                let Ok(chunk) = chunk else {
                    check(signal)?;
                    return Ok(None);
                };
                bytes += chunk.len() as f64;
                if bytes > max_source_bytes {
                    return Ok(None);
                }
                parts.push_str(&chunk);
            }
            parts
        }
        _ => {
            let Ok(mut file) = std::fs::File::open(absolute_path) else {
                check(signal)?;
                return Ok(None);
            };
            let mut raw = Vec::new();
            let mut buffer = [0_u8; 65_536];
            loop {
                check(signal)?;
                match file.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(n) => {
                        raw.extend_from_slice(&buffer[..n]);
                        if raw.len() as f64 > max_source_bytes {
                            return Ok(None);
                        }
                    }
                    Err(_) => {
                        check(signal)?;
                        return Ok(None);
                    }
                }
            }
            // createReadStream's utf8 decoder: invalid sequences become U+FFFD.
            let text = String::from_utf8_lossy(&raw).into_owned();
            if text.len() as f64 > max_source_bytes {
                return Ok(None);
            }
            text
        }
    };
    check(signal)?;
    Ok(Some(within))
}

/// `dedupInstructionFilesByCandidateGroup`.
pub fn dedup_by_candidate_group(files: &[LoadedInstructionFile]) -> Vec<LoadedInstructionFile> {
    let mut kept_digests: HashMap<String, HashSet<String>> = HashMap::new();
    let mut kept = Vec::new();
    for file in files {
        let group = instruction_candidate_group(&scope_for_display_path(&file.display_path));
        let digest = trimmed_digest(&file.content);
        if kept_digests.entry(group).or_default().insert(digest) {
            kept.push(file.clone());
        }
    }
    kept
}

/// `instructionContentSha1`.
pub fn content_sha1(content: &str) -> String {
    sha1_smol::Sha1::from(content.as_bytes()).digest().to_string()
}

/// `trimmedInstructionDigest`.
pub fn trimmed_digest(content: &str) -> String {
    content_sha1(crate::plugins::fs::schema::js_trim(content))
}

/// A rendered baseline with its read, deduplicated and retained files.
#[derive(Clone, Debug)]
pub struct RenderedInstructionSet {
    pub rendered: RenderedAgentInstructions,
    pub observed: Vec<LoadedInstructionFile>,
    pub deduped: Vec<LoadedInstructionFile>,
    pub included: Vec<LoadedInstructionFile>,
}

/// `loadBaselineInstructionSet`.
pub fn load_baseline_instruction_set(
    config: &ResolvedConfig,
    cwd: &str,
    project_root: Option<&str>,
    replace_previous_baseline: Option<bool>,
    fs: Option<&dyn FileSystem>,
    signal: Option<&Signal>,
) -> Result<Option<RenderedInstructionSet>, String> {
    if config.max_bytes <= 0.0 || !config.max_bytes.is_finite() {
        return Ok(None);
    }
    if config.max_source_bytes <= 0.0 || !config.max_source_bytes.is_finite() {
        return Ok(None);
    }
    let discovered = discover(config, cwd, project_root, fs, signal)?;
    let mut loaded = Vec::new();
    for file in discovered {
        if let Some(content) = read_bounded(&file.absolute_path, &file.info, config.max_source_bytes, fs, signal)? {
            loaded.push(LoadedInstructionFile {
                absolute_path: file.absolute_path,
                display_path: file.display_path,
                content,
                version: file.info.version,
            });
        }
    }
    let kept = dedup_by_candidate_group(&loaded);
    let replace = replace_previous_baseline == Some(true);
    if kept.is_empty() {
        if !replace {
            return Ok(None);
        }
        let (rendered, included) = render_agent_instruction_set(&[], config.max_bytes, true);
        return Ok(Some(RenderedInstructionSet {
            rendered,
            observed: vec![],
            deduped: vec![],
            included,
        }));
    }
    let kept_paths: HashSet<&str> = kept.iter().map(|file| file.absolute_path.as_str()).collect();
    let (rendered, included) = render_agent_instruction_set(&kept, config.max_bytes, replace);
    let deduped = loaded.iter().filter(|file| !kept_paths.contains(file.absolute_path.as_str())).cloned().collect();
    Ok(Some(RenderedInstructionSet {
        rendered,
        observed: loaded,
        deduped,
        included,
    }))
}

/// `loadBaselineInstructions`.
pub fn load_baseline_instructions(
    config: &ResolvedConfig,
    cwd: &str,
    fs: Option<&dyn FileSystem>,
) -> Result<Option<RenderedAgentInstructions>, String> {
    Ok(load_baseline_instruction_set(config, cwd, None, None, fs, None)?.map(|set| set.rendered))
}

/// `scopeInstructionFile`.
pub fn scope_instruction_file(scope: &str, project_root: &str, config: &ResolvedConfig) -> InstructionFile {
    let (directory, candidate_name) = decode_scope_key(scope);
    let global = config.user_global_roots().into_iter().find(|(dir, _, _)| *dir == directory);
    let dir = match &global {
        Some((_, home, _)) => home.clone(),
        None if directory == "." => project_root.to_owned(),
        None => paths::join(&[project_root, &directory]),
    };
    let absolute_path = paths::join(&[&dir, &candidate_name]);
    InstructionFile {
        display_path: match global {
            None => relative_display(project_root, &absolute_path),
            Some((_, _, display)) => format!("{display}/{candidate_name}"),
        },
        absolute_path,
    }
}

/// A probed scope candidate.
#[derive(Clone, Debug)]
pub struct ProbedInstructionFile {
    pub absolute_path: String,
    pub display_path: String,
    pub target: FsTarget,
    pub version: String,
    pub size: Option<u64>,
}

/// `ScopeInstructionProbe`.
pub enum ScopeProbe {
    Present(ProbedInstructionFile),
    Absent,
    Unavailable,
}

/// `probeScopeInstruction`.
pub fn probe_scope_instruction(
    scope: &str,
    project_root: &str,
    config: &ResolvedConfig,
    fs: &dyn FileSystem,
    signal: Option<&Signal>,
) -> Result<ScopeProbe, String> {
    let candidate = scope_instruction_file(scope, project_root, config);
    let probed = fs
        .resolve(&candidate.absolute_path, None, signal)
        .and_then(|target| fs.stat(&target, signal).map(|info| (target, info)));
    let (target, info) = match probed {
        Ok(found) => found,
        Err(_) => {
            check(signal)?;
            return Ok(ScopeProbe::Unavailable);
        }
    };
    match info {
        Some(info) if info.file_type == FileType::File => Ok(ScopeProbe::Present(ProbedInstructionFile {
            absolute_path: candidate.absolute_path,
            display_path: candidate.display_path,
            target,
            version: info.version,
            size: info.size,
        })),
        _ => Ok(ScopeProbe::Absent),
    }
}

/// `readScopeInstruction`.
pub fn read_scope_instruction(
    file: &ProbedInstructionFile,
    max_source_bytes: f64,
    fs: &dyn FileSystem,
    signal: Option<&Signal>,
) -> Result<Option<LoadedInstructionFile>, String> {
    let info = StatInfo {
        target: Some(file.target.clone()),
        size: file.size,
        version: Some(file.version.clone()),
    };
    Ok(read_bounded(&file.absolute_path, &info, max_source_bytes, Some(fs), signal)?.map(|content| LoadedInstructionFile {
        absolute_path: file.absolute_path.clone(),
        display_path: file.display_path.clone(),
        content,
        version: Some(file.version.clone()),
    }))
}
