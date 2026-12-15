//! A welcome page may outlive a settings edit. Recompose the selected Host
//! profile layers for reads and for the credential target immediately before commit.
use super::{contract, profile};
use crate::{
    atomic_write::{with_file_lock, write_file_atomic},
    desktop_ownership::DesktopPaths,
    desktop_profile::Layer,
    dump_contracts::PROFILE_PATCH_FILENAME,
    launch_environment::Snapshot,
    profile_compatibility,
    profile_edit_document::{self, Edit},
    profile_editor, profile_preflight,
};
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

pub(super) struct Profile {
    home: PathBuf,
    directory: PathBuf,
    manifest: Vec<u8>,
    layers: Vec<Layer>,
}
impl Profile {
    pub(super) fn new(home: &Path, layers: &[Layer]) -> Result<Self, String> {
        let directory = DesktopPaths::from_home(home).profile;
        let manifest =
            fs::read(directory.join("package.json")).map_err(|_| contract::WEB_RPC_FAILED)?;
        Ok(Self {
            home: home.into(),
            directory,
            manifest,
            layers: layers
                .iter()
                .map(|l| Layer {
                    package: l.package.clone(),
                    patches: l.patches.clone(),
                })
                .collect(),
        })
    }
    pub(super) fn selection(&self, launch: &Snapshot) -> Result<profile::Selection, String> {
        self.select(launch, false)
    }
    pub(super) fn select(
        &self,
        launch: &Snapshot,
        locale_only: bool,
    ) -> Result<profile::Selection, String> {
        self.assert_manifest()?;
        let read = |base: &Path| {
            profile_preflight::file_layer(&base.join(PROFILE_PATCH_FILENAME), true, "patches")
                .map(|r| r.map(|l| l.patches).unwrap_or_default())
                .map_err(|_| contract::WEB_RPC_FAILED)
        };
        let user = read(&self.directory)?;
        let tree = self.locale_tree(launch, &user)?;
        profile::select_for(tree.rows(), locale_only)
    }

    fn assert_manifest(&self) -> Result<(), String> {
        let current =
            fs::read(self.directory.join("package.json")).map_err(|_| contract::WEB_RPC_FAILED)?;
        if current != self.manifest {
            return Err(contract::WEB_RPC_FAILED.into());
        }
        Ok(())
    }

    fn locale_tree(
        &self,
        launch: &Snapshot,
        user: &[profile_editor::Patch],
    ) -> Result<crate::profile_tree::Tree, String> {
        let home =
            profile_preflight::file_layer(&self.home.join(PROFILE_PATCH_FILENAME), true, "patches")
                .map_err(|_| contract::WEB_RPC_FAILED)?
                .map(|layer| layer.patches)
                .unwrap_or_default();
        let telemetry = launch
            .get("DSH_TELEMETRY_DISABLED")
            .map(|e| OsStr::new(e.value));
        let (_, mut tree) = profile_editor::compose(&self.layers, user, &home, &[], telemetry)
            .map_err(|_| contract::WEB_RPC_FAILED)?;
        let runtime = serde_json::Value::String(
            profile_compatibility::runtime_version().map_err(|_| contract::WEB_RPC_FAILED)?,
        );
        profile_preflight::check(&mut tree, &self.directory, &runtime, &mut |_| {})
            .map_err(|_| contract::WEB_RPC_FAILED)?;
        Ok(tree)
    }

    pub(super) fn set_locale(&self, launch: &Snapshot, id: &str) -> Result<(), String> {
        const ENTRY: &str = "locale";
        const PACKAGE: &str = "@deepseek-ai/dsh-client-locale";
        let invalid = contract::INVALID_LOCALE_PREFERENCE.to_owned();
        with_file_lock(
            &self.directory.join("package.json"),
            Default::default(),
            || {
                self.assert_manifest()?;
                let path = self.directory.join(PROFILE_PATCH_FILENAME);
                let before = match fs::read_to_string(&path) {
                    Ok(text) => text,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => "[]\n".into(),
                    Err(error) => return Err(error.to_string()),
                };
                let user = crate::profile_yaml::patches(&before)?;
                let current = self.locale_tree(launch, &user)?;
                if !profile::select_for(current.rows(), true)?.settings {
                    return Err(contract::WEB_RPC_FAILED.into());
                }
                let active = current
                    .service_config_for_entry(PACKAGE, Some(ENTRY))?
                    .ok_or_else(|| invalid.clone())?;
                let mut next = if active.is_null() {
                    serde_json::Map::new()
                } else {
                    active.as_object().cloned().ok_or_else(|| invalid.clone())?
                };
                next.insert("preference".into(), id.into());
                let next = serde_json::Value::Object(next);
                let resolved = crate::plugin_config::active_settings(
                    "packages/client/locale/src/index.ts",
                    Some(&next),
                )?
                .ok_or_else(|| invalid.clone())?;
                if resolved["preference"].as_str() != Some(id) {
                    return Err(invalid.clone());
                }
                let (updated, proposed) = profile_edit_document::rewrite(
                    &before,
                    Edit::Replace {
                        id: ENTRY,
                        name: PACKAGE,
                        next: &next,
                        reset: false,
                    },
                )?;
                let tree = self.locale_tree(launch, &proposed)?;
                let selection = profile::select_for(tree.rows(), true)?;
                let value = super::locale(super::namespaces(&selection.namespaces)?)?;
                if !selection.settings || value.as_deref() != Some(id) {
                    return Err(
                        "The locale preference is overridden by another settings layer".into(),
                    );
                }
                if before != updated {
                    write_file_atomic(&path, updated.as_bytes(), 0o600, None)
                        .map_err(|error| error.to_string())?;
                }
                Ok(())
            },
        )
    }
}
