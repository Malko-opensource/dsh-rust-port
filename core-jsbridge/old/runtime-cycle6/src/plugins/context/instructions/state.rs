//! Session-visible workspace instruction state and dynamic reconciliation
//! (packages/context/agent-instructions/src/state.ts).
use super::files::{
    ancestor_chain, content_sha1, descendant_dirs_between, probe_scope_instruction, read_scope_instruction,
    relative_display, scope_instruction_file, trimmed_digest, ResolvedConfig, ScopeProbe,
};
use super::render::{
    candidate_scope_key, decode_scope_key, instruction_candidate_group, instruction_scope_key, is_user_global_directory,
    render_instruction_changes, AgentInstructionChange, ChangeAction, ChangeRenderItem, LoadedInstructionFile,
    USER_GLOBAL_DIRECTORIES, USER_GLOBAL_FILE,
};
use crate::plugin_host::registries::Signal;
use crate::plugins::fs::service::FileSystem;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

/// Plugin name and message source kind.
pub const NAME: &str = "agent-instructions";

/// Per-scope metadata; instruction prose is not retained.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionState {
    pub path: String,
    pub version: String,
    pub digest: String,
    pub trimmed_digest: String,
}

/// Per-session (agent id) version caches.
pub type VersionCache = HashMap<String, HashMap<String, VersionState>>;

/// A cache transition tied to one rendered change.
#[derive(Clone, Debug)]
pub struct VersionUpdate {
    pub change: AgentInstructionChange,
    pub state: Option<VersionState>,
}

/// A rendered reconciliation plus its cache transitions.
pub struct Reconciled {
    pub context: Value,
    pub version_updates: Vec<VersionUpdate>,
}

/// The source object of an instructions context.
pub fn source(baseline: Option<&str>, changes: &[AgentInstructionChange]) -> Value {
    let mut source = json!({"kind": NAME, "form": "instructions"});
    if let Some(identity) = baseline {
        source["baseline"] = json!(true);
        source["baselineIdentity"] = json!(identity);
    }
    source["changes"] = Value::Array(changes.iter().map(AgentInstructionChange::to_json).collect());
    source
}

/// `isAgentInstructionsSource`.
pub fn is_instructions_source(source: &Value) -> bool {
    source["kind"] == NAME && source["changes"].is_array()
}

/// `workspaceInstructionChanges`: well-formed records only.
pub fn source_changes(source: &Value) -> Vec<AgentInstructionChange> {
    source["changes"]
        .as_array()
        .map(|items| items.iter().filter_map(AgentInstructionChange::from_json).collect())
        .unwrap_or_default()
}

/// `baselineInstructionState`.
pub fn baseline_state(
    files: &[LoadedInstructionFile],
) -> (Vec<(String, AgentInstructionChange)>, Vec<(String, VersionState)>) {
    let mut changes: Vec<(String, AgentInstructionChange)> = Vec::new();
    let mut versions: Vec<(String, VersionState)> = Vec::new();
    for file in files {
        let digest = content_sha1(&file.content);
        let change = AgentInstructionChange {
            action: ChangeAction::Set,
            scope: instruction_scope_key(&file.display_path),
            path: file.display_path.clone(),
            digest: Some(digest.clone()),
        };
        upsert(&mut changes, change.scope.clone(), change.clone());
        if let Some(version) = &file.version {
            upsert(
                &mut versions,
                change.scope.clone(),
                VersionState {
                    path: file.display_path.clone(),
                    version: version.clone(),
                    digest,
                    trimmed_digest: trimmed_digest(&file.content),
                },
            );
        }
    }
    (changes, versions)
}

/// Insertion-ordered map update (a JS `Map.set`).
pub fn upsert<T>(entries: &mut Vec<(String, T)>, key: String, value: T) {
    match entries.iter_mut().find(|(k, _)| *k == key) {
        Some(entry) => entry.1 = value,
        None => entries.push((key, value)),
    }
}

/// `retainedInstructionVersionUpdates`.
pub fn retained_updates(updates: &[VersionUpdate], rendered: &[AgentInstructionChange]) -> Vec<VersionUpdate> {
    updates.iter().filter(|update| rendered.contains(&update.change)).cloned().collect()
}

/// `applyInstructionVersionUpdates`.
pub fn apply_version_updates(session: &str, updates: &[VersionUpdate], cache: &mut VersionCache) {
    if updates.is_empty() {
        return;
    }
    let states = cache.entry(session.to_owned()).or_default();
    for update in updates {
        match &update.state {
            None => {
                states.remove(&update.change.scope);
            }
            Some(state) => {
                states.insert(update.change.scope.clone(), state.clone());
            }
        }
    }
    if states.is_empty() {
        cache.remove(session);
    }
}

