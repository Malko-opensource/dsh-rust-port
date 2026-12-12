use crate::{quit_copy, shell_tray};
use ported_runtime::desktop_tasks::{Inspection, DEADLINE_MS};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, Manager};

#[derive(Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Inspecting,
    Installing,
    Approved,
    Disposed,
}
#[derive(Default)]
pub(crate) struct Quit(Mutex<Phase>, AtomicBool);

pub(crate) struct Install<'a>(tauri::State<'a, Quit>);
impl Install<'_> {
    pub(crate) fn approve(&self) {
        *self.0.0.lock().unwrap() = Phase::Approved;
    }
}
impl Drop for Install<'_> {
    fn drop(&mut self) {
        let mut phase = self.0.0.lock().unwrap();
        if *phase == Phase::Installing { *phase = Phase::Idle; }
    }
}

pub(crate) fn reserve_install(app: &AppHandle) -> Result<Install<'_>, String> {
    let quit = app.state::<Quit>();
    {
        let mut phase = quit.0.lock().unwrap();
        if *phase != Phase::Idle { return Err("Desktop is already stopping or installing an update".into()); }
        *phase = Phase::Installing;
    }
    Ok(Install(quit))
}

pub(crate) fn approved(app: &AppHandle) -> bool {
    matches!(
        *app.state::<Quit>().0.lock().unwrap(),
        Phase::Approved | Phase::Disposed
    )
}

pub(crate) fn completed(app: &AppHandle) -> bool {
    *app.state::<Quit>().0.lock().unwrap() == Phase::Disposed
}

pub(crate) async fn inspection(
    host: Option<crate::backend::HostRef>,
) -> Option<Result<Inspection, String>> {
    let host = host?;
    // The task roster is Host state: inspect it on the host thread, where the
    // deadline also drops an inspection that has not answered.
    let inspection = host.spawn(|host| async move {
        tokio::time::timeout(
            Duration::from_millis(DEADLINE_MS),
            host.quit_inspection.inspect(),
        )
        .await
    });
    Some(match inspection.await {
        Ok(Ok(result)) => result,
        Ok(Err(_)) => Err("desktop quit: inspection timed out".into()),
        Err(error) => Err(error.to_string()),
    })
}
pub(crate) fn decision_row(result: Option<Result<Inspection, String>>) -> usize {
    match result {
        None => 0,
        Some(Err(error)) => {
            eprintln!("desktop quit: task inspection unavailable: {error}");
            1
        }
        Some(Ok(view)) => {
            2 + usize::from(view.active_tasks) + 2 * usize::from(view.scheduled_tasks)
        }
    }
}

#[cfg(not(windows))]
fn show(_: &'static quit_copy::QuitCopy, _: &'static str) -> Result<bool, String> {
    Err("The Windows quit dialog requires Windows".into())
}
#[cfg(windows)]
fn show(copy: &'static quit_copy::QuitCopy, detail: &'static str) -> Result<bool, String> {
    Ok(crate::native_dialog::choose(copy.title, copy.message, detail, &copy.buttons, 0)? == 0)
}

pub(crate) fn request(app: &AppHandle, code: i32) {
    {
        let state = app.state::<Quit>();
        let mut phase = state.0.lock().unwrap();
        // Repeated Windows requests share this in-flight decision and leave
        // focus with the ownerless native dialog, including when main is hidden.
        if *phase != Phase::Idle {
            return;
        }
        *phase = Phase::Inspecting;
    }
    // Capture the same published Host as the initiating quit request. A later
    // attempt may become ready while the dialog is waiting for the UI thread.
    let inspector = crate::backend::access(app)
        .ok()
        .map(crate::backend::HostUse::detach);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let row = decision_row(inspection(inspector).await);
        let id = shell_tray::current_language(&app);
        let copy = quit_copy::WINDOWS
            .iter()
            .find(|v| v.id == id)
            .expect("desktop language comes from the pinned dictionaries");
        let accepted = if let Some(detail) = copy.details[row] {
            {
                let phase = app.state::<Quit>();
                if *phase.0.lock().unwrap() != Phase::Inspecting {
                    return;
                }
            }
            // The original before-quit handler finishes shutdown on dialog
            // failure. A failed inspection instead uses the active-task warning.
            match tauri::async_runtime::spawn_blocking(move || show(copy, detail)).await {
                Ok(Ok(answer)) => answer,
                Ok(Err(error)) => {
                    eprintln!("desktop quit: {error}");
                    true
                }
                Err(error) => {
                    eprintln!("desktop quit: {error}");
                    true
                }
            }
        } else {
            true
        };
        let main = app.clone();
        let _ = app.run_on_main_thread(move || {
            {
                let state = main.state::<Quit>();
                let mut phase = state.0.lock().unwrap();
                if *phase != Phase::Inspecting {
                    return;
                }
                *phase = if accepted {
                    Phase::Approved
                } else {
                    Phase::Idle
                };
            }
            if accepted {
                shell_tray::dispose(&main);
                for window in quit_copy::HIDE_BEFORE_CLEANUP {
                    match window {
                        quit_copy::QuitWindow::Welcome => crate::welcome_window::hide(&main),
                        quit_copy::QuitWindow::Main => {
                            if let Some(window) = main.get_window("main") {
                                let _ = window.hide();
                            }
                        }
                    }
                }
                tauri::async_runtime::spawn(async move {
                    if let Err(error) = stop(&main).await {
                        eprintln!("Desktop Host cleanup failed: {}", error.message_string());
                    }
                    main.exit(code);
                });
            } else {
                crate::welcome_flow::restore(&main);
            }
        });
    });
}
pub(crate) async fn stop(app: &AppHandle) -> ported_runtime::desktop_backend::BackendResult {
    let pending = begin_stop(app);
    finish_stop(app, pending).await
}

