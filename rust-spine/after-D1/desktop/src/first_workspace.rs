use crate::{registry_in_turn, RegistryQueue};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use ported_runtime::{
    documents, documents::DocumentsPolicy, remote_failure::RemoteFailure, workspace_protocol,
};
use std::{path::PathBuf, process::Stdio};
use tauri::{Manager, Webview};
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::Command,
    sync::watch,
};

// A main-document reload and a destroyed window drop every sender, including
// requests still queued behind another registry operation.
#[derive(Default)]
pub struct Lookups(std::sync::Mutex<std::collections::HashMap<uuid::Uuid, watch::Sender<()>>>);

impl Lookups {
    fn open(&self) -> uuid::Uuid {
        let id = uuid::Uuid::new_v4();
        let (sender, _) = watch::channel(());
        self.0.lock().expect("workspace lookups").insert(id, sender);
        id
    }
    fn subscribe(&self, id: uuid::Uuid) -> Result<watch::Receiver<()>, String> {
        self.0
            .lock()
            .expect("workspace lookups")
            .get(&id)
            .map(watch::Sender::subscribe)
            .ok_or_else(|| "Workspace lookup has ended".into())
    }
    pub fn reset(&self) {
        self.0.lock().expect("workspace lookups").clear();
    }
}

#[tauri::command]
pub fn begin_workspace_lookup(webview: Webview) -> Result<String, String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let _host = crate::backend::access(&webview)?;
    Ok(webview.state::<Lookups>().open().to_string())
}

#[tauri::command]
pub fn close_workspace_lookup(webview: Webview, lease: String) -> Result<(), String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let id = uuid::Uuid::parse_str(&lease).map_err(|e| e.to_string())?;
    webview
        .state::<Lookups>()
        .0
        .lock()
        .expect("workspace lookups")
        .remove(&id);
    Ok(())
}

// execFile decodes UTF-8 and bounds stdout and stderr separately.
async fn read_output(stream: impl AsyncRead + Unpin, kind: &str) -> Result<Vec<u8>, String> {
    const MAX_BUFFER: u64 = 1024 * 1024;
    let mut data = Vec::new();
    stream
        .take(MAX_BUFFER + 1)
        .read_to_end(&mut data)
        .await
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > MAX_BUFFER {
        return Err(format!("{kind} maxBuffer length exceeded"));
    }
    Ok(data)
}

async fn system_directory(app: &tauri::AppHandle, environment: &ported_runtime::launch_environment::HostEnvironment) -> Result<PathBuf, String> {
    let (program, args) = documents::lookup_command()?;
    let mut command = Command::new(program);
    environment.configure_child(command.as_std_mut());
    command
        .args(args)
        .kill_on_drop(true)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    let mut child = command
        .spawn()
        .map_err(|e| format!("spawn {program}: {e}"))?;
    let stdout = child.stdout.take().expect("stdout was piped");
    let stderr = child.stderr.take().expect("stderr was piped");
    let (stdout, stderr, status) = tokio::try_join!(
        read_output(stdout, "stdout"),
        read_output(stderr, "stderr"),
        async { child.wait().await.map_err(|e| e.to_string()) }
    )?;
    if !status.success() {
        return Err(format!(
            "Command failed: {} {}\n{}",
            program,
            args.join(" "),
            String::from_utf8_lossy(&stderr)
        ));
    }
    documents::system_directory(&String::from_utf8_lossy(&stdout), || {
        app.path().home_dir().map_err(|e| e.to_string())
    })
}

async fn resolve(
    policy: &DocumentsPolicy,
    mut lifetime: watch::Receiver<()>,
    system: impl std::future::Future<Output = Result<PathBuf, String>>,
) -> Result<PathBuf, String> {
    let timeout = policy.lookup_timeout()?;
    let lookup = async {
        let directory = match &policy.directory {
            Some(path) => path.clone(),
            None => system.await?,
        };
        documents::workspace_path(&directory)
    };
    tokio::select! {
        biased;
        _ = lifetime.changed() => Err("The operation was aborted".into()),
        result = tokio::time::timeout(timeout, lookup) =>
            result.map_err(|_| "The operation was aborted".to_owned())?,
    }
}

