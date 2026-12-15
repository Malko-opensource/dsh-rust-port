use crate::atomic_write::{with_file_lock, write_file_atomic};
use crate::desktop_profile::Layer as Bundle;
use crate::dump_contracts::{telemetry_patch, PROFILE_PATCH_FILENAME, TELEMETRY_ROW_ID};
use crate::profile_preflight::file_layer;
use crate::profile_tree::{truthy, Tree};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub type Patch = Map<String, Value>;
enum Layer {
    Bundle,
    Profile,
    Home,
    Overlays,
}
include!("profile_editor_contract.rs");

pub(crate) fn compose(
    bundles: &[Bundle],
    profile: &[Patch],
    home: &[Patch],
    overlays: &[Patch],
    telemetry: Option<&OsStr>,
) -> Result<(Vec<Patch>, Tree), String> {
    let mut patches = Vec::new();
    for layer in LAYERS {
        match layer {
            Layer::Bundle => patches.extend(bundles.iter().flat_map(|b| b.patches.iter()).cloned()),
            Layer::Profile => patches.extend_from_slice(profile),
            Layer::Home => patches.extend_from_slice(home),
            Layer::Overlays => patches.extend_from_slice(overlays),
        }
    }
    let mut tree = Tree::compose(patches.iter())?;
    let has_row = tree
        .rows()
        .iter()
        .any(|row| row["id"].as_str() == Some(TELEMETRY_ROW_ID));
    if let Some(opt_out) = telemetry_patch(telemetry, has_row) {
        tree.apply(&opt_out)?;
        patches.push(opt_out);
    }
    Ok((patches, tree))
}

fn row<'a>(rows: &'a [Value], id: &str) -> Option<&'a Value> {
    for item in rows {
        if item["id"].as_str() == Some(id) {
            return Some(item);
        }
        if truthy(item.get("group")) {
            if let Some(found) = item["config"]
                .as_array()
                .and_then(|children| row(children, id))
            {
                return Some(found);
            }
        }
    }
    None
}

fn config(value: Option<&Value>) -> Value {
    value
        .filter(|v| !v.is_null())
        .cloned()
        .unwrap_or_else(|| json!({}))
}

fn inherited(bundles: &[Bundle], user: &[Patch], id: &str) -> Result<Value, String> {
    let mut user = user.to_vec();
    for patch in &mut user {
        if patch.get("id").and_then(Value::as_str) == Some(id) && !patch.contains_key("insert") {
            patch.shift_remove("config");
        }
    }
    let tree = Tree::compose(bundles.iter().flat_map(|b| &b.patches).chain(&user))?;
    Ok(config(row(tree.rows(), id).and_then(|r| r.get("config"))))
}

pub(crate) fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().map(f64::to_bits) == b.as_f64().map(f64::to_bits)
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(k, v)| b.get(k).is_some_and(|other| same(v, other)))
        }
        _ => a == b,
    }
}

/// The token identifies a particular Loader entry for its entire lifetime, including config changes.
#[derive(Clone)]
pub struct Entry {
    pub token: u64,
    pub parent_id: Option<String>,
    pub id: String,
    pub name: String,
    pub config: Value,
    pub has_fiber: bool,
    pub active: bool,
}

pub struct Configuration {
    pub entry: Entry,
    pub inherited: Value,
    pub explicit: Value,
    pub inserted: bool,
}

pub trait Loader {
    fn entries(&self) -> Vec<Entry>;
    fn load_bundles(&self) -> Result<Vec<Bundle>, String>;
    fn validate(&mut self, entry: &Entry, config: &Value) -> Result<(), String>;
    fn reconcile(&mut self, patches: &[Patch], required_ids: &[&str]) -> Result<(), String>;
    fn warn(&mut self, message: &str, cause: &str);
}

