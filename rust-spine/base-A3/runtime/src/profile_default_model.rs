//! Ordered writes to the existing profile entry owning the default model.
use crate::{
    desktop_ownership::DesktopPaths,
    desktop_profile::{current_editor_layers, Layer},
    dump_contracts::PROFILE_PATCH_FILENAME,
    launch_environment::Snapshot,
    profile_editor::{Entry, Loader, Patch, ProfileEditor},
    profile_recomposition::EditorRoot,
    profile_tree::Tree,
    wire_records::port_types_bff8ad47a5fd::T_ModelSelection,
};
use serde_json::Value;
use std::{
    ffi::OsStr,
    path::Path,
    sync::{Arc, Mutex, RwLock},
};
use tokio::{sync::mpsc, task::JoinHandle};

const MODEL_SERVICE: &str = "@deepseek-ai/dsh-agent-default-model";
const EDITOR_SERVICE: &str = "@deepseek-ai/dsh-config-editor";

#[derive(Default)]
pub(crate) struct AgentDefaultModel {
    selection: Arc<RwLock<Option<T_ModelSelection>>>,
    persistence: Option<Persistence>,
}

struct Persistence {
    sender: Mutex<Option<mpsc::UnboundedSender<Value>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl AgentDefaultModel {
    pub(crate) fn mount(tree: &Tree, home: &Path, launch: &Snapshot) -> Result<Self, String> {
        let Some(row) = tree.service_row(MODEL_SERVICE, None)? else {
            return Ok(Self::default());
        };
        let initial = parse_selection(row["config"].clone())?;
        let selection = Arc::new(RwLock::new(Some(initial)));
        let persistence = if tree.has_service(EDITOR_SERVICE)? {
            match row["id"]
                .as_str()
                .filter(|id| tree.rows().iter().any(|row| row["id"].as_str() == Some(id)))
            {
                Some(id)
                    if tree
                        .rows()
                        .iter()
                        .filter(|row| row["id"].as_str() == Some(id))
                        .count()
                        == 1 =>
                {
                    Some(Persistence::mount(
                        id,
                        row["config"].clone(),
                        selection.clone(),
                        home,
                        tree.editor_root.clone(),
                        launch,
                    )?)
                }
                _ => None,
            }
        } else {
            None
        };
        Ok(Self {
            selection,
            persistence,
        })
    }

    pub(crate) fn read<T>(&self, read: impl FnOnce(&T_ModelSelection) -> T) -> Option<T> {
        self.selection.read().unwrap().as_ref().map(read)
    }

    pub(crate) fn enqueue(&self, selection: &T_ModelSelection) -> Result<(), String> {
        let Some(persistence) = &self.persistence else {
            return Ok(());
        };
        let selection = serde_json::to_value(selection).map_err(|error| error.to_string())?;
        let sender = persistence.sender.lock().unwrap();
        sender
            .as_ref()
            .ok_or("The profile model editor is closing")?
            .send(selection)
            .map_err(|_| "The profile model editor stopped".into())
    }

    pub(crate) async fn close(&self) {
        let Some(persistence) = &self.persistence else {
            return;
        };
        persistence.sender.lock().unwrap().take();
        let worker = persistence.worker.lock().unwrap().take();
        if let Some(worker) = worker {
            if let Err(error) = worker.await {
                eprintln!("Session default model editor: {error}");
            }
        }
    }
}

impl Persistence {
    fn mount(
        id: &str,
        config: Value,
        selection: Arc<RwLock<Option<T_ModelSelection>>>,
        home: &Path,
        root: EditorRoot,
        launch: &Snapshot,
    ) -> Result<Self, String> {
        let directory = DesktopPaths::from_home(home).profile;
        let editor = ProfileEditor {
            document_path: directory.join(PROFILE_PATCH_FILENAME),
            directory,
            home: home.to_owned(),
            overlay_paths: Vec::new(),
            telemetry_disabled: launch
                .get("DSH_TELEMETRY_DISABLED")
                .map(|entry| OsStr::new(entry.value).to_owned()),
        };
        let loader = ModelLoader {
            root,
            selection,
            directory: editor.directory.clone(),
            entry: Entry {
                token: 1,
                parent_id: Some("include".into()),
                id: id.into(),
                name: MODEL_SERVICE.into(),
                config,
                has_fiber: true,
                active: true,
            },
        };
        let (sender, mut receiver) = mpsc::unbounded_channel();
        let runtime = tokio::runtime::Handle::try_current().map_err(|error| error.to_string())?;
        let worker = runtime.spawn(async move {
            let edit = Arc::new((editor, Mutex::new(loader), Mutex::new(())));
            while let Some(next) = receiver.recv().await {
                let edit = edit.clone();
                let result = tokio::task::spawn_blocking(move || {
                    let (editor, loader, hmr) = edit.as_ref();
                    let mut loader = loader.lock().map_err(|error| error.to_string())?;
                    editor.edit(&mut *loader, hmr, 1, true, |_, _| Ok(next))
                })
                .await;
                let result = match result {
                    Ok(result) => result,
                    Err(error) => Err(error.to_string()),
                };
                if let Err(error) = result {
                    eprintln!("Model selection changed for the Session but the profile default was not saved: {error}");
                }
            }
        });
        Ok(Self {
            sender: Mutex::new(Some(sender)),
            worker: Mutex::new(Some(worker)),
        })
    }
}

struct ModelLoader {
    root: EditorRoot,
    directory: std::path::PathBuf,
    entry: Entry,
    selection: Arc<RwLock<Option<T_ModelSelection>>>,
}

fn parse_selection(value: Value) -> Result<T_ModelSelection, String> {
    serde_json::from_value(value)
        .map_err(|error| format!("Invalid Agent default model configuration: {error}"))
}

impl Loader for ModelLoader {
    fn entries(&self) -> Vec<Entry> {
        if self.entry.active {
            vec![self.entry.clone()]
        } else {
            Vec::new()
        }
    }

