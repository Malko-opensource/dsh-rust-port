//! Windows command-management dialogs for apps/desktop/src/command-management.ts.
#[path = "command_management_copy.rs"]
mod command_management_copy;
#[path = "command_manager_entry.rs"]
mod command_manager_entry;

use command_manager_entry::{run, Operation, State, WorkerError};
use ported_runtime::{desktop_locale, node_path::Flavor, scalar_pattern::replace_text};
use std::{future::Future, path::Path};
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

#[derive(Clone, Copy)]
pub(crate) enum DialogKind {
    Info,
    Warning,
    Error,
}

pub(crate) struct Dialog {
    pub kind: DialogKind,
    pub title: String,
    pub message: String,
    pub detail: String,
    pub technical_details: Option<String>,
    pub buttons: Vec<String>,
    pub default_id: usize,
    pub cancel_id: usize,
}

#[derive(Default)]
pub(crate) struct CommandManager {
    operation: Mutex<()>,
}

pub(crate) struct Context<'a> {
    pub resources: &'a Path,
    pub is_packaged: bool,
    pub is_installed_location: bool,
    pub is_installing: &'a (dyn Fn() -> bool + Sync),
    pub is_quitting: &'a (dyn Fn() -> bool + Sync),
    pub message: &'a (dyn Fn(&str) -> String + Sync),
}

impl Context<'_> {
    fn dialog(&self, kind: DialogKind, key: &str, buttons: &[&str], cancel_id: usize) -> Dialog {
        Dialog {
            kind,
            title: (self.message)("cliCommandTitle"),
            message: (self.message)(key),
            detail: String::new(),
            technical_details: None,
            buttons: buttons.iter().map(|key| (self.message)(key)).collect(),
            default_id: 0,
            cancel_id,
        }
    }

    fn path_message(&self, key: &str, path: &str) -> String {
        let message: Vec<_> = (self.message)(key).encode_utf16().collect();
        let needle: Vec<_> = "{path}".encode_utf16().collect();
        let replacement: Vec<_> = path.encode_utf16().collect();
        String::from_utf16_lossy(&replace_text(&message, &needle, &replacement, false))
    }
}

fn shadowed(state: &State, destination: &str) -> bool {
    fn comparable(path: &str) -> String {
        let path: Vec<_> = path.encode_utf16().collect();
        String::from_utf16_lossy(&Flavor::Windows.join(&[&path])).to_lowercase()
    }
    state
        .active_command
        .as_deref()
        .is_some_and(|active| comparable(active) != comparable(destination))
}

/// Tray actions share the same owner and shutdown state as the desktop shell.
pub(crate) fn open(app: &AppHandle) {
    if crate::quit::approved(app) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let Ok(resources) = app.path().resource_dir() else {
            return;
        };
        let launcher = resources.join("runtime/cli/bin");
        let packaged = launcher.join("dsh.cmd").is_file() && launcher.join("dsh.exe").is_file();
        let locale = desktop_locale::resolve(crate::shell_tray::current_language(&app));
        let installation = || crate::update_feed::is_installing(&app);
        let quitting = || crate::quit::approved(&app);
        let message = |key: &str| command_management_copy::copy(locale.messages, key);
        let manager = app.state::<CommandManager>();
        manager
            .show(
                Context {
                    resources: &resources,
                    is_packaged: packaged,
                    is_installed_location: true,
                    is_installing: &installation,
                    is_quitting: &quitting,
                    message: &message,
                },
                |dialog| {
                    let app = app.clone();
                    async move {
                        tauri::async_runtime::spawn_blocking(move || show_owned(&app, dialog))
                            .await
                            .ok()
                            .flatten()
                    }
                },
            )
            .await;
    });
}

fn show_owned(app: &AppHandle, dialog: Dialog) -> Option<usize> {
    use windows::Win32::Foundation::HWND;

    if crate::quit::approved(app) {
        return None;
    }
    let owner = app
        .get_window("main")
        .filter(|window| window.is_visible().unwrap_or(false))
        .and_then(|window| window.hwnd().ok());
    let labels: Vec<_> = dialog.buttons.iter().map(String::as_str).collect();
    let mut detail = dialog.detail;
    if let Some(technical) = dialog.technical_details {
        if !detail.is_empty() {
            detail.push_str("\n\n");
        }
        detail.push_str(&technical);
    }
    let choose = crate::native_dialog::choose_command(
        &dialog.title,
        &dialog.message,
        &detail,
        &labels,
        dialog.default_id,
        owner.map(|window| HWND(window.0)).unwrap_or_default(),
        dialog.kind,
    );
    choose.ok().map(|choice| {
        if choice == usize::MAX {
            dialog.cancel_id
        } else {
            choice
        }
    })
}

impl CommandManager {
    /// Updater preparation waits for the open dialog and its worker to finish.
    pub(crate) async fn reserve_update(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.operation.lock().await
    }