/// [`stop`] for a thread that must not return before cleanup has finished:
/// the UI thread at `RunEvent::Exit` and the recovery dialog's worker. The
/// window steps run on this thread, as they did under `block_on`; the rest
/// runs on the async runtime (Host teardown on the host thread) while this
/// thread waits for its acknowledgement, so no future is driven here.
pub(crate) fn stop_and_wait(app: &AppHandle) -> ported_runtime::desktop_backend::BackendResult {
    let pending = begin_stop(app);
    let (answer, done) = std::sync::mpsc::channel();
    let owner = app.clone();
    tauri::async_runtime::spawn(async move {
        let _ = answer.send(finish_stop(&owner, pending).await);
    });
    done.recv().unwrap_or_else(|_| {
        Err(ported_runtime::desktop_backend::BackendFailure::error(
            "Desktop Host cleanup was abandoned",
        ))
    })
}

struct PendingStop {
    history: Result<(), String>,
    policy: Option<tauri::async_runtime::JoinHandle<()>>,
    reports: tauri::async_runtime::JoinHandle<()>,
}

fn begin_stop(app: &AppHandle) -> PendingStop {
    crate::renderer_startup::close(app);
    let quit = app.state::<Quit>();
    {
        let mut phase = quit.0.lock().unwrap();
        if *phase != Phase::Disposed {
            *phase = Phase::Approved;
        }
    }
    let history = if !quit.1.swap(true, Ordering::AcqRel) {
        crate::update_journal::action(app, ported_runtime::desktop_update_journal::Action::QuitRequested)
    } else {
        Ok(())
    };
    // The policy task is aborted here and awaited in `finish_stop`.
    let policy = crate::mandatory_policy::abort(app);
    crate::mandatory_update_window::dispose(app);
    crate::update_feed::dispose(app);
    let owner = app.clone();
    let reports = tauri::async_runtime::spawn_blocking(move || {
        if let Some(reports) = owner.try_state::<crate::operation_report_job::Supervisor>() {
            reports.stop();
        }
    });
    PendingStop { history, policy, reports }
}

async fn finish_stop(
    app: &AppHandle,
    pending: PendingStop,
) -> ported_runtime::desktop_backend::BackendResult {
    let PendingStop { history, policy, reports } = pending;
    let quit = app.state::<Quit>();
    // As the original's finishQuit: the policy disposal and the Host close run
    // side by side.
    let (_, host_result) = tokio::join!(
        async {
            if let Some(policy) = policy {
                let _ = policy.await;
            }
        },
        crate::backend::close(app),
    );
    let journal_result = drain_operation_journal(app).await;
    let reports_result = reports.await;
    *quit.0.lock().unwrap() = Phase::Disposed;
    host_result?;
    journal_result?;
    reports_result.map_err(|error| ported_runtime::desktop_backend::BackendFailure::from_native(&error))?;
    history.map_err(ported_runtime::desktop_backend::BackendFailure::error)
}

pub(crate) async fn drain_operation_journal(app: &AppHandle) -> ported_runtime::desktop_backend::BackendResult {
    let owner = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(journal) = owner.try_state::<ported_runtime::operation_history::OperationJournal>() {
            let _ = journal.drain_desktop();
        }
    })
    .await
    .map_err(|error| ported_runtime::desktop_backend::BackendFailure::from_native(&error))
}
