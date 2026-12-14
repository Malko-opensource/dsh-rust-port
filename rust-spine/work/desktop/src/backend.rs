//! The Tauri shell's side of the desktop backend: the toolkit-free
//! controller, Host mount and requests live in `desktop_core::backend`; this
//! module implements its shell callbacks over the `AppHandle` and keeps the
//! accessors that read the Backend from Tauri's managed state.
pub(crate) use desktop_core::backend::{ui_round_trip, Backend, Host, HostUse, Paths};
use desktop_core::backend::BackendShell;
use ported_runtime::desktop_backend::{BackendResult, BackendState};
use std::sync::Arc;
use tauri::{AppHandle, Manager};

/// The Backend's shell: renderer startup and crash reporting on state
/// changes, request resets on teardown.
struct TauriShell(AppHandle);

impl BackendShell for TauriShell {
    fn backend_state(&self, state: BackendState) {
        let app = &self.0;
        if matches!(&state, BackendState::Starting) {
            crate::renderer_startup::starting(app);
        }
        match state {
            BackendState::Error { message, failure } => {
                let message = String::from_utf16_lossy(&message.0);
                crate::renderer_startup::failed(app, &message);
                #[cfg(windows)]
                crate::startup_recovery::report_diagnostic(
                    app,
                    ported_runtime::desktop_recovery::CrashSource::Host,
                    message,
                    String::from_utf16_lossy(&failure.inspect_for_report().0),
                    failure
                        .host_diagnostic()
                        .map(|text| String::from_utf16_lossy(&text.0)),
                );
                #[cfg(not(windows))]
                {
                    let _ = failure;
                    eprintln!("Desktop Host failed: {message}");
                    app.exit(1);
                }
            }
            #[cfg(windows)]
            state => crate::startup_recovery::backend_ready(
                app,
                matches!(state, BackendState::Ready),
            ),
            #[cfg(not(windows))]
            _ => (),
        }
    }

    fn reset_requests(&self) {
        crate::reset_workspace_requests(&self.0);
        crate::file_drag::reset(&self.0);
    }
}

/// The application's Backend over Tauri's async runtime.
pub(crate) fn new(app: &AppHandle, paths: Paths) -> Backend {
    Backend::new(
        Arc::new(TauriShell(app.clone())),
        tauri::async_runtime::handle().inner().clone(),
        paths,
    )
}

pub(crate) fn access(owner: &impl Manager<tauri::Wry>) -> Result<HostUse, String> {
    let backend = owner
        .try_state::<Backend>()
        .ok_or("Desktop Host is unavailable")?;
    backend
        .acquire()
        .ok_or_else(|| "Desktop Host is unavailable".into())
}

pub(crate) async fn close(app: &AppHandle) -> BackendResult {
    if let Some(backend) = app.try_state::<Backend>() {
        backend.close().await
    } else {
        Ok(())
    }
}
