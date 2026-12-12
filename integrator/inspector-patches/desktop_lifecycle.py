from make import patch
from multi import diff_one, diff_new, write

patch('runtime/src/desktop_profile.rs', [
('''    pub fn gateway_stream_services(&self) -> Result<(bool, bool), String> {''', '''    /// The `experimental-inspector` row's raw configuration (`Value::Null` when it has
    /// none), or `None` when the profile does not enable the inspector.
    pub fn inspector_config(&self) -> Result<Option<Value>, String> {
        Ok(self.tree()?.service_config(crate::experimental::inspector::PACKAGE)?.cloned())
    }

    pub fn gateway_stream_services(&self) -> Result<(bool, bool), String> {'''),
], '08a-desktop-profile-inspector.patch')

backend = diff_one('desktop/src/backend.rs', [
('''    pub injections: Vec<ported_runtime::index_injections::IndexInjection>,''', '''    pub injections: Vec<ported_runtime::index_injections::IndexInjection>,
    /// The running `experimental-inspector` hub, held until the Host stops. Its Client
    /// bootstrap is served by `experimental_inspector_bootstrap`, not injected.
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

/// The workspace document's origin when the hub's loopback rule does not already admit it:
/// Windows serves the app from `http(s)://tauri.localhost`. Elsewhere the document is
/// `tauri://localhost` (hostname `localhost`, admitted; also not a canonical origin that
/// `clientOrigins` would accept) or a dev server on localhost, so nothing is added.
pub(crate) fn workspace_page_origin(app: &AppHandle) -> Option<String> {
    crate::shell_window::local_scheme(app).map(|scheme| format!("{scheme}://tauri.localhost"))
}

/// The profile row's configuration with the workspace document admitted as a Client origin
/// (`clientOrigins`, as a WebServer host listed its own page origin). A non-object row is
/// left as it is so the original schema rejects it.
fn desktop_inspector_config(config: serde_json::Value, page_origin: Option<&str>) -> serde_json::Value {
    let Some(origin) = page_origin else { return config };
    let mut config = match config {
        serde_json::Value::Null => serde_json::Value::Object(Default::default()),
        other => other,
    };
    if let Some(map) = config.as_object_mut() {
        let origins = map
            .entry("clientOrigins")
            .or_insert_with(|| serde_json::Value::Array(Vec::new()));
        if let Some(list) = origins.as_array_mut() {
            if !list.iter().any(|item| item.as_str() == Some(origin)) {
                list.push(serde_json::Value::String(origin.to_owned()));
            }
        }
    }
    config
}

/// Start the inspector when the profile enables it. The Client asks for its bootstrap with
/// `experimental_inspector_bootstrap`, which settles only after this Host is ready (the
/// original registered its bootstrap route before starting the Worker). A startup failure
/// leaves the Host running without the inspector, as the original rejected only its own
/// fiber; the bootstrap then answers `null` (the route's 503).
fn mount_inspector(
    profile: &DesktopProfile,
    paths: &Paths,
    page_origin: Option<&str>,
) -> Option<ported_runtime::experimental::inspector::InspectorHandle> {
    let config = match profile.inspector_config() {
        Ok(config) => config?,
        Err(error) => {
            eprintln!("experimental-inspector: {error}");
            return None;
        }
    };
    let host = DesktopInspector {
        config: desktop_inspector_config(config, page_origin),
        assets: paths.resources.join("experimental-inspector").join("devtools"),
    };
    match ported_runtime::experimental::inspector::start_inspector(&host) {
        Ok(handle) => Some(handle),
        Err(error) => {
            eprintln!("experimental-inspector: {error}");
            None
        }
    }
}

fn mount(
    profile: DesktopProfile,
    paths: &Paths,
    page_origin: Option<&str>,
) -> Result<Host, BackendFailure> {
    let home = &paths.home;
    let module_bootstrap = profile.module_bootstrap().map_err(BackendFailure::error)?;
    let injections = profile
        .index_injections(&module_bootstrap)
        .map_err(BackendFailure::error)?;
    let inspector = mount_inspector(&profile, paths, page_origin);'''),
('''        module_bootstrap,
        injections,
        streams,''', '''        module_bootstrap,
        injections,
        inspector,
        streams,'''),
('''            let paths = self.paths.clone();
            let mut host = tauri::async_runtime::spawn_blocking(move || {''', '''            let paths = self.paths.clone();
            let page_origin = self.shell.upgrade().and_then(|app| workspace_page_origin(&app));
            let mut host = tauri::async_runtime::spawn_blocking(move || {'''),
('''                mount(profile, &paths).map_err(|cause| BackendFailure::boot_plugin_failure("dsh", cause))''',
 '''                mount(profile, &paths, page_origin.as_deref())
                    .map_err(|cause| BackendFailure::boot_plugin_failure("dsh", cause))'''),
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
])

