//! Transaction ordering for the root Include and plugin-resolution owner.
use crate::{profile_editor::Patch, profile_tree::Tree, startup_entry_audit::json_text};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[path = "profile_recomposition_contract.rs"]
mod source;

#[derive(Clone, Copy)]
pub struct Fiber {
    pub token: u64,
    pub has_uid: bool,
    pub state: u8,
}

pub struct Entry {
    pub token: u64,
    pub id: String,
    pub tree: Option<u64>,
    pub parent_id: Option<String>,
    pub group: u64,
    pub index: isize,
    pub options: Value,
    pub parent_has_uid: bool,
    pub enabled: bool,
    pub fiber: Option<Fiber>,
}

pub struct InterruptedEntry {
    pub token: u64,
    pub id: String,
}

pub struct Root {
    pub token: u64,
    pub tree: Option<u64>,
    pub patches: Vec<Patch>,
}

pub struct Inactive {
    pub id: String,
    pub entry: Option<u64>,
    pub fiber: Option<Fiber>,
    pub options: Value,
    pub diagnostic: String,
    pub pending: bool,
}

#[derive(Clone)]
struct RecordedFailure {
    entry: Option<u64>,
    fiber: Option<u64>,
    options: String,
    diagnostic: Option<String>,
}

impl From<Inactive> for RecordedFailure {
    fn from(failure: Inactive) -> Self {
        let diagnostic =
            failure.entry.is_none() || failure.fiber.is_some_and(|fiber| fiber.has_uid);
        Self {
            entry: failure.entry,
            fiber: failure.fiber.map(|fiber| fiber.token),
            options: json_text(&failure.options),
            diagnostic: diagnostic.then_some(failure.diagnostic),
        }
    }
}

impl RecordedFailure {
    fn matches(&self, failure: &Inactive, options: &str) -> bool {
        self.entry == failure.entry
            && self.fiber == failure.fiber.map(|fiber| fiber.token)
            && self.options == options
            && self
                .diagnostic
                .as_ref()
                .is_none_or(|earlier| earlier == &failure.diagnostic)
    }
}

#[derive(PartialEq, Eq)]
pub enum Publication {
    Published,
    RequiresRestart,
}

/// The running Include owner supplies identities, fibers and package resolution.
/// Entry, arena and fiber tokens must identify objects for their full lifetimes.
#[allow(async_fn_in_trait)]
pub trait Loader {
    fn root_token(&self) -> Option<u64>;
    fn root_snapshot(&self, token: u64) -> Result<Root, String>;
    fn entries(&self) -> Vec<Entry>;
    fn parent_data(&self, entry: u64) -> Option<u64>;
    fn fiber(&self, entry: u64) -> Option<Fiber>;
    async fn inactive(&mut self, import_now: bool) -> Result<Vec<Inactive>, String>;
    async fn compute_latest_resolution(&mut self) -> Result<Option<Value>, String>;
    fn resolution(&self) -> Option<&Value>;
    fn publish_resolution(&mut self, next: Value) -> Result<Publication, String>;
    /// Disable and detach the row without editing the profile file.
    fn stop_row(&mut self, entry: u64);
    async fn settle_fibers(&mut self, fibers: &[u64]);
    async fn settle(&mut self) -> Result<(), String>;
    fn prepare(&mut self, root: &Root, patches: &[Patch], bin: &str) -> Result<Vec<Patch>, String>;
    async fn update_include(&mut self, root: &Root, prepared: Vec<Patch>) -> Result<(), String>;
    async fn resume_entry(&mut self, entry: u64) -> Result<(), String>;
    async fn restore_row(&mut self, group: u64, index: isize, options: Value)
        -> Result<(), String>;
    fn emit(&mut self, event: &'static str);
    fn warn(&mut self, message: &str);
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub warnings: Vec<String>,
    pub restart_reason: Option<&'static str>,
}

fn row_ids(patches: &[Patch]) -> Result<HashSet<String>, String> {
    fn collect(rows: &[Value], ids: &mut HashSet<String>) {
        for row in rows {
            if let Some(id) = row["id"].as_str() {
                ids.insert(id.to_owned());
            }
            if row["group"] == true || row["name"] == source::GROUP_NAME {
                if let Some(children) = row["config"].as_array() {
                    collect(children, ids);
                }
            }
        }
    }
    let tree = Tree::compose(patches.iter())?;
    let mut ids = HashSet::new();
    collect(tree.rows(), &mut ids);
    Ok(ids)
}

fn table(resolution: &Value) -> String {
    json_text(&Value::Array(
        source::RESOLUTION_FIELDS
            .iter()
            .map(|field| resolution[*field].clone())
            .collect(),
    ))
}

fn import_failed(row: &Entry) -> bool {
    row.enabled
        && row.parent_has_uid
        && row
            .fiber
            .is_none_or(|fiber| fiber.state == source::FIBER_DISPOSED)
}

async fn resume(loader: &mut impl Loader, invalidated: &[u64]) -> Result<(), String> {
    let retained = loader
        .entries()
        .into_iter()
        .map(|row| row.token)
        .collect::<HashSet<_>>();
    for token in invalidated {
        if retained.contains(token) && !loader.fiber(*token).is_some_and(|fiber| fiber.has_uid) {
            loader.resume_entry(*token).await?;
        }
    }
    loader.settle().await
}

/// Facts supplied by the mounted root Include. Non-resolution editor updates reuse
/// the Include's cached file rows and compare rejected options with the preceding update.
#[derive(Clone, Default)]
pub(crate) struct EditorRoot {
    pub(crate) file_rows: Vec<Value>,
    previous: Vec<RecordedFailure>,
}

impl EditorRoot {
    pub(crate) fn observe(&mut self, failures: impl IntoIterator<Item = Inactive>) {
        self.previous = failures.into_iter().map(RecordedFailure::from).collect();
    }