#[tauri::command]
pub async fn initialize_default_workspace(
    webview: Webview,
    lease: String,
) -> Result<Option<String>, String> {
    if webview.label() != "main" {
        return Err("Unknown workspace window".into());
    }
    let id = uuid::Uuid::parse_str(&lease).map_err(|e| e.to_string())?;
    let signal = webview.state::<Lookups>().subscribe(id)?;
    let app = webview.app_handle().clone();
    // One registry turn, as the original's operation chain: the first step
    // asks for the Documents directory only when it will create the default
    // workspace; the lookup (a child process under a deadline) then runs off
    // the host thread while other Host work goes on, and the second step
    // re-checks and creates the workspace with its result.
    let queue = webview.state::<RegistryQueue>().inner().clone();
    let _turn = queue.turn().await;
    let wanted = Arc::new(AtomicBool::new(false));
    let asked = wanted.clone();
    let first = registry_in_turn(&webview, move |host, file| {
        initialize(host, file, move || {
            asked.store(true, Ordering::Release);
            Err(LOOKUP_PENDING.into())
        })
    })
    .await;
    if !wanted.load(Ordering::Acquire) {
        return first.map_err(RemoteFailure::into_ipc);
    }
    let unavailable = |error: String| RemoteFailure::from(error).into_ipc();
    let host = crate::backend::access(&webview).map_err(unavailable)?;
    let policy = host.documents_policy.clone().map_err(unavailable)?;
    let path = resolve(&policy, signal, system_directory(&app, &host.environment)).await;
    drop(host);
    registry_in_turn(&webview, move |host, file| initialize(host, file, move || path))
        .await
        .map_err(RemoteFailure::into_ipc)
}

/// Marks the first step's request for the Documents directory.
const LOOKUP_PENDING: &str = "desktop: Documents lookup pending";

fn initialize(
    host: &crate::backend::HostUse,
    file: &ported_runtime::workspaces::WorkspaceFile,
    resolve_directory: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<Option<String>, RemoteFailure> {
    host.documents_policy.clone()?;
    let sessions = host.workspace_sessions.clone();
    let has_service = host.has_session_service.clone();
    workspace_protocol::initialize_default(
        file,
        has_service,
        || {
            Ok(!sessions
                .as_ref()
                .map_err(Clone::clone)?
                .headers()?
                .is_empty())
        },
        resolve_directory,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn override_skips_the_native_command_and_a_reload_cancels_a_pending_request() {
        let directory = std::env::temp_dir().join("사용자 문서");
        let configured =
            DocumentsPolicy::from_config(&json!({"documentsDirectory":directory})).unwrap();
        let lookups = Lookups::default();
        let initial = lookups.open();
        let path = resolve(&configured, lookups.subscribe(initial).unwrap(), async {
            panic!("Configured Documents must bypass native lookup");
        })
        .await
        .unwrap();
        assert_eq!(path, documents::workspace_path(&directory).unwrap());

        let request = lookups.open();
        let lifetime = lookups.subscribe(request).unwrap();
        let (ready, started) = tokio::sync::oneshot::channel();
        let policy = DocumentsPolicy::from_config(&json!({})).unwrap();
        let task = tokio::spawn(async move {
            resolve(&policy, lifetime, async {
                ready.send(()).unwrap();
                std::future::pending().await
            })
            .await
        });
        started.await.unwrap();
        lookups.reset();
        assert!(task.await.unwrap().is_err());
        assert!(lookups.subscribe(request).is_err());
    }

    #[tokio::test]
    async fn unresolved_documents_lookup_expires_without_closing_another_invocation() {
        let lookups = Lookups::default();
        let slow = lookups.open();
        let other = lookups.open();
        let mut unaffected = lookups.subscribe(other).unwrap();
        let policy = DocumentsPolicy::from_config(&json!({"documentsLookupTimeoutMs":1})).unwrap();
        assert!(resolve(
            &policy,
            lookups.subscribe(slow).unwrap(),
            std::future::pending()
        )
        .await
        .is_err());
        assert!(!unaffected.has_changed().unwrap());
        lookups.reset();
        assert!(unaffected.changed().await.is_err());
    }
}