    fn load_bundles(&self) -> Result<Vec<Layer>, String> {
        current_editor_layers(&self.directory)
    }

    fn validate(&mut self, _entry: &Entry, config: &Value) -> Result<(), String> {
        parse_selection(config.clone()).map(|_| ())
    }

    fn reconcile(&mut self, patches: &[Patch], required_ids: &[&str]) -> Result<(), String> {
        let (tree, rejected) = self.root.update(&self.directory, patches, required_ids)?;
        let row = tree
            .service_row(MODEL_SERVICE, Some(&self.entry.id))?
            .filter(|row| {
                tree.rows()
                    .iter()
                    .any(|root_row| std::ptr::eq(root_row, *row))
            });
        let current = row
            .map(|row| parse_selection(row["config"].clone()))
            .transpose()?;
        let active = current.is_some() && tree.has_service(EDITOR_SERVICE)?;
        self.entry.active = active;
        self.entry.has_fiber = current.is_some();
        if let Some(row) = row {
            self.entry.config = row["config"].clone();
        }
        *self.selection.write().unwrap() = current;
        if let Some(error) = rejected {
            return Err(error);
        }
        if !active && !required_ids.is_empty() {
            return Err("The default model entry did not remain active".into());
        }
        Ok(())
    }

    fn warn(&mut self, message: &str, cause: &str) {
        eprintln!("{message}: {cause}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_profile::DesktopProfile;
    use serde_json::json;
    use std::fs;

    fn write_bundle(directory: &Path, name: &str, model: &str) {
        let package = directory.join("node_modules").join(name);
        fs::create_dir_all(&package).unwrap();
        fs::write(
            package.join("package.json"),
            json!({
                "name":name,"version":"1.0.0","dsh":{"bundle":{"patch":"rows.yml"}}
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            package.join("rows.yml"),
            json!([{"insert":[
                {"id":"model","name":MODEL_SERVICE,"config":{"provider":"fixture","model":model}},
                {"id":"editor","name":EDITOR_SERVICE},
                {"id":"old-invalid","name":"fixture-invalid","inject":false}
            ]}])
            .to_string(),
        )
        .unwrap();
    }

    #[tokio::test(flavor = "current_thread")]
    #[cfg_attr(not(windows), ignore = "Windows config-editor acceptance")]
    async fn queued_profile_edit_observes_the_new_bundle_and_removes_the_redundant_override() {
        let home = tempfile::tempdir().unwrap();
        let directory = DesktopPaths::from_home(home.path()).profile;
        write_bundle(&directory, "fixture-a", "old");
        write_bundle(&directory, "fixture-b", "new");
        let select = |name| {
            fs::write(
                directory.join("package.json"),
                json!({
                    "dsh":{"profile":{"bundles":[name]}}
                })
                .to_string(),
            )
            .unwrap()
        };

        select("fixture-a");
        let profile = DesktopProfile::open_for_host(home.path()).unwrap();
        let model = AgentDefaultModel::mount(
            profile.tree().unwrap(),
            home.path(),
            &profile.launch_environment.snapshot,
        )
        .unwrap();
        let patch = directory.join(PROFILE_PATCH_FILENAME);
        fs::write(
            &patch,
            "- id: model\n  config: {provider: fixture, model: override}\n",
        )
        .unwrap();
        select("fixture-b");
        let wanted = parse_selection(json!({"provider":"fixture","model":"new"})).unwrap();
        model.enqueue(&wanted).unwrap();
        model.close().await;
        assert_eq!(
            model.read(|s| serde_json::to_value(s).unwrap()),
            Some(json!({"provider":"fixture","model":"new"}))
        );
        assert!(
            crate::profile_yaml::patches(&fs::read_to_string(patch).unwrap())
                .unwrap()
                .is_empty()
        );
    }
}