/// `visibleInstructionChanges`: surface first, then authority messages.
fn visible_changes(surface: &[Value], authority: &[Value]) -> Vec<(String, AgentInstructionChange)> {
    let mut visible = Vec::new();
    for message in surface.iter().chain(authority) {
        if !is_instructions_source(&message["source"]) {
            continue;
        }
        for change in source_changes(&message["source"]) {
            upsert(&mut visible, change.scope.clone(), change);
        }
    }
    visible
}

fn relative_scope(project_root: &str, dir: &str) -> String {
    let scope = relative_display(project_root, dir);
    if scope.is_empty() {
        ".".into()
    } else {
        scope
    }
}

/// Reconciliation inputs.
pub struct ReconcileOptions<'a> {
    pub cwd: &'a str,
    /// The model-visible surface messages of the session.
    pub surface: &'a [Value],
    pub authority: &'a [Value],
    pub scope_messages: &'a [Value],
    pub touched_paths: &'a [String],
    pub include_baseline_scopes: bool,
    pub excluded_baseline_scopes: Option<&'a HashSet<String>>,
    pub project_root: &'a str,
    pub signal: Option<&'a Signal>,
}

/// `reconcileInstructionContext`.
pub fn reconcile(
    session: &str,
    config: &ResolvedConfig,
    cache: &mut VersionCache,
    fs: &dyn FileSystem,
    options: ReconcileOptions<'_>,
) -> Result<Option<Reconciled>, String> {
    let effective = visible_changes(options.surface, options.authority);
    let effective_get = |scope: &str| effective.iter().find(|(k, _)| k == scope).map(|(_, v)| v.clone());
    let project_root = options.project_root;
    let mut scopes: Vec<String> = Vec::new();
    let add_scope = |scopes: &mut Vec<String>, scope: String| {
        if !scopes.contains(&scope) {
            scopes.push(scope);
        }
    };
    let dir_scopes = |directory: &str| -> Vec<String> {
        config
            .instruction_file_candidates
            .iter()
            .chain(&config.local_instruction_file_candidates)
            .map(|candidate| candidate_scope_key(directory, candidate))
            .collect()
    };
    let mut baseline_scopes: Vec<String> = Vec::new();
    for directory in USER_GLOBAL_DIRECTORIES {
        add_scope(&mut baseline_scopes, candidate_scope_key(directory, USER_GLOBAL_FILE));
    }
    for dir in ancestor_chain(project_root, options.cwd) {
        for scope in dir_scopes(&relative_scope(project_root, &dir)) {
            add_scope(&mut baseline_scopes, scope);
        }
    }
    if options.include_baseline_scopes {
        for scope in &baseline_scopes {
            add_scope(&mut scopes, scope.clone());
        }
    }
    for message in options.scope_messages {
        if !is_instructions_source(&message["source"]) {
            continue;
        }
        for change in source_changes(&message["source"]) {
            if !options.include_baseline_scopes && baseline_scopes.contains(&change.scope) {
                continue;
            }
            add_scope(&mut scopes, change.scope);
        }
    }
    for (scope, _) in &effective {
        if !options.include_baseline_scopes && baseline_scopes.contains(scope) {
            continue;
        }
        let (directory, _) = decode_scope_key(scope);
        if is_user_global_directory(&directory) {
            add_scope(&mut scopes, candidate_scope_key(&directory, USER_GLOBAL_FILE));
        } else {
            for scope in dir_scopes(&directory) {
                add_scope(&mut scopes, scope);
            }
        }
    }
    for touched in options.touched_paths {
        for dir in descendant_dirs_between(options.cwd, touched) {
            for scope in dir_scopes(&relative_scope(project_root, &dir)) {
                add_scope(&mut scopes, scope);
            }
        }
    }

    let versions = cache.entry(session.to_owned()).or_default();
    let mut seen_paths: HashSet<String> = HashSet::new();
    let mut kept_trimmed: HashMap<String, HashSet<String>> = HashMap::new();
    let mut items: Vec<ChangeRenderItem> = Vec::new();
    let mut updates: Vec<VersionUpdate> = Vec::new();
    let push_removal = |items: &mut Vec<ChangeRenderItem>, updates: &mut Vec<VersionUpdate>, scope: &str, path: &str, state: Option<VersionState>| {
        let change = AgentInstructionChange {
            action: ChangeAction::Remove,
            scope: scope.into(),
            path: path.into(),
            digest: None,
        };
        items.push(ChangeRenderItem {
            change: change.clone(),
            file: LoadedInstructionFile::new(&format!("removed:{scope}"), path, ""),
        });
        updates.push(VersionUpdate { change, state });
    };
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for scope in &scopes {
        let (directory, _) = decode_scope_key(scope);
        let group = instruction_candidate_group(&directory);
        match groups.iter_mut().find(|(g, _)| *g == group) {
            Some((_, list)) => list.push(scope.clone()),
            None => groups.push((group, vec![scope.clone()])),
        }
    }
    for (group, group_scopes) in groups {
        let mut probed_scopes = Vec::new();
        for scope in group_scopes {
            let excluded = options
                .excluded_baseline_scopes
                .is_some_and(|excluded| baseline_scopes.contains(&scope) && excluded.contains(&scope));
            if excluded {
                match effective_get(&scope) {
                    Some(previous) if previous.action != ChangeAction::Remove => {
                        push_removal(&mut items, &mut updates, &scope, &previous.path, None)
                    }
                    _ => {
                        versions.remove(&scope);
                    }
                }
            } else {
                probed_scopes.push(scope);
            }
        }
        let item_start = items.len();
        let update_start = updates.len();
        let prior: Vec<(String, Option<VersionState>)> =
            probed_scopes.iter().map(|scope| (scope.clone(), versions.get(scope).cloned())).collect();
        let mut rolled_back = false;
        for scope in &probed_scopes {
            let previous = effective_get(scope);
            let probe = probe_scope_instruction(scope, project_root, config, fs, options.signal)?;
            let probed = match probe {
                ScopeProbe::Unavailable => {
                    rolled_back = true;
                    break;
                }
                ScopeProbe::Absent => {
                    match &previous {
                        Some(previous) if previous.action != ChangeAction::Remove => {
                            push_removal(&mut items, &mut updates, scope, &previous.path, None)
                        }
                        _ => {
                            versions.remove(scope);
                        }
                    }
                    continue;
                }
                ScopeProbe::Present(file) => file,
            };
            if !seen_paths.insert(probed.absolute_path.clone()) {
                continue;
            }
            let cached = versions.get(scope).cloned();
            let unchanged = cached
                .as_ref()
                .is_some_and(|cached| cached.path == probed.display_path && cached.version == probed.version);
            if let (true, Some(cached)) = (unchanged, &cached) {
                let rendered = previous.as_ref().is_some_and(|previous| {
                    previous.action != ChangeAction::Remove
                        && previous.path == cached.path
                        && previous.digest.as_deref() == Some(cached.digest.as_str())
                });
                if rendered {
                    let digests = kept_trimmed.entry(group.clone()).or_default();
                    if !digests.insert(cached.trimmed_digest.clone()) {
                        let path = previous.as_ref().map(|p| p.path.clone()).unwrap_or_default();
                        push_removal(&mut items, &mut updates, scope, &path, Some(cached.clone()));
                    }
                    continue;
                }
                let hidden = previous.as_ref().is_none_or(|previous| previous.action == ChangeAction::Remove);
                if hidden && kept_trimmed.get(&group).is_some_and(|digests| digests.contains(&cached.trimmed_digest)) {
                    continue;
                }
            }
            let Some(file) = read_scope_instruction(&probed, config.max_source_bytes, fs, options.signal)? else {
                rolled_back = true;
                break;
            };
            let current_digest = content_sha1(&file.content);
            let trimmed = trimmed_digest(&file.content);
            let next = VersionState {
                path: file.display_path.clone(),
                version: probed.version.clone(),
                digest: current_digest.clone(),
                trimmed_digest: trimmed.clone(),
            };
            if !kept_trimmed.entry(group.clone()).or_default().insert(trimmed) {
                match &previous {
                    Some(previous) if previous.action != ChangeAction::Remove => {
                        push_removal(&mut items, &mut updates, scope, &previous.path, Some(next))
                    }
                    _ => {
                        versions.insert(scope.clone(), next);
                    }
                }
                continue;
            }
            if let Some(previous) = &previous {
                if previous.action != ChangeAction::Remove
                    && previous.path == file.display_path
                    && previous.digest.as_deref() == Some(current_digest.as_str())
                {
                    versions.insert(scope.clone(), next);
                    continue;
                }
            }
            let action = match &previous {
                Some(previous) if previous.action != ChangeAction::Remove => ChangeAction::Replace,
                _ => ChangeAction::Set,
            };
            let change = AgentInstructionChange {
                action,
                scope: scope.clone(),
                path: file.display_path.clone(),
                digest: Some(current_digest),
            };
            items.push(ChangeRenderItem {
                change: change.clone(),
                file,
            });
            updates.push(VersionUpdate {
                change,
                state: Some(next),
            });
        }
        if rolled_back {
            items.truncate(item_start);
            updates.truncate(update_start);
            for (scope, prior) in &prior {
                match prior {
                    None => versions.remove(scope),
                    Some(state) => versions.insert(scope.clone(), state.clone()),
                };
            }
            for scope in &probed_scopes {
                seen_paths.insert(scope_instruction_file(scope, project_root, config).absolute_path);
            }
            kept_trimmed.remove(&group);
        }
    }
    if versions.is_empty() {
        cache.remove(session);
    }
    if items.is_empty() {
        return Ok(None);
    }
    let (text, changes) = render_instruction_changes(&items, config.max_bytes);
    if text.is_empty() || changes.is_empty() {
        return Ok(None);
    }
    Ok(Some(Reconciled {
        context: super::render::instructions_message(&text, source(None, &changes)),
        version_updates: retained_updates(&updates, &changes),
    }))
}
