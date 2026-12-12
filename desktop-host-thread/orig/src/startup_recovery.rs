use crate::{device_info, native_dialog, operation_report_job::Supervisor, quit, shell_tray};
use ported_runtime::desktop_locale;
use ported_runtime::desktop_recovery::{
    self as recovery, Action, CrashApp, CrashPhase, CrashReport, CrashSource, RendererConsoleTail,
    Report,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Mutex, OnceLock,
    },
    time::Duration,
};
use tauri::{AppHandle, Manager};

pub(crate) fn prune(app: &AppHandle) {
    if let Ok(dir) = app.path().app_log_dir() {
        tauri::async_runtime::spawn_blocking(move || {
            if let Err(error) = recovery::prune_reports(&dir) {
                eprintln!("dsh desktop: cannot prune crash reports: {error}");
            }
        });
    }
}

pub(crate) fn reveal(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::{
        core::PCWSTR,
        Win32::{
            System::Com::{
                CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
            },
            UI::Shell::{SHOpenFolderAndSelectItems, SHParseDisplayName},
        },
    };
    fs::metadata(path).map_err(|e| e.to_string())?;
    let path = path
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    // Keep the file selection independent of Explorer's command-line quoting.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|e| e.to_string())?;
        let mut item = std::ptr::null_mut();
        let result = SHParseDisplayName(PCWSTR(path.as_ptr()), None, &mut item, 0, None)
            .and_then(|()| SHOpenFolderAndSelectItems(item, None, 0));
        if !item.is_null() {
            CoTaskMemFree(Some(item.cast()));
        }
        CoUninitialize();
        result.map_err(|e| e.to_string())
    }
}

struct ReportWrite {
    state: Report,
    completion: mpsc::Receiver<Result<PathBuf, String>>,
}
impl ReportWrite {
    fn wait(&mut self, timeout: Duration) {
        if !matches!(self.state, Report::Pending) {
            return;
        }
        self.state = match self.completion.recv_timeout(timeout) {
            Ok(Ok(path)) => Report::Ready(path),
            Ok(Err(e)) => {
                eprintln!("dsh desktop: could not write crash report: {e}");
                Report::Failed
            }
            Err(mpsc::RecvTimeoutError::Timeout) => Report::Pending,
            Err(mpsc::RecvTimeoutError::Disconnected) => Report::Failed,
        }
    }
}

#[derive(Default)]
pub(crate) struct Diagnostics {
    home: OnceLock<PathBuf>,
    ready: AtomicBool,
    reported: AtomicBool,
    console: Mutex<RendererConsoleTail>,
}

pub(crate) fn set_home(app: &AppHandle, home: &Path) {
    let _ = app.state::<Diagnostics>().home.set(home.to_owned());
}

pub(crate) fn backend_ready(app: &AppHandle, ready: bool) {
    if !quit::approved(app) {
        app.state::<Diagnostics>()
            .ready
            .store(ready, Ordering::Release);
    }
}

pub(crate) fn renderer_console(app: &AppHandle, line: String) {
    app.state::<Diagnostics>()
        .console
        .lock()
        .unwrap()
        .push(line);
}

pub(crate) fn active(app: &AppHandle) -> bool {
    app.try_state::<Diagnostics>()
        .is_some_and(|state| state.reported.load(Ordering::Acquire))
}

pub(crate) fn report(app: &AppHandle, source: CrashSource, message: String) {
    report_diagnostic(
        app,
        source,
        message.clone(),
        format!("Error: {message}"),
        None,
    );
}

