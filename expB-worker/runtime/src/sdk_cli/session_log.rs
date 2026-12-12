//! One live Session log: dense event sequence numbers, the current JSONL
//! writer generation (`session.v4.jsonl`, one compact record per line), and
//! the `session.event` notification for every appended event.
//!
//! Physical layout matches `@deepseek-ai/dsh-session-persistence-jsonl`:
//! `<root>/<projectKey(cwd)>/<encodeSegment(id)>/session.v<N>.jsonl` next to a
//! `session.lock` lease file. The header line carries no envelope; each body
//! line is `{"type","seq","time","data"[,"surfaceOp"]}`.
use super::output::Output;
use crate::session_lease::LeaseError;
use serde_json::{json, Map, Value};
use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

/// Current physical Session format generation written by this runtime.
pub(crate) const SESSION_FORMAT_VERSION: u64 = 4;

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

pub(crate) fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub(crate) enum Compression {
    None,
    Zstd,
}

pub(crate) struct SessionLog {
    pub id: String,
    pub header: Value,
    pub events: Vec<Value>,
    file: Option<File>,
    path: Option<PathBuf>,
    compression: Compression,
    _lease: Option<crate::session_lease::SessionWriteLease>,
    out: Output,
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

impl SessionLog {
    /// Create a new Session and its first writer generation.
    pub fn create(
        root: Option<&Path>,
        compression: Compression,
        id: &str,
        cwd: &str,
        out: Output,
    ) -> Result<Self, String> {
        let header = json!({
            "type": "session",
            "version": SESSION_FORMAT_VERSION,
            "id": id,
            "createdAt": now_ms(),
            "cwd": cwd,
            "isSeeded": false,
            "delegationDepth": 0,
        });
        let mut log = Self {
            id: id.to_owned(),
            header,
            events: Vec::new(),
            file: None,
            path: None,
            compression,
            _lease: None,
            out,
        };
        if let Some(root) = root {
            let dir = crate::session_artifacts::session_dir(root, Some(&units(cwd)), &units(id))?;
            std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            log._lease = Some(
                crate::session_lease::SessionWriteLease::acquire(
                    &dir,
                    &crate::wire::WireText(units(id)),
                )
                .map_err(|e: LeaseError| format!("session \"{id}\" lease: {e:?}"))?,
            );
            let name = crate::session_files::filename(
                SESSION_FORMAT_VERSION,
                crate::session_files::Encoding::Plain,
            )?;
            let path = dir.join(name);
            let mut options = OpenOptions::new();
            options.create_new(true).write(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options
                .open(&path)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            writeln!(file, "{}", log.header).map_err(|e| e.to_string())?;
            log.file = Some(file);
            log.path = Some(path);
        }
        Ok(log)
    }

    pub fn seq(&self) -> u64 {
        self.events.len() as u64
    }

    /// Append one event, persist it, and publish it to SDK subscribers.
    pub fn append(&mut self, kind: &str, data: Value, surface_op: Option<&str>) -> u64 {
        self.append_with(kind, data, &[], surface_op)
    }

    /// Append one event whose envelope carries extra fields between `data`
    /// and `surfaceOp` (for example a tool result's `sourceEventSeqs`).
    pub fn append_with(
        &mut self,
        kind: &str,
        data: Value,
        extra: &[(&str, Value)],
        surface_op: Option<&str>,
    ) -> u64 {
        let seq = self.seq();
        let mut record = Map::new();
        record.insert("type".into(), Value::String(kind.into()));
        record.insert("seq".into(), Value::from(seq));
        record.insert("time".into(), Value::from(now_ms()));
        record.insert("data".into(), data);
        for (key, value) in extra {
            record.insert((*key).into(), value.clone());
        }
        if let Some(op) = surface_op {
            record.insert("surfaceOp".into(), Value::String(op.into()));
        }
        let record = Value::Object(record);
        if let Some(file) = &mut self.file {
            let _ = writeln!(file, "{record}");
        }
        self.out.notify(
            "session.event",
            json!({"sessionId": self.id, "event": record}),
        );
        self.events.push(record);
        seq
    }

    /// Close the writer; a zstd-configured store compresses the closed generation.
    pub fn close(&mut self) {
        if let Some(file) = self.file.take() {
            let _ = file.sync_all();
        }
        if let (Compression::Zstd, Some(path)) = (&self.compression, self.path.take()) {
            if let Ok(bytes) = std::fs::read(&path) {
                let target = path.with_file_name(
                    crate::session_files::filename(
                        SESSION_FORMAT_VERSION,
                        crate::session_files::Encoding::Zstd,
                    )
                    .unwrap_or_default(),
                );
                if let Ok(compressed) = zstd::bulk::compress(&bytes, 3) {
                    if std::fs::write(&target, compressed).is_ok() {
                        let _ = std::fs::remove_file(&path);
                    }
                }
            }
        }
    }
}

impl Drop for SessionLog {
    fn drop(&mut self) {
        self.close();
    }
}
