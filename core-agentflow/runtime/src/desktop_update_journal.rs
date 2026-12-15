//! Opt-in desktop update qualification evidence with a closed field vocabulary.
use crate::{
    desktop_update::{Phase, UpdateState},
    native_path_ops::{is_absolute, Flavor},
    wire::WireText,
    workspaces::path_units,
};
use chrono::{SecondsFormat, Utc};
use serde_json::{json, Value};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

#[path = "desktop_update_journal_contract.rs"]
mod source;
pub use source::{Action, DIRECTORY_ENV};

pub struct Journal {
    path: PathBuf,
    version: String,
    writer: Mutex<Writer>,
}

#[derive(Default)]
struct Writer {
    sequence: u64,
    previous_state: Option<Value>,
}

fn state_fields(state: &UpdateState) -> Value {
    let mut value = json!({"phase":state.phase});
    if let Some(version) = &state.version {
        value["targetVersion"] = json!(version);
    }
    if state.phase == Phase::Downloading {
        if let Some(percent) = state.percent {
            let percent = percent.floor();
            value["percent"] = if percent >= i64::MIN as f64 && percent < -(i64::MIN as f64) {
                json!(percent as i64)
            } else {
                json!(percent)
            };
        }
    }
    if state.phase == Phase::Error {
        if let Some(failed) = state.failed_operation {
            value["failedOperation"] = json!(failed);
        }
        let code = source::CODES.iter().copied().find(|code| {
            state
                .message
                .as_deref()
                .is_some_and(|text| text.contains(code))
        });
        value["errorCode"] = json!(code.unwrap_or(source::UNCLASSIFIED));
    }
    value
}

fn private_file() -> OpenOptions {
    let mut open = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.mode(0o600);
    }
    open
}

impl Journal {
    pub fn create(directory: &Path, version: String) -> io::Result<Self> {
        let units = path_units(directory)
            .map(WireText)
            .map_err(io::Error::other)?;
        if !is_absolute(Flavor::host(), &units) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "desktop update journal: directory must be absolute",
            ));
        }
        fs::create_dir_all(directory)?;
        let path = directory.join(format!(
            "{}-{}.jsonl",
            Utc::now().timestamp_millis(),
            uuid::Uuid::new_v4()
        ));
        private_file()
            .write(true)
            .create_new(true)
            .open(&path)?
            .sync_all()?;
        let journal = Self {
            path,
            version,
            writer: Mutex::default(),
        };
        journal.action(Action::Started)?;
        Ok(journal)
    }

    pub fn action(&self, action: Action) -> io::Result<()> {
        let mut writer = self
            .writer
            .lock()
            .map_err(|_| io::Error::other("Desktop update journal interrupted"))?;
        self.append(&mut writer, json!({"event":action.label()}))
    }

    pub fn state(&self, state: &UpdateState) -> io::Result<()> {
        let mut writer = self
            .writer
            .lock()
            .map_err(|_| io::Error::other("Desktop update journal interrupted"))?;
        let value = state_fields(state);
        if writer.previous_state.as_ref() == Some(&value) {
            return Ok(());
        }
        let mut event = json!({"event":"state"});
        event
            .as_object_mut()
            .unwrap()
            .extend(value.as_object().unwrap().clone());
        self.append(&mut writer, event)?;
        writer.previous_state = Some(value);
        Ok(())
    }

    fn append(&self, writer: &mut Writer, event: Value) -> io::Result<()> {
        let mut row = json!({
            "schemaVersion": source::SCHEMA_VERSION,
            "sequence": writer.sequence,
            "time": Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
            "pid": std::process::id(),
            "version": self.version,
        });
        writer.sequence += 1;
        row.as_object_mut()
            .unwrap()
            .extend(event.as_object().unwrap().clone());
        let mut bytes = serde_json::to_vec(&row)?;
        bytes.push(b'\n');
        let mut file = private_file().append(true).create(true).open(&self.path)?;
        file.write_all(&bytes)?;
        file.sync_all()
    }
}

#[cfg(test)]
mod tests;