pub(crate) fn report_diagnostic(
    app: &AppHandle,
    source: CrashSource,
    mut error: String,
    diagnostic: String,
    host_diagnostic: Option<String>,
) {
    eprintln!("dsh desktop: {error}");
    crate::renderer_startup::failed(app, &error);
    let state = app.state::<Diagnostics>();
    let stopping = quit::approved(app);
    if !stopping && state.reported.swap(true, Ordering::AcqRel) {
        return;
    }
    crate::mandatory_update_window::dispose(app);
    crate::welcome_flow::retire(app);
    // Capture phase, UTC time and the primary renderer's recent errors at the failure, before dispatch.
    let time = std::time::SystemTime::now().into();
    let phase = if state.ready.load(Ordering::Acquire) {
        CrashPhase::Running
    } else {
        CrashPhase::Startup
    };
    let console = state.console.lock().unwrap().snapshot();
    let home = state.home.get().cloned();
    let locale = desktop_locale::resolve(shell_tray::current_language(app));
    let directory = app.path().app_log_dir().map_err(|e| e.to_string());
    let name = app
        .config()
        .product_name
        .clone()
        .unwrap_or_else(|| app.package_info().name.clone());
    let version = app.package_info().version.to_string();
    let journal_dir = app
        .path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(crate::operation_report_job::JOURNAL_DIRECTORY));
    let planned = !stopping && journal_dir.is_some() && app.state::<Supervisor>().planned();
    let (done, completion) = mpsc::channel();
    let owner = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let shell = match tauri::webview_version() {
            Ok(version) => format!("Tauri {} / WebView2 {version}", tauri::VERSION),
            Err(_) => format!("Tauri {}", tauri::VERSION),
        };
        let report = CrashReport {
            time,
            source,
            phase,
            error: &diagnostic,
            host_diagnostic: host_diagnostic.as_deref(),
            renderer_console: &console,
            operation_history_planned: planned,
            app: CrashApp {
                name: &name,
                version: &version,
                platform: device_info::PLATFORM,
                arch: device_info::app_arch(),
                shell: &shell,
                runtime: env!("DSH_RUST_VERSION"),
                locale: locale.id,
                pid: std::process::id(),
            },
        };
        let result = directory.and_then(|dir| {
            report
                .write(&dir)
                .map_err(|e| format!("{}: {e}", dir.join(report.file_name()).display()))
        });
        if let Err(error) = &result {
            eprintln!("dsh desktop: crash report could not be written: {error}");
        }
        let path = result.as_ref().ok().cloned();
        let _ = done.send(result);
        if let (true, Some(path), Some(journal_dir)) = (planned, path, journal_dir) {
            let journal = owner.try_state::<ported_runtime::operation_history::OperationJournal>()
                .and_then(|journal| journal.observed_status());
            owner.state::<Supervisor>().start(path, journal_dir, journal);
        }
    });
    if stopping {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut report = ReportWrite {
            state: Report::Pending,
            completion,
        };
        let timeout = Duration::from_millis(recovery::CRASH_REPORT_WAIT_MS as u64);
        report.wait(timeout);
        let messages = locale.messages;
        let mut message = messages.fatalSummary;
        loop {
            report.wait(Duration::ZERO);
            let dialog = recovery::dialog(&error, messages, message, &report.state);
            let labels = dialog
                .buttons
                .iter()
                .map(|(label, _)| *label)
                .collect::<Vec<_>>();
            let action = match native_dialog::choose(
                dialog.title,
                dialog.message,
                &dialog.detail,
                &labels,
                recovery::DEFAULT_BUTTON,
            ) {
                Ok(i) => dialog
                    .buttons
                    .get(if i < labels.len() {
                        i
                    } else {
                        recovery::CANCEL_BUTTON
                    })
                    .map(|(_, action)| *action)
                    .unwrap_or(Action::Exit),
                Err(e) => {
                    eprintln!("dsh desktop: recovery dialog failed: {e}");
                    if let Err(error) = tauri::async_runtime::block_on(quit::stop(&app)) {
                        eprintln!("Desktop Host cleanup failed: {}", error.message_string());
                    }
                    app.exit(1);
                    return;
                }
            };
            match action {
                Action::Reveal => {
                    report.wait(timeout);
                    if let Report::Ready(path) = &report.state {
                        message = match reveal(path) {
                            Ok(()) => messages.reportShareHint,
                            Err(e) => {
                                eprintln!("dsh desktop: cannot reveal report: {e}");
                                messages.reportRevealFailed
                            }
                        };
                    }
                }
                Action::Exit => {
                    if let Err(error) = tauri::async_runtime::block_on(quit::stop(&app)) {
                        eprintln!("Desktop Host cleanup failed: {}", error.message_string());
                    }
                    app.exit(0);
                    return;
                }
                Action::Disable | Action::Restart => {
                    if let Err(failure) = tauri::async_runtime::block_on(quit::stop(&app)) {
                        message = messages.recoveryOperationFailed;
                        error = failure.message_string();
                        continue;
                    }
                    if action == Action::Disable {
                        let repair = home
                            .as_deref()
                            .ok_or_else(|| "Desktop profile directory unavailable".to_owned())
                            .and_then(recovery::disable_desktop_plugins);
                        if let Err(failure) = repair {
                            message = messages.recoveryOperationFailed;
                            error = failure;
                            continue;
                        }
                    }
                    app.request_restart();
                    return;
                }
            }
        }
    });
}