fn entries(loader: &impl Loader) -> Vec<Entry> {
    let mut candidates = loader.entries();
    candidates.retain(|entry| entry.parent_id.as_deref() == Some(INCLUDE));
    let mut counts = HashMap::new();
    for entry in &candidates {
        *counts.entry(entry.id.clone()).or_insert(0usize) += 1;
    }
    candidates.retain(|entry| counts[&entry.id] == 1);
    candidates
}

pub struct ProfileEditor {
    pub directory: PathBuf,
    pub document_path: PathBuf,
    pub home: PathBuf,
    pub overlay_paths: Vec<PathBuf>,
    pub telemetry_disabled: Option<OsString>,
}

fn disk_layer(path: &Path, optional: bool, label: &str) -> Result<Vec<Patch>, String> {
    Ok(file_layer(path, optional, label)?
        .map(|l| l.patches)
        .unwrap_or_default())
}

impl ProfileEditor {
    pub fn entries(&self, loader: &impl Loader) -> Vec<Entry> {
        entries(loader)
    }

    pub fn configuration(&self, loader: &impl Loader) -> Result<Vec<Configuration>, String> {
        let bundles = loader.load_bundles()?;
        let user = disk_layer(&self.document_path, true, "overlay")?;
        let roster = entries(loader);
        let overridden = |id: &str| {
            user.iter().any(|p| {
                p.get("id").and_then(Value::as_str) == Some(id)
                    && !p.contains_key("insert")
                    && p.contains_key("config")
            })
        };
        let tree = if roster.iter().any(|e| !overridden(&e.id)) {
            Some(Tree::compose(
                bundles.iter().flat_map(|b| &b.patches).chain(&user),
            )?)
        } else {
            None
        };
        roster
            .into_iter()
            .map(|entry| {
                let id = &entry.id;
                let inherited = if overridden(id) {
                    inherited(&bundles, &user, id)?
                } else {
                    config(
                        tree.as_ref()
                            .and_then(|t| row(t.rows(), id))
                            .and_then(|r| r.get("config")),
                    )
                };
                let explicit = config(user.iter().rev().find_map(|p| {
                    (p.get("id").and_then(Value::as_str) == Some(id))
                        .then(|| p.get("config"))
                        .flatten()
                }));
                let inserted = user
                    .iter()
                    .filter_map(|p| p.get("insert")?.as_array())
                    .flatten()
                    .any(|r| r["id"].as_str() == Some(id));
                Ok(Configuration {
                    entry,
                    inherited,
                    explicit,
                    inserted,
                })
            })
            .collect()
    }

    fn read(
        &self,
        loader: &impl Loader,
        proposed: Option<&[Patch]>,
    ) -> Result<(Vec<Patch>, Tree), String> {
        let bundles = loader.load_bundles()?;
        let from_disk;
        let user = match proposed {
            Some(patches) => patches,
            None => {
                from_disk = disk_layer(&self.document_path, true, "patches")?;
                &from_disk
            }
        };
        let home = disk_layer(&self.home.join(PROFILE_PATCH_FILENAME), true, "patches")?;
        let mut overlays = Vec::new();
        for path in &self.overlay_paths {
            overlays.extend(disk_layer(path, false, "overlay")?);
        }
        compose(
            &bundles,
            user,
            &home,
            &overlays,
            self.telemetry_disabled.as_deref(),
        )
    }

    fn exclusive<T>(
        &self,
        hmr: &Mutex<()>,
        action: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        let _reload = hmr.lock().map_err(|e| e.to_string())?;
        with_file_lock(
            &self.directory.join(LOCK_TARGET),
            Default::default(),
            action,
        )
    }

    fn synchronize(
        &self,
        loader: &mut impl Loader,
        token: u64,
    ) -> Result<(Entry, Vec<Patch>), String> {
        let find = |entries: Vec<Entry>| entries.into_iter().find(|e| e.token == token);
        find(entries(loader)).ok_or(UNAVAILABLE)?;
        let (patches, _) = self.read(loader, None)?;
        loader.reconcile(&patches, &[])?;
        let current = find(entries(loader)).ok_or(CHANGED_DURING_RELOAD)?;
        Ok((current, patches))
    }

