//! Access the current durable Session through its SQLite or retained JSONL identity.
mod archive;
mod buffer;
mod cold_writer;
mod compaction;
pub use compaction::{CompactionError, SessionStorageCompaction};
pub use buffer::{
    BufferedSessionEvents, BufferedSessionWriter, SessionEventInput, SessionSurfaceOperation,
    WriteCancellation,
};
mod derived;
mod live;
mod tool_results;
pub(crate) use tool_results::ToolResultWatch;
pub use live::LiveSqliteSessions;
mod row;
mod recovery;
mod schema;
mod warm;
mod write;
pub use write::{ForkSource, PendingSqliteSession, SqliteSessionStatus, SqliteSessionWriter};
pub(crate) use write::{durable_directory, publish_new};

use crate::error_classes::{session_sites, NativeCause, NativeError};
use crate::digest::hex_sha256 as sha256;
use crate::wire::WireMap;
use crate::{
    session_files::{sqlite_header, Header, SessionReader, SessionStore, Summary},
    session_history::{CompleteSqliteRead, Snapshot},
    session_sql::{SqlFile, EVENT_CODEC_COLD},
    wire::WireText,
};
use rusqlite::{Connection, Row, Transaction};
use serde::de::Error as _;
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::ErrorKind,
    path::PathBuf,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn safe_int(v: i64) -> Result<i64> {
    if v.unsigned_abs() > 9_007_199_254_740_991 {
        return Err("SQLite integer exceeds the safe integer range".into());
    }
    Ok(v)
}
fn count(v: i64) -> Result<i64> {
    if v < 0 {
        return Err("negative SQLite count".into());
    }
    safe_int(v)
}
fn marker_name(id: &WireText) -> String {
    sha256(String::from_utf16_lossy(&id.0).as_bytes()) + ".json"
}

#[derive(Clone)]
pub struct SqliteSessions {
    files: SessionStore,
    directory: PathBuf,
    database: PathBuf,
    report_missing: bool,
    touch_enabled: bool,
    cold_after_ms: Option<i64>,
    initialized: std::sync::Arc<std::sync::Mutex<Option<derived::Worker>>>,
    writers: write::Writers,
    commits: std::sync::Arc<write::CommitQueue>,
    maintenance: std::sync::Arc<compaction::Gate>,
    write_failure: std::sync::Arc<std::sync::Mutex<Option<&'static str>>>,
}