    pub(crate) fn update(
        &mut self,
        directory: &std::path::Path,
        patches: &[Patch],
        required: &[&str],
    ) -> Result<(Tree, Option<String>), String> {
        let mut tree = Tree::compose(patches.iter())?;
        for warning in tree.warnings.drain(..) {
            eprintln!("{warning}");
        }
        let version = Value::from(crate::profile_compatibility::runtime_version()?);
        crate::profile_preflight::check(&mut tree, directory, &version, &mut |line| {
            eprintln!("{line}")
        })?;
        tree.mount_root(self.file_rows.clone())?;
        let failures = crate::startup_entry_audit::rejected_reload_options(&mut tree);
        let introduced = introduced_failures(&failures, &self.previous, required, &[]);
        let rejection = (!introduced.is_empty()).then(|| activation_error("dsh", &introduced));
        self.observe(failures);
        Ok((tree, rejection))
    }
}

fn introduced_failures<'a>(
    failures: &'a [Inactive],
    previous: &[RecordedFailure],
    required_ids: &[&str],
    running: &[InterruptedEntry],
) -> Vec<&'a Inactive> {
    failures
        .iter()
        .filter(|failure| {
            if required_ids.contains(&failure.id.as_str()) {
                return true;
            }
            if failure.pending {
                return false;
            }
            if failure
                .entry
                .is_some_and(|token| running.iter().any(|entry| entry.token == token))
            {
                return true;
            }
            let options = json_text(&failure.options);
            !previous
                .iter()
                .any(|earlier| earlier.matches(failure, &options))
        })
        .collect()
}

fn activation_error(bin: &str, introduced: &[&Inactive]) -> String {
    let noun = if introduced.len() == 1 {
        "entry"
    } else {
        "entries"
    };
    let details = introduced
        .iter()
        .map(|row| row.diagnostic.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "{bin}: warning: {} {noun} did not activate\n{details}",
        introduced.len()
    )
    .trim_end_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
    .to_owned()
}

pub async fn reconcile_patches(
    loader: &mut impl Loader,
    patches: &[Patch],
    bin: &str,
    required_ids: &[&str],
) -> Result<Vec<String>, String> {
    Ok(apply(loader, patches, bin, required_ids, &[], false)
        .await?
        .warnings)
}

pub async fn recompose(
    loader: &mut impl Loader,
    patches: &[Patch],
    bin: &str,
    required_ids: &[&str],
    running: &[InterruptedEntry],
) -> Result<Outcome, String> {
    apply(loader, patches, bin, required_ids, running, true).await
}

struct Stopped {
    group: u64,
    index: isize,
    options: Value,
}

