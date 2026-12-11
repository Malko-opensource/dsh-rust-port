//! The shared Harness-home identity used by the DeepSeek Messages client.
use super::http_contract::C_ANONYMOUS_USER_ID_FILE_NAME;
use std::{
    collections::HashMap,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex},
};

static IDENTITIES: LazyLock<Mutex<HashMap<PathBuf, Arc<str>>>> = LazyLock::new(Mutex::default);

pub(super) fn for_home(home: &Path) -> Arc<str> {
    let file = home.join(String::from_utf16_lossy(C_ANONYMOUS_USER_ID_FILE_NAME));
    let mut identities = IDENTITIES.lock().unwrap();
    identities
        .entry(file.clone())
        .or_insert_with(|| {
            read(&file).unwrap_or_else(|| {
                let created = uuid::Uuid::new_v4().to_string();
                let line = format!("{created}\n");
                let written = fs::create_dir_all(home).and_then(|()| {
                    OpenOptions::new()
                        .create_new(true)
                        .write(true)
                        .open(&file)?
                        .write_all(line.as_bytes())
                });
                if written.is_err() {
                    if let Some(winner) = read(&file) {
                        return winner;
                    }
                    let _ = fs::write(&file, line);
                }
                created.into()
            })
        })
        .clone()
}

fn read(file: &Path) -> Option<Arc<str>> {
    let text = fs::read_to_string(file).ok()?;
    let value = text.trim();
    (value.len() == 36 && uuid::Uuid::parse_str(value).is_ok()).then(|| value.into())
}