struct Metadata {
    id: String,
    text: String,
    head: i64,
    head_uuid: String,
    count: i64,
    cut: i64,
}
impl Metadata {
    fn from_row(row: &Row<'_>) -> Result<Self> {
        count(row.get("base_seq")?)?;
        Ok(Self {
            id: row.get("session_id")?,
            text: row.get("header")?,
            head: safe_int(row.get("head_segment_id")?)?,
            head_uuid: row.get("head_segment_uuid")?,
            count: count(row.get("event_count")?)?,
            cut: count(row.get("inherited_count")?)?,
        })
    }
    fn check(&self, header: &Header) -> Result<()> {
        if !self.id.encode_utf16().eq(header.id.0.iter().copied()) {
            return Err("SQLite Session identity mismatch".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Segment {
    id: i64,
    parent: Option<i64>,
    base: i64,
    count: i64,
}
impl Segment {
    fn read(row: &Row<'_>) -> Result<Self> {
        let _: String = row.get("segment_uuid")?;
        let parent = row
            .get::<_, Option<i64>>("parent_id")?
            .map(safe_int)
            .transpose()?;
        let base = count(row.get("base_seq")?)?;
        if parent.is_none() && base != 0 {
            return Err("invalid root Segment base".into());
        }
        Ok(Self {
            id: safe_int(row.get("segment_id")?)?,
            parent,
            base,
            count: count(row.get("event_count")?)?,
        })
    }
    fn get(db: &Connection, id: i64) -> Result<Self> {
        let mut q = db.prepare_cached(SqlFile::StoreSegmentById.text()?)?;
        let mut rows = q.query([id])?;
        Self::read(rows.next()?.ok_or("Session references a missing segment")?)
    }
}

impl SqliteSessions {
    pub fn new(
        mut files: SessionStore,
        config: &serde_json::Value,
    ) -> std::result::Result<Self, String> {
        let report_missing = match config.get("recovery") {
            None => false,
            Some(v) if v == "replace" => false,
            Some(v) if v == "report" => true,
            _ => return Err("Unsupported SQLite Session recovery mode".into()),
        };
        for (key, min, max) in [
            ("listConcurrency", 1, 9_007_199_254_740_991u64),
            ("coldAfterDays", 0, 36_500u64),
        ] {
            if let Some(value) = config.get(key) {
                if !value
                    .as_f64()
                    .and_then(crate::session_files::format_count)
                    .is_some_and(|n| n >= min && n <= max)
                {
                    return Err(format!("Invalid SQLite Session {key}"));
                }
            }
        }
        files.root = crate::profile_preflight::absolute(&files.root, ".")?;
        let directory = files.root.join(".segments");
        let database = directory.join("sessions.sqlite");
        let cold_after_ms = config.get("coldAfterDays").and_then(|value| value.as_f64())
            .filter(|days| *days > 0.0).map(|days| days as i64 * 86_400_000);
        Ok(Self {
            files,
            directory,
            database,
            report_missing,
            touch_enabled: cold_after_ms.is_some(),
            cold_after_ms,
            initialized: Default::default(),
            writers: Default::default(),
            commits: Default::default(),
            maintenance: Default::default(),
            write_failure: Default::default(),
        })
    }
    fn records(&self) -> Result<Vec<String>> {
        let entries = match fs::read_dir(&self.directory) {
            Ok(dir) => dir,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(e.into()),
        };
        let mut records = Vec::new();
        for entry in entries {
            let name = entry?.file_name();
            if let Some(name) = name.to_str().filter(|n| n.ends_with(".json")) {
                records.push(name.to_owned());
            }
        }
        Ok(records)
    }

    fn scan(&self) -> Result<Vec<Header>> {
        let before = self.records()?;
        let mut known = HashSet::new();
        let mut routed = HashSet::new();
        let mut stored = Vec::new();
        if let Some(mut db) = self.open()? {
            let tx = db.transaction()?;
            {
                let mut q = tx.prepare(SqlFile::StoreSessions.text()?)?;
                let mut rows = q.query([])?;
                while let Some(row) = rows.next()? {
                    let meta = Metadata::from_row(row)?;
                    let id = WireText(meta.id.encode_utf16().collect());
                    routed.insert(marker_name(&id));
                    known.insert(id.0);
                    if let Ok(header) = sqlite_header(&meta.text) {
                        meta.check(&header)?;
                        stored.push(header);
                    }
                }
            }
            tx.commit()?;
        } else if self.report_missing && !before.is_empty() && !self.database.try_exists()? {
            return Err(session_sites::orphaned_database().into());
        }
        // Markers publish after the SQLite commit. Compare the earlier directory
        // snapshot with the later database scan, as the original list operation does.
        let remaining: HashSet<_> = self.records()?.into_iter().collect();
        if before.iter().any(|name| remaining.contains(name) && !routed.contains(name)) {
            return Err(session_sites::missing_listed_session().into());
        }
        let mut list = self.files.headers()?;
        list.retain(|h| !known.contains(&h.id.0));
        list.extend(stored);
        Ok(list)
    }
    fn marker(&self, id: &WireText) -> Result<bool> {
        let path = self.directory.join(marker_name(id));
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e.into()),
        };
        let stored = parse_marker(&String::from_utf8_lossy(&bytes)).map_err(|error| {
            let path = WireText(
                crate::workspaces::path_units(&path)
                    .unwrap_or_else(|_| path.to_string_lossy().encode_utf16().collect()),
            );
            session_sites::invalid_marker(&path, NativeCause::from_error(error))
        })?;
        if stored.0 != *id || stored.1 .0 != crate::workspaces::path_units(&self.database)? {
            return Err(session_sites::changed_database().into());
        }
        Ok(true)
    }
    fn header_for_id(&self, id: &WireText) -> Result<Option<Header>> {
        let marked = self.marker(id)?;
        if let Some(db) = self.open()? {
            let key = String::from_utf16_lossy(&id.0);
            let mut q = db.prepare(SqlFile::StoreSessionById.text()?)?;
            let mut rows = q.query([&key])?;
            if let Some(row) = rows.next()? {
                let meta = Metadata::from_row(row)?;
                let h = sqlite_header(&meta.text)?;
                meta.check(&h)?;
                if h.id != *id {
                    return Err("Session header identity mismatch".into());
                }
                return Ok(Some(h));
            }
            if marked && self.marker(id)? {
                return Err(session_sites::missing_session(id).into());
            }
        } else if marked {
            return Err(session_sites::missing_database().into());
        }
        Ok(self.files.header_for_id(id)?)
    }

    fn history(&self, header: &Header) -> Result<Snapshot> {
        let marked = self.marker(&header.id)?;
        let Some(mut db) = self.open()? else {
            if marked {
                return Err(session_sites::missing_database().into());
            }
            return Ok(self.files.read_history(header)?);
        };
        let id = String::from_utf16_lossy(&header.id.0);
        loop {
            let tx = db.transaction()?;
            let meta = {
                let mut q = tx.prepare(SqlFile::StoreSessionById.text()?)?;
                let mut rows = q.query([&id])?;
                rows.next()?.map(Metadata::from_row).transpose()?
            };
            let Some(meta) = meta else {
                if marked && self.marker(&header.id)? {
                    return Err(session_sites::missing_session(&header.id).into());
                }
                drop(tx);
                return Ok(self.files.read_history(header)?);
            };
            let current = sqlite_header(&meta.text)?;
            meta.check(&current)?;
            if current != *header {
                return Err("Session header changed during open".into());
            }
            if let Some(locator) = archive::locate(&tx, &id)? {
                tx.commit()?;
                match self.warm(&mut db, header, &meta, locator)? {
                    Some(s) => return Ok(s),
                    None => continue,
                }
            }
            let result = read_segments(&tx, meta, header)?;
            tx.commit()?;
            self.touch(&db, &id)?;
            return Ok(result);
        }
    }
}
fn parse_marker(text: &str) -> serde_json::Result<(WireText, WireText)> {
    let fields: WireMap<WireText> = serde_json::from_str(text)?;
    let id = fields.get(&WireText::from("id").0);
    let database = fields.get(&WireText::from("database").0);
    match (id, database) {
        (Some(id), Some(db)) if fields.entries().len() == 2 => Ok((id.clone(), db.clone())),
        _ => Err(serde_json::Error::custom(
            "expected exactly the id and database fields",
        )),
    }
}

fn read_segments(tx: &Transaction<'_>, meta: Metadata, header: &Header) -> Result<Snapshot> {
    let mut current = Segment::get(tx, meta.head)?;
    let mut end = meta.count;
    let mut seen = HashSet::new();
    let mut cached = HashMap::new();
    let mut ranges = Vec::new();
    loop {
        if !seen.insert(current.id) || end < current.base || end - current.base > current.count {
            return Err("Invalid Session segment chain".into());
        }
        ranges.push((current, end));
        let Some(parent) = current.parent.filter(|_| current.base > 0) else {
            break;
        };
        if !cached.contains_key(&parent) {
            let mut q = tx.prepare_cached(SqlFile::StoreSegmentAncestors.text()?)?;
            let mut rows = q.query([current.id, 0])?;
            while let Some(row) = rows.next()? {
                let segment = Segment::read(row)?;
                cached.insert(segment.id, segment);
            }
        }
        end = current.base;
        current = match cached.get(&parent) {
            Some(segment) => *segment,
            None => Segment::get(tx, parent)?,
        };
    }
    let mut replay = CompleteSqliteRead::default();
    let mut q = tx.prepare_cached(SqlFile::StoreEventsInRange.text()?)?;
    for (segment, end) in ranges.into_iter().rev() {
        let mut expected = segment.base;
        let mut rows = q.query([segment.id, expected, end])?;
        while let Some(r) = rows.next()? {
            if r.get::<_, i64>("seq")? != expected {
                break;
            }
            if r.get::<_, i64>("codec")? == EVENT_CODEC_COLD {
                return Err("Cold event has no archive record".into());
            }
            replay.logical(row::decode(r)?)?;
            expected += 1;
        }
        if expected != end {
            return Err("SQLite segment is incomplete".into());
        }
    }
    Ok(replay.finish_sqlite(header.seeded, meta.cut as u64, meta.count as u64)?)
}
fn reader_error(err: Box<dyn std::error::Error + Send + Sync>) -> String {
    match err.downcast_ref::<NativeError>() {
        Some(error) => error.message_string(),
        None => err.to_string(),
    }
}

impl SessionReader for SqliteSessions {
    fn workspace_file_session(
        &self,
        id: &WireText,
        directory_projection: bool,
    ) -> std::result::Result<Option<(Header, Option<WireText>)>, String> {
        Ok(self.header_for_id(id).map_err(reader_error)?.map(|header| {
            let cached = directory_projection
                .then(|| self.files.cached_directory(&header))
                .flatten();
            (header, cached)
        }))
    }
    fn headers(&self) -> std::result::Result<Vec<Header>, String> {
        self.scan().map_err(reader_error)
    }
    /// Stored Sessions with `stat` revisions (`head_segment_uuid:event_count`),
    /// then pending creates (`pending:<head>`), as the original `list` reports
    /// them. Legacy JSONL Sessions have no SQLite revision.
    fn revisions(&self) -> std::result::Result<Vec<(Header, Option<String>)>, String> {
        let pending: Vec<WireText> = self
            .writers
            .lock()
            .map_err(|_| "SQLite Session ownership failed")?
            .iter()
            .filter(|(_, entry)| entry.is_some())
            .map(|(id, _)| id.clone())
            .collect();
        let mut listed = Vec::new();
        for header in self.headers()? {
            let revision = self.stat_sqlite(&header.id)?.map(|status| status.revision);
            listed.push((header, revision));
        }
        for id in pending {
            if listed.iter().any(|(header, _)| header.id == id) {
                continue;
            }
            if let Some(status) = self.stat_sqlite(&id)? {
                listed.push((status.header, Some(status.revision)));
            }
        }
        Ok(listed)
    }
    fn read_history(&self, h: &Header) -> std::result::Result<Snapshot, String> {
        self.history(h).map_err(reader_error)
    }
    fn open_sqlite_session(&self, header: &Header) -> std::result::Result<Option<SqliteSessionWriter>, String> {
        self.open_existing_writer(header)
    }
    fn create_sqlite_session(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
    ) -> std::result::Result<Option<PendingSqliteSession>, String> {
        self.create_pending(header, inherited_count).map(Some)
    }
    fn fork_sqlite_session(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
        source: ForkSource<'_>,
    ) -> std::result::Result<Option<SqliteSessionWriter>, String> {
        self.create_fork(header, inherited_count, source).map(Some)
    }
    fn open_job_journal(
        &self,
        id: &WireText,
    ) -> std::result::Result<Option<std::sync::Arc<dyn crate::local_jobs::SessionJobJournal>>, String> {
        let header = self.header_for_id(id).map_err(reader_error)?;
        let Some(header) = header else { return Ok(None) };
        Ok(self.open_existing_writer(&header)?.map(|writer| {
            std::sync::Arc::new(writer) as std::sync::Arc<dyn crate::local_jobs::SessionJobJournal>
        }))
    }
    fn summarize(&self, h: Vec<Header>) -> Vec<Summary> {
        self.files.summarize(h)
    }
}