startup = diff_one('desktop/src/renderer_startup.rs', [
('''#[tauri::command]
pub(crate) async fn shell_boot_ready(''', '''/// `GET /api/experimental-inspector/bootstrap` (host/plugin.ts `bootstrapResponse`) for the
/// packaged Client: wait until the Host is ready, then answer the running inspector's Client
/// bootstrap, or `null` (the route's 503) when the profile does not enable it or it failed to
/// start. A navigation abandons the wait and answers `null`, as the abandoned route answered
/// 503. The Client calls it at start and on every `connection/reset`.
#[tauri::command]
pub(crate) async fn experimental_inspector_bootstrap(
    webview: Webview,
) -> Result<Option<serde_json::Value>, String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let mut navigation = observe_navigation(&webview)?;
    let witness = navigation.clone();
    let host = match ready_host(&webview, &mut navigation).await {
        Ok(host) => host,
        // The browser abandoned the pinned request on navigation, which the route answered 503.
        Err(_) if witness.has_changed().unwrap_or(true) => return Ok(None),
        Err(error) => return Err(error),
    };
    Ok(host
        .inspector
        .as_ref()
        .map(|inspector| inspector.endpoint.client.clone()))
}

#[tauri::command]
pub(crate) async fn shell_boot_ready('''),
])

main = diff_one('desktop/src/main.rs', [
('''        .invoke_handler(tauri::generate_handler![
            renderer_startup::shell_boot_ready,''', '''        .invoke_handler(tauri::generate_handler![
            renderer_startup::shell_boot_ready,
            renderer_startup::experimental_inspector_bootstrap,'''),
])
write('08b-desktop-inspector-lifecycle.patch', [backend, startup, main])

# Shared desktop files: the coordinator integrates these.
build = diff_one('desktop/build.rs', [
('''        "shell_boot_ready",
''', '''        "shell_boot_ready",
        "experimental_inspector_bootstrap",
'''),
])
PERMISSION = '''# Automatically generated - DO NOT EDIT!

[[permission]]
identifier = "allow-experimental-inspector-bootstrap"
description = "Enables the experimental_inspector_bootstrap command without any pre-configured scope."
commands.allow = ["experimental_inspector_bootstrap"]

[[permission]]
identifier = "deny-experimental-inspector-bootstrap"
description = "Denies the experimental_inspector_bootstrap command without any pre-configured scope."
commands.deny = ["experimental_inspector_bootstrap"]
'''
perm = diff_new('desktop/permissions/autogenerated/experimental_inspector_bootstrap.toml', PERMISSION)
conf = diff_one('desktop/tauri.conf.json', [
('''connect-src blob: data: ipc: http://ipc.localhost;''', '''connect-src blob: data: ipc: http://ipc.localhost ws://127.0.0.1:* ws://localhost:*;'''),
('''            "allow-shell-boot-ready",
''', '''            "allow-shell-boot-ready",
            "allow-experimental-inspector-bootstrap",
'''),
])
write('09a-desktop-inspector-command.patch', [build, perm, conf])
