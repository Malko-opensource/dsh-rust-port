use ported_runtime::{
    desktop_update::UpdateState,
    desktop_update_journal::{Action, Journal, DIRECTORY_ENV},
};
use std::{io, path::PathBuf};
use tauri::{AppHandle, Manager};

pub(crate) fn initialize(app: &AppHandle) -> io::Result<()> {
    if let Some(directory) = std::env::var_os(DIRECTORY_ENV) {
        let journal = Journal::create(
            &PathBuf::from(directory),
            app.package_info().version.to_string(),
        )?;
        app.manage(journal);
    }
    Ok(())
}

pub(crate) fn action(app: &AppHandle, action: Action) -> Result<(), String> {
    if let Some(journal) = app.try_state::<Journal>() {
        journal.action(action).map_err(|error| error.to_string())?;
    }
    Ok(())
}

pub(crate) fn state(app: &AppHandle, state: &UpdateState) -> Result<(), String> {
    if let Some(journal) = app.try_state::<Journal>() {
        journal.state(state).map_err(|error| error.to_string())?;
    }
    Ok(())
}