    /// Pass the same gate that protects the owner's hot reload operation.
    pub fn edit(
        &self,
        loader: &mut impl Loader,
        hmr: &Mutex<()>,
        token: u64,
        require_active: bool,
        change: impl FnOnce(Value, &Value) -> Result<Value, String>,
    ) -> Result<(), String> {
        self.exclusive(hmr, || {
            if require_active
                && !entries(loader)
                    .iter()
                    .any(|e| e.token == token && e.has_fiber)
            {
                return Err(UNAVAILABLE.into());
            }
            let (entry, before) = self.synchronize(loader, token)?;
            let bundles = loader.load_bundles()?;
            let user = disk_layer(&self.document_path, true, "overlay")?;
            let inherited = inherited(&bundles, &user, &entry.id)?;
            let next = change(config(Some(&entry.config)), &inherited)?;
            if entry.active {
                loader.validate(&entry, &next)?;
            } else if require_active {
                return Err(INACTIVE.into());
            }
            self.commit(
                loader,
                &before,
                Some((&entry.id, &next)),
                crate::profile_edit_document::Edit::Replace {
                    id: &entry.id,
                    name: &entry.name,
                    next: &next,
                    reset: same(&inherited, &next),
                },
            )
        })
    }

    pub fn insert(
        &self,
        loader: &mut impl Loader,
        hmr: &Mutex<()>,
        id: &str,
        name: &str,
        config: &Value,
    ) -> Result<(), String> {
        self.exclusive(hmr, || {
            let (before, tree) = self.read(loader, None)?;
            loader.reconcile(&before, &[])?;
            if row(tree.rows(), id).is_some() {
                return Err(duplicate(id));
            }
            self.commit(
                loader,
                &before,
                Some((id, config)),
                crate::profile_edit_document::Edit::Insert { id, name, config },
            )
        })
    }

    pub fn remove(
        &self,
        loader: &mut impl Loader,
        hmr: &Mutex<()>,
        token: u64,
    ) -> Result<(), String> {
        self.exclusive(hmr, || {
            let (entry, before) = self.synchronize(loader, token)?;
            self.commit(
                loader,
                &before,
                None,
                crate::profile_edit_document::Edit::Remove(&entry.id),
            )
        })
    }

    fn commit(
        &self,
        loader: &mut impl Loader,
        prior: &[Patch],
        expected: Option<(&str, &Value)>,
        edit: crate::profile_edit_document::Edit<'_>,
    ) -> Result<(), String> {
        let before = match fs::read(&self.document_path) {
            Ok(content) => content,
            Err(e) if e.kind() == ErrorKind::NotFound => MISSING_DOCUMENT.as_bytes().to_vec(),
            Err(e) => return Err(e.to_string()),
        };
        let (next, user) =
            crate::profile_edit_document::rewrite(&String::from_utf8_lossy(&before), edit)?;
        let (patches, tree) = self.read(loader, Some(&user))?;
        let mut required = Vec::new();
        if let Some((id, wanted)) = expected {
            if !same(
                &config(row(tree.rows(), id).and_then(|r| r.get("config"))),
                wanted,
            ) {
                return Err(overridden(id));
            }
            required.push(id);
        }
        let write = |bytes: &[u8]| {
            write_file_atomic(&self.document_path, bytes, WRITE_MODE, None)
                .map_err(|e| e.to_string())
        };
        write(next.as_bytes())?;
        if let Err(error) = loader.reconcile(&patches, &required) {
            write(&before)?;
            if let Err(second) = loader.reconcile(prior, &[]) {
                loader.warn(RESTORE_WARNING, &second);
            }
            return Err(error);
        }
        Ok(())
    }
}