async fn apply(
    loader: &mut impl Loader,
    patches: &[Patch],
    bin: &str,
    required_ids: &[&str],
    running: &[InterruptedEntry],
    with_resolution: bool,
) -> Result<Outcome, String> {
    let mut applying = false;
    let mut stopped = Vec::new();
    let outcome = async {
        let root_token = loader
            .root_token()
            .ok_or_else(|| format!("{bin}{}", source::MISSING_ROOT))?;
        let previous = loader
            .inactive(false)
            .await?
            .into_iter()
            .map(RecordedFailure::from)
            .collect::<Vec<_>>();
        let previous_fibers = loader
            .entries()
            .into_iter()
            .filter_map(|row| row.fiber.map(|fiber| fiber.token))
            .collect::<Vec<_>>();
        let root = loader.root_snapshot(root_token)?;
        if with_resolution {
            if let Some(next) = loader.compute_latest_resolution().await? {
                let listed = row_ids(patches)?;
                let composed = row_ids(&root.patches)?;
                let dropped = loader
                    .entries()
                    .into_iter()
                    .filter(|row| {
                        row.tree == root.tree
                            && composed.contains(&row.id)
                            && !listed.contains(&row.id)
                    })
                    .collect::<Vec<_>>();
                let ids = dropped
                    .iter()
                    .map(|row| row.id.as_str())
                    .collect::<HashSet<_>>();
                let topmost = dropped
                    .iter()
                    .filter(|row| {
                        row.parent_id
                            .as_ref()
                            .is_none_or(|id| !ids.contains(id.as_str()))
                    })
                    .collect::<Vec<_>>();
                stopped.extend(topmost.iter().map(|row| Stopped {
                    group: row.group,
                    index: row.index,
                    options: row.options.clone(),
                }));
                if !topmost.is_empty() {
                    let fibers = dropped
                        .iter()
                        .filter_map(|row| row.fiber.map(|fiber| fiber.token))
                        .collect::<Vec<_>>();
                    for row in topmost {
                        loader.stop_row(row.token);
                    }
                    loader.settle_fibers(&fibers).await;
                    loader.settle().await?;
                }
                if loader.resolution().map(table) != Some(table(&next))
                    && loader.publish_resolution(next)? == Publication::RequiresRestart
                {
                    return Ok(Outcome {
                        warnings: Vec::new(),
                        restart_reason: Some(source::PACKAGE_MOVED),
                    });
                }
            }
        }

        let prepared = loader.prepare(&root, patches, bin)?;
        applying = true;
        let mut retried = running.iter().map(|entry| entry.token).collect::<Vec<_>>();
        if with_resolution {
            retried.extend(
                loader
                    .entries()
                    .iter()
                    .filter(|row| import_failed(row))
                    .map(|row| row.token),
            );
        }
        let mut seen = HashSet::new();
        retried.retain(|token| seen.insert(*token));
        let prior_data = retried
            .iter()
            .map(|token| (*token, loader.parent_data(*token)))
            .collect::<HashMap<_, _>>();
        let applied = loader.update_include(&root, prepared).await;
        retried.retain(|token| loader.parent_data(*token) == prior_data[token]);
        resume(loader, &retried).await?;
        applied?;
        loader.settle_fibers(&previous_fibers).await;
        loader.settle().await?;
        let failures = loader.inactive(true).await?;
        let introduced = introduced_failures(&failures, &previous, required_ids, running);
        if !introduced.is_empty() {
            return Err(activation_error(bin, &introduced));
        }
        loader.emit(source::RELOAD_EVENT);
        Ok(Outcome {
            warnings: failures
                .into_iter()
                .map(|failure| failure.diagnostic)
                .collect(),
            restart_reason: None,
        })
    }
    .await;
    if !applying && (!stopped.is_empty() || !running.is_empty()) {
        stopped.sort_by_key(|row| row.index);
        let restore = async {
            for row in stopped {
                loader
                    .restore_row(row.group, row.index, row.options)
                    .await?;
            }
            let rows_that_ran = running
                .iter()
                .map(|row| row.id.as_str())
                .collect::<HashSet<_>>();
            let tokens = running.iter().map(|row| row.token).collect::<Vec<_>>();
            resume(loader, &tokens).await?;
            for failure in loader.inactive(true).await? {
                if rows_that_ran.contains(failure.id.as_str()) {
                    loader.warn(&format!("{bin}: {}", failure.diagnostic));
                }
            }
            Ok::<(), String>(())
        }
        .await;
        if let Err(error) = restore {
            loader.warn(&error);
        }
    }
    outcome
}

#[cfg(test)]
mod tests;