    /// The shell supplies a parented dialog and returns the selected index, or None on dismissal.
    pub(crate) async fn show<F>(&self, context: Context<'_>, mut show: impl FnMut(Dialog) -> F)
    where
        F: Future<Output = Option<usize>>,
    {
        let Ok(_operation) = self.operation.try_lock() else {
            drop(self.operation.lock().await);
            return;
        };
        let blocked = if !context.is_packaged || !context.is_installed_location {
            Some("cliCommandInstallApp")
        } else if (context.is_installing)() {
            Some("cliCommandUpdating")
        } else {
            None
        };
        if let Some(key) = blocked {
            show(context.dialog(DialogKind::Info, key, &["cliCommandClose"], 0)).await;
            return;
        }
        if let Err(error) = manage(&context, &mut show).await {
            if (context.is_quitting)() || error.code == "ECANCELED" {
                return;
            }
            let key = match error.code.as_str() {
                "ESTALE" => "cliCommandChanged",
                "EOWNERSHIP" => "cliCommandOwnershipError",
                _ => "cliCommandFailed",
            };
            let mut dialog = context.dialog(DialogKind::Error, key, &["cliCommandClose"], 0);
            dialog.technical_details = Some(error.message);
            show(dialog).await;
        }
    }
}

async fn manage<F>(
    context: &Context<'_>,
    show: &mut impl FnMut(Dialog) -> F,
) -> Result<(), WorkerError>
where
    F: Future<Output = Option<usize>>,
{
    let state = run(context.resources, Operation::Inspect, None).await?;
    let destination = state.destination()?;
    let other = shadowed(&state, &destination);
    let kind = if other {
        DialogKind::Warning
    } else {
        DialogKind::Info
    };
    let mut dialog = if state.managed {
        let key = if state.available {
            "cliCommandInstalled"
        } else {
            "cliCommandBroken"
        };
        context.dialog(
            kind,
            key,
            &["cliCommandClose", "cliCommandRepair", "cliCommandRemove"],
            0,
        )
    } else {
        context.dialog(
            kind,
            "cliCommandNotInstalled",
            &["cliCommandInstall", "cancel"],
            1,
        )
    };
    let mut details = vec![context.path_message("cliCommandLocation", &destination)];
    if let Some(active) = &state.active_command {
        details.push(context.path_message("cliCommandSelected", active));
    }
    if let Some(target) = &state.target {
        details.push(context.path_message("cliCommandTarget", target));
    }
    if other {
        details.push((context.message)("cliCommandShadowed"));
    }
    if state.selection_unknown {
        details.push((context.message)("cliCommandSelectionUnknown"));
    }
    dialog.detail = details.join("\n\n");

    let choice = show(dialog).await;
    if (context.is_quitting)() {
        return Ok(());
    }
    let operation = match (state.managed, choice) {
        (true, Some(1)) | (false, Some(0)) => Operation::Install,
        (true, Some(2)) => Operation::Remove,
        _ => return Ok(()),
    };
    let installing = matches!(operation, Operation::Install);
    let owns_selection = state.managed && !other;
    let occupied = state.owned_directory.is_some() || state.active_command.is_some();
    if installing && (state.selection_unknown || (!owns_selection && occupied)) {
        let mut confirmation = context.dialog(
            DialogKind::Warning,
            "cliCommandSwitch",
            &["cliCommandContinue", "cancel"],
            1,
        );
        confirmation.default_id = 1;
        let selected = if state.selection_unknown {
            (context.message)("cliCommandSelectionUnknown")
        } else {
            context.path_message(
                "cliCommandSelected",
                state.active_command.as_deref().unwrap_or(&destination),
            )
        };
        confirmation.detail = [selected, (context.message)("cliCommandPreserve")].join("\n\n");
        if show(confirmation).await != Some(0) || (context.is_quitting)() {
            return Ok(());
        }
    }

    let result = run(context.resources, operation, Some(&state.fingerprint)).await?;
    if (context.is_quitting)() {
        return Ok(());
    }
    let current = run(context.resources, Operation::Inspect, None).await?;
    let other = installing && shadowed(&current, &current.destination()?);
    let (message, detail) = if installing {
        ("cliCommandInstalled", "cliCommandNewTerminal")
    } else {
        (
            "cliCommandRemoved",
            if state.managed && state.backup.is_some() {
                "cliCommandPreviousRestored"
            } else {
                "cliCommandOtherKept"
            },
        )
    };
    let kind = if other {
        DialogKind::Warning
    } else {
        DialogKind::Info
    };
    let mut dialog = context.dialog(kind, message, &["cliCommandClose"], 0);
    let mut details = vec![(context.message)(detail)];
    if let Some(active) = current.active_command.as_deref().filter(|_| other) {
        details.push(context.path_message("cliCommandSelected", active));
        details.push((context.message)("cliCommandShadowed"));
    }
    if installing && current.selection_unknown {
        details.push((context.message)("cliCommandSelectionUnknown"));
    }
    if let Some(backup) = &result.preserved_backup {
        details.push(context.path_message("cliCommandBackupKept", backup));
    }
    dialog.detail = details.join("\n\n");
    if !(context.is_quitting)() {
        show(dialog).await;
    }
    Ok(())
}
