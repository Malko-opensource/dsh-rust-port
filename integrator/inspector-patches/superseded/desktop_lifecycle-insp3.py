from make import patch
import subprocess
patch('runtime/src/desktop_profile.rs', [
('''    pub fn gateway_stream_services(&self) -> Result<(bool, bool), String> {''', '''    /// The `experimental-inspector` row's raw configuration (`Value::Null` when it has
    /// none), or `None` when the profile does not enable the inspector.
    pub fn inspector_config(&self) -> Result<Option<Value>, String> {
        Ok(self.tree()?.service_config(crate::experimental::inspector::PACKAGE)?.cloned())
    }

    pub fn gateway_stream_services(&self) -> Result<(bool, bool), String> {'''),
], '08a-desktop-profile-inspector.patch')
patch('desktop/src/backend.rs', [
('''    pub injections: Vec<ported_runtime::index_injections::IndexInjection>,''', '''    pub injections: Vec<ported_runtime::index_injections::IndexInjection>,
    /// The running `experimental-inspector` hub, held until the Host stops.
    pub inspector: Option<ported_runtime::experimental::inspector::InspectorHandle>,'''),
('''fn mount(profile: DesktopProfile, paths: &Paths) -> Result<Host, BackendFailure> {
    let home = &paths.home;
    let module_bootstrap = profile.module_bootstrap().map_err(BackendFailure::error)?;
    let injections = profile
        .index_injections(&module_bootstrap)
        .map_err(BackendFailure::error)?;''', '''/// `experimental-inspector` Host face for the packaged desktop (host/plugin.ts `apply`).
/// The shell has no WebServer principal model, so `/inspector/devtools*` answers 503 and the
/// owner reaches the target through its loopback `devtools://` URL, as `--inspect` did.
struct DesktopInspector {
    config: serde_json::Value,
    assets: PathBuf,
}

impl ported_runtime::experimental::inspector::InspectorHost for DesktopInspector {
    fn config(&self) -> serde_json::Value {
        self.config.clone()
    }
    fn devtools_assets_dir(&self) -> Option<PathBuf> {
        Some(self.assets.clone()).filter(|dir| dir.is_dir())
    }
    fn admission(
        &self,
    ) -> Option<Arc<dyn ported_runtime::experimental::inspector::InspectorAdmission>> {
        None
    }
}

/// Start the inspector when the profile enables it and inject its Client bootstrap
/// (`webserver/index-inject` `__DSH_INSPECTOR__`). The packaged carrier releases injections
/// only after the Host is ready (`shell_boot_ready`), which is what the original
/// `/api/experimental-inspector/bootstrap` route waited for. A startup failure leaves the Host
/// running without the inspector, as the original rejected only its own fiber.
fn mount_inspector(
    profile: &DesktopProfile,
    paths: &Paths,
    injections: &mut Vec<ported_runtime::index_injections::IndexInjection>,
) -> Option<ported_runtime::experimental::inspector::InspectorHandle> {
    let config = match profile.inspector_config() {
        Ok(config) => config?,
        Err(error) => {
            eprintln!("experimental-inspector: {error}");
            return None;
        }
    };
    let host = DesktopInspector {
        config,
        assets: paths.resources.join("experimental-inspector").join("devtools"),
    };
    match ported_runtime::experimental::inspector::start_inspector(&host) {
        Ok(handle) => {
            injections.push(ported_runtime::index_injections::IndexInjection::Global {
                name: "__DSH_INSPECTOR__".into(),
                value: Some(handle.endpoint.client.clone()),
            });
            Some(handle)
        }
        Err(error) => {
            eprintln!("experimental-inspector: {error}");
            None
        }
    }
}

fn mount(profile: DesktopProfile, paths: &Paths) -> Result<Host, BackendFailure> {
    let home = &paths.home;
    let module_bootstrap = profile.module_bootstrap().map_err(BackendFailure::error)?;
    let mut injections = profile
        .index_injections(&module_bootstrap)
        .map_err(BackendFailure::error)?;
    let inspector = mount_inspector(&profile, paths, &mut injections);'''),
('''        module_bootstrap,
        injections,
        streams,''', '''        module_bootstrap,
        injections,
        inspector,
        streams,'''),
('''            let Some(host) = host else { return Ok(()) };
            host.quit_inspection.dispose();''', '''            let Some(host) = host else { return Ok(()) };
            host.quit_inspection.dispose();
            // Stop capture and the hub first; `close` waits up to `stopTimeoutMs`.
            if host.inspector.is_some() {
                let owner = host.clone();
                let stopped = tauri::async_runtime::spawn_blocking(move || {
                    owner.inspector.as_ref().map(|inspector| inspector.close())
                })
                .await;
                if let Ok(Some(Err(error))) = stopped {
                    eprintln!("experimental-inspector: disposal failed: {error}");
                }
            }'''),
], '08b-desktop-inspector-lifecycle.patch')
