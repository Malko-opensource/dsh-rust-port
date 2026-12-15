// Session discovery reads one physical header. Headers and cache hints are
// not permission to open an agent, restore events or publish a migration.
use crate::wire::WireText;
use crate::wire_records::port_types_f51b93a0f430::T_SessionListMetadata as Metadata;
use serde::Serialize;
use serde_json::value::RawValue;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

pub use crate::session_headers::CURRENT;
mod jsonl_migration;
mod jsonl_write;
pub use jsonl_write::JsonlSessionWriter;
type Fields = HashMap<String, Box<RawValue>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Plain,
    Zstd,
}

pub fn filename(version: u64, encoding: Encoding) -> Result<String, String> {
    let units = crate::session_artifacts::f_sessionFormatLogFilename(version as f64)
        .map_err(|error| String::from_utf16_lossy(&error.message.0))?;
    let mut name = String::from_utf16(&units).map_err(|error| error.to_string())?;
    if encoding == Encoding::Zstd {
        name.push_str(".zstd");
    }
    Ok(name)
}

pub fn parse_filename(name: &str, encoding: Encoding) -> Option<u64> {
    let plain = match encoding {
        Encoding::Plain => name,
        Encoding::Zstd => name.strip_suffix(".zstd")?,
    };
    let units: Vec<u16> = plain.encode_utf16().collect();
    crate::session_artifacts::f_parseSessionFormatLogFilename(&units).map(|version| version as u64)
}

fn append_unit(out: &mut String, unit: u16) {
    use std::fmt::Write;
    if unit <= 127 && ((unit as u8).is_ascii_alphanumeric() || b"._-".contains(&(unit as u8))) {
        out.push(char::from(unit as u8));
    } else {
        write!(out, "~{unit:04X}").unwrap();
    }
}
pub fn segment(units: &[u16]) -> Result<String, String> {
    if units.is_empty() {
        return Err("cannot encode an empty path segment".into());
    }
    if units == [46] {
        return Ok("~002E".into());
    }
    if units == [46, 46] {
        return Ok("~002E~002E".into());
    }
    let mut out = String::new();
    for &unit in units {
        append_unit(&mut out, unit);
    }
    Ok(out)
}
pub fn project_key(units: &[u16]) -> Result<String, String> {
    if units.is_empty() {
        return Err("cannot encode an empty project path".into());
    }
    let mut out = String::new();
    let mut was_separator = false;
    for &unit in units {
        if matches!(unit, 47 | 92 | 58) {
            if !was_separator {
                out.push('-');
            }
            was_separator = true;
        } else {
            append_unit(&mut out, unit);
            was_separator = false;
        }
    }
    let slug = out.trim_start_matches('-');
    let slug = if slug.is_empty() {
        "root"
    } else {
        &slug[..slug.len().min(251)]
    };
    Ok(format!("--{slug}--"))
}

fn field<T: serde::de::DeserializeOwned>(obj: &Fields, key: &str) -> Option<T> {
    serde_json::from_str(obj.get(key)?.get()).ok()
}
fn optional<T: serde::de::DeserializeOwned>(obj: &Fields, key: &str) -> Option<Option<T>> {
    if obj.contains_key(key) {
        field(obj, key).map(Some)
    } else {
        Some(None)
    }
}
pub fn format_count(n: f64) -> Option<u64> {
    crate::session_format_json::valid_count(n).then_some(n as u64)
}
fn safe_count(obj: &Fields, key: &str) -> Option<u64> {
    format_count(field(obj, key)?)
}
fn stored_version(obj: &Fields) -> Option<u64> {
    let version = crate::wire_json::WireJson::from_raw(obj.get("version")?).ok()?;
    crate::session_format_json::version(Some(version.root()), None).ok()
}

pub(crate) fn absolute(value: &WireText) -> bool {
    let units = &value.0;
    if cfg!(windows) {
        let slash = |unit| matches!(unit, 47 | 92);
        units.first().copied().is_some_and(slash)
            || units.len() >= 3
                && units[0] < 128
                && (units[0] as u8).is_ascii_alphabetic()
                && units[1] == 58
                && slash(units[2])
    } else {
        units.first() == Some(&47)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub version: u64,
    pub stored_version: u64,
    pub id: WireText,
    pub created_at: u64,
    pub cwd: Option<WireText>,
    pub parent: Option<WireText>,
    pub seeded: bool,
    pub origin: Option<String>,
    pub delegation_depth: u64,
    pub agent_preset: Option<WireText>,
}

impl Serialize for Header {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut fields = serializer.serialize_map(None)?;
        fields.serialize_entry("version", &self.version)?;
        fields.serialize_entry("id", &self.id)?;
        fields.serialize_entry("createdAt", &self.created_at)?;
        if let Some(cwd) = &self.cwd {
            fields.serialize_entry("cwd", cwd)?;
        }
        if let Some(parent) = &self.parent {
            fields.serialize_entry("parentSession", parent)?;
        }
        fields.serialize_entry("isSeeded", &self.seeded)?;
        // The released v4 codec removes the side origin before calling v2 and
        // restores it by spreading it last. Its position is observable in JS.
        let side = self.origin.as_deref() == Some("side");
        if let Some(origin) = self.origin.as_ref().filter(|_| !side) {
            fields.serialize_entry("origin", origin)?;
        }
        fields.serialize_entry("delegationDepth", &self.delegation_depth)?;
        if let Some(preset) = &self.agent_preset {
            fields.serialize_entry("agentPreset", preset)?;
        }
        if side {
            fields.serialize_entry("origin", "side")?;
        }
        fields.end()
    }
}

pub(crate) fn sqlite_header(text: &str) -> Result<Header, String> {
    let fields: Fields = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if fields.contains_key("type") {
        return Err("unexpected field in SQLite Session header".into());
    }
    let version = stored_version(&fields).ok_or("missing or invalid session version")?;
    if version != crate::session_sql::SQLITE_SESSION_FORMAT_VERSION {
        return Err(format!("unsupported Session format v{version}"));
    }
    let allowed = [
        "version",
        "id",
        "createdAt",
        "cwd",
        "parentSession",
        "origin",
        "isSeeded",
        "delegationDepth",
        "agentPreset",
    ];
    let decode = || -> Option<Header> {
        if fields.keys().any(|k| !allowed.contains(&k.as_str())) {
            return None;
        }
        let cwd = optional::<WireText>(&fields, "cwd")?;
        if cwd.as_ref().is_some_and(|path| !absolute(path)) {
            return None;
        }
        let origin = optional::<String>(&fields, "origin")?;
        if origin
            .as_ref()
            .is_some_and(|s| !matches!(s.as_str(), "side" | "subagent"))
        {
            return None;
        }
        Some(Header {
            version,
            stored_version: version,
            id: field(&fields, "id")?,
            created_at: safe_count(&fields, "createdAt")?,
            cwd,
            parent: optional(&fields, "parentSession")?,
            origin,
            seeded: field(&fields, "isSeeded")?,
            delegation_depth: if fields.contains_key("delegationDepth") {
                safe_count(&fields, "delegationDepth")?
            } else {
                0
            },
            agent_preset: optional(&fields, "agentPreset")?,
        })
    };
    decode().ok_or_else(|| "invalid SQLite Session header".into())
}

fn entries(dir: &Path, missing_ok: bool) -> Result<Vec<fs::DirEntry>, String> {
    let read = match fs::read_dir(dir) {
        Ok(iter) => iter,
        Err(e) if missing_ok && e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    let mut found = read
        .collect::<io::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    found.sort_by_key(|e| e.file_name());
    Ok(found)
}
fn kind(entry: &fs::DirEntry) -> Result<fs::FileType, String> {
    entry.file_type().map_err(|e| e.to_string())
}

fn first_line(file: File, encoding: Encoding) -> io::Result<Option<Vec<u8>>> {
    let mut input = BufReader::new(file);
    let mut line = Vec::new();
    match encoding {
        Encoding::Plain => {
            input.read_until(b'\n', &mut line)?;
            if line.pop() != Some(b'\n') {
                return Ok(None);
            }
        }
        Encoding::Zstd => {
            let prefix = input.fill_buf()?;
            if !prefix.starts_with(&[0x28, 0xb5, 0x2f, 0xfd])
                || prefix.get(4).is_none_or(|d| d & 0x18 != 0)
            {
                return Ok(None);
            }
            let mut frame = zstd::stream::read::Decoder::with_buffer(input)?.single_frame();
            // Validate the complete first frame (including its checksum). Later
            // damaged event frames do not hide an otherwise listable session.
            if let Err(e) = frame.read_to_end(&mut line) {
                if e.raw_os_error().is_some() {
                    return Err(e);
                }
                return Ok(None);
            }
            if line.pop() != Some(b'\n') || line.contains(&b'\n') {
                return Ok(None);
            }
        }
    }
    Ok(Some(line))
}

fn selected(dir: &Path, encoding: Encoding) -> Result<Option<(u64, PathBuf)>, String> {
    let mut best = None;
    let opposite = match encoding {
        Encoding::Plain => Encoding::Zstd,
        Encoding::Zstd => Encoding::Plain,
    };
    for entry in entries(dir, false)? {
        if !kind(&entry)?.is_file() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if parse_filename(name, opposite).is_some() {
            return Err(format!(
                "JSONL storage contains the other encoding: {}",
                entry.path().display()
            ));
        }
        if let Some(version) = parse_filename(name, encoding) {
            if best.as_ref().is_none_or(|(prev, _)| version > *prev) {
                best = Some((version, entry.path()));
            }
        }
    }
    Ok(best)
}

fn read_header(
    root: &Path,
    path: &Path,
    version: u64,
    encoding: Encoding,
) -> Result<Option<Header>, String> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let Some(line) = first_line(file, encoding).map_err(|e| format!("{}: {e}", path.display()))?
    else {
        return Ok(None);
    };
    let Ok(obj) =
        serde_json::from_str::<crate::wire_json::WireJson>(&String::from_utf8_lossy(&line))
    else {
        return Ok(None);
    };
    if obj.root().member("sandboxMode").is_some() || obj.root().member("approvalPolicy").is_some() {
        return Err("session header uses retired policy baseline fields".into());
    }
    let read = crate::session_headers::read_header(&obj);
    if let Some(stored) = read.stored_version() {
        if stored != version {
            return Err(format!("session generation filename identifies v{version}, but its header identifies v{stored}"));
        }
    }
    // The list operation omits both malformed and unsupported generations.
    let Some(header) = read.into_header() else {
        return Ok(None);
    };
    let project = header
        .cwd
        .as_ref()
        .map(|v| project_key(&v.0))
        .transpose()?
        .unwrap_or_else(|| "_no-cwd".into());
    let expected = root
        .join(project)
        .join(segment(&header.id.0)?)
        .join(filename(version, encoding)?);
    if path != expected && !same_file::is_same_file(path, &expected).unwrap_or(false) {
        return Err(format!(
            "session header identifies a different storage path: {}",
            path.display()
        ));
    }
    Ok(Some(header))
}

#[derive(Clone)]
pub struct SessionStore {
    pub root: PathBuf,
    pub encoding: Encoding,
    pub cache: Option<crate::projection_cache::ProjectionCache>,
}
impl SessionStore {
    pub(crate) fn find_jsonl(&self, id: &WireText) -> Result<Option<(u64, PathBuf)>, String> {
        let encoded = segment(&id.0)?;
        let mut found = None;
        for project in entries(&self.root, true)? {
            if !kind(&project)?.is_dir() {
                continue;
            }
            let root = project.path();
            for ext in [".jsonl.zstd", ".jsonl"] {
                let old = root.join(format!("{encoded}{ext}"));
                if old.try_exists().map_err(|e| e.to_string())? {
                    return Err(format!(
                        "unsupported legacy flat Session log: {}",
                        old.display()
                    ));
                }
            }
            let dir = root.join(&encoded);
            let exists = dir.try_exists().map_err(|e| e.to_string())?;
            if !exists {
                continue;
            }
            if let Some(selected) = selected(&dir, self.encoding)? {
                if found.replace(selected).is_some() {
                    return Err("duplicate JSONL session id".into());
                }
            }
        }
        Ok(found)
    }

    pub(crate) fn has_stored_jsonl(&self, id: &WireText) -> Result<bool, String> {
        Ok(self.find_jsonl(id)?.is_some())
    }

    pub(crate) fn header_for_id(&self, id: &WireText) -> Result<Option<Header>, String> {
        let found = self.find_jsonl(id)?;
        let Some((version, path)) = found else {
            return Ok(None);
        };
        let header = read_header(&self.root, &path, version, self.encoding)?;
        if header.as_ref().is_some_and(|h| &h.id != id) {
            return Err("Session header identity mismatch".into());
        }
        Ok(header)
    }

    pub(crate) fn cached_directory(&self, header: &Header) -> Option<WireText> {
        let cache = self.cache.as_ref()?.reader()?;
        let (version, rows) = checkpoint_rows(&cache, header)?;
        if version != Some(header.version) {
            return None;
        }
        let row = rows.get(crate::drag_resource::DIRECTORY_KEY)?;
        if safe_count(row, "ver")? != crate::drag_resource::DIRECTORY_VERSION {
            return None;
        }
        let directory: WireText = field(row, "val")?;
        absolute(&directory).then_some(directory)
    }

    pub fn headers(&self) -> Result<Vec<Header>, String> {
        Ok(self.artifacts()?.into_iter().map(|(header, _)| header).collect())
    }

    fn artifacts(&self) -> Result<Vec<(Header, PathBuf)>, String> {
        Ok(self.listing()?.0)
    }

    /// The readable listed Sessions, and the selected generation path of every
    /// Session directory, readable or not (`listArtifacts`' `revisions`).
    fn listing(&self) -> Result<(Vec<(Header, PathBuf)>, Vec<PathBuf>), String> {
        let mut result = Vec::new();
        let mut generations = Vec::new();
        let mut ids = HashSet::new();
        for project in entries(&self.root, true)? {
            if !kind(&project)?.is_dir() {
                continue;
            }
            let dirs = entries(&project.path(), false)?;
            for d in &dirs {
                let name = d.file_name();
                let name = name.to_string_lossy();
                if kind(d)?.is_file() && (name.ends_with(".jsonl") || name.ends_with(".jsonl.zstd"))
                {
                    return Err(format!(
                        "unsupported legacy flat Session log: {}",
                        d.path().display()
                    ));
                }
            }
            for dir in dirs {
                if !kind(&dir)?.is_dir() {
                    continue;
                }
                let Some((v, path)) = selected(&dir.path(), self.encoding)? else {
                    continue;
                };
                generations.push(path.clone());
                if let Some(header) = read_header(&self.root, &path, v, self.encoding)? {
                    if !ids.insert(header.id.0.clone()) {
                        return Err(format!("duplicate JSONL session id in {}", path.display()));
                    }
                    result.push((header, path));
                }
            }
        }
        Ok((result, generations))
    }
}

pub trait SessionReader: Send + Sync {
    fn workspace_file_session(&self, id: &WireText, directory_projection: bool)
        -> Result<Option<(Header, Option<WireText>)>, String>;
    fn headers(&self) -> Result<Vec<Header>, String>;
    /// `SessionPersistence.list()` with revisions: every stored Session,
    /// including a create not materialized yet, with an opaque token that
    /// changes whenever its durable log changes. `None` where the backend
    /// keeps no revision (readers then compare content).
    fn revisions(&self) -> Result<Vec<(Header, Option<String>)>, String> {
        Ok(self.headers()?.into_iter().map(|header| (header, None)).collect())
    }
    fn read_history(&self, header: &Header) -> Result<crate::session_history::Snapshot, String>;
    fn open_jsonl_session(
        &self,
        _header: &Header,
    ) -> Result<Option<(JsonlSessionWriter, crate::session_history::Snapshot)>, String> {
        Ok(None)
    }

    fn create_jsonl_session(
        &self,
        _header: &Header,
        _inherited_count: Option<u64>,
    ) -> Result<Option<JsonlSessionWriter>, String> {
        Ok(None)
    }

    fn fork_jsonl_session(
        &self,
        _header: &Header,
        _inherited_count: Option<u64>,
        _source: crate::sqlite_sessions::ForkSource<'_>,
    ) -> Result<Option<(JsonlSessionWriter, crate::session_history::Snapshot)>, String> {
        Ok(None)
    }
    fn open_sqlite_session(
        &self,
        _header: &Header,
    ) -> Result<Option<crate::sqlite_sessions::SqliteSessionWriter>, String> {
        Ok(None)
    }

    fn create_sqlite_session(
        &self,
        _header: &Header,
        _inherited_count: Option<u64>,
    ) -> Result<Option<crate::sqlite_sessions::PendingSqliteSession>, String> {
        Ok(None)
    }

    fn fork_sqlite_session(
        &self,
        _header: &Header,
        _inherited_count: Option<u64>,
        _source: crate::sqlite_sessions::ForkSource<'_>,
    ) -> Result<Option<crate::sqlite_sessions::SqliteSessionWriter>, String> {
        Ok(None)
    }

    /// Bind the job journal to a materialized writable Session, when this store supports it.
    fn open_job_journal(
        &self,
        _id: &WireText,
    ) -> Result<Option<std::sync::Arc<dyn crate::local_jobs::SessionJobJournal>>, String> {
        Ok(None)
    }
    fn summarize(&self, headers: Vec<Header>) -> Vec<Summary>;
}

/// The original's stat-derived JSONL revision (`fileRevision`:
/// `dev:ino:size:mtimeNs:ctimeNs`): file metadata, not a checksum, so a log
/// replaced by a new file with the same bytes still moves it. `None` when
/// the file is gone.
fn file_revision(path: &Path) -> Result<Option<String>, String> {
    file_identity(path)
        .map(|identity| identity.map(|(revision, _)| revision))
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// One stat snapshot of a JSONL log (the original's `JsonlPhysicalIdentity`):
/// its `fileRevision` token and its size, both from the same metadata read.
/// `None` when the file is gone. On Windows the five fields are Node's
/// there, read from one open handle: volume serial number, file index,
/// size, last-write and change time (in Unix ns).
pub(crate) fn file_identity(path: &Path) -> io::Result<Option<(String, u64)>> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let metadata = match fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let ns = |seconds: i64, nanos: i64| i128::from(seconds) * 1_000_000_000 + i128::from(nanos);
        let revision = format!(
            "{}:{}:{}:{}:{}",
            metadata.dev(),
            metadata.ino(),
            metadata.size(),
            ns(metadata.mtime(), metadata.mtime_nsec()),
            ns(metadata.ctime(), metadata.ctime_nsec()),
        );
        Ok(Some((revision, metadata.len())))
    }
    #[cfg(windows)]
    {
        Ok(crate::file_version::FileVersion::at(path)?.map(|version| {
            (String::from_utf16_lossy(&version.wire_version().0), version.size)
        }))
    }
}

impl SessionReader for SessionStore {
    /// `JsonlSessionPersistence.list` revisions: each listed log's file
    /// revision; a log stored in an older format also carries the digest of
    /// the whole listed corpus (`corpusDigest`), since its migration reads
    /// beyond its own file.
    fn revisions(&self) -> Result<Vec<(Header, Option<String>)>, String> {
        use sha2::{Digest, Sha256};
        let (artifacts, generations) = self.listing()?;
        let mut listed = Vec::new();
        for (header, path) in artifacts {
            let revision = file_revision(&path)?;
            listed.push((header, path, revision));
        }
        let corpus = match listed.iter().any(|(header, ..)| header.stored_version < CURRENT) {
            // Every generation path counts, including one whose header is
            // unreadable (not listed) and one that vanished (`missing`).
            true => Some({
                let mut entries = Vec::new();
                for path in &generations {
                    let revision = file_revision(path)?.unwrap_or_else(|| "missing".to_owned());
                    entries.push((path.to_string_lossy().into_owned(), revision));
                }
                entries
            }),
            false => None,
        };
        let corpus = corpus.map(|mut entries| {
            entries.sort();
            let mut hash = Sha256::new();
            for entry in &entries {
                hash.update(serde_json::to_string(entry).unwrap_or_default().as_bytes());
            }
            hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect::<String>()
        });
        Ok(listed
            .into_iter()
            .map(|(header, _, revision)| {
                let revision = match (&corpus, header.stored_version < CURRENT) {
                    (Some(corpus), true) => revision.map(|revision| format!("{revision}:{corpus}")),
                    _ => revision,
                };
                (header, revision)
            })
            .collect())
    }

    fn workspace_file_session(
        &self,
        id: &WireText,
        directory_projection: bool,
    ) -> Result<Option<(Header, Option<WireText>)>, String> {
        Ok(self.header_for_id(id)?.map(|header| {
            let directory = directory_projection
                .then(|| self.cached_directory(&header))
                .flatten();
            (header, directory)
        }))
    }
    fn headers(&self) -> Result<Vec<Header>, String> {
        Self::headers(self)
    }
    fn read_history(&self, header: &Header) -> Result<crate::session_history::Snapshot, String> {
        Self::read_history(self, header)
    }
    fn open_jsonl_session(
        &self,
        header: &Header,
    ) -> Result<Option<(JsonlSessionWriter, crate::session_history::Snapshot)>, String> {
        self.open_jsonl_writer(header).map(Some)
    }
    fn create_jsonl_session(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
    ) -> Result<Option<JsonlSessionWriter>, String> {
        if inherited_count.is_some() {
            return Err("JSONL fork materialization is unavailable".into());
        }
        self.create_jsonl_writer(header).map(Some)
    }

    fn fork_jsonl_session(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
        source: crate::sqlite_sessions::ForkSource<'_>,
    ) -> Result<Option<(JsonlSessionWriter, crate::session_history::Snapshot)>, String> {
        self.fork_jsonl_writer(header, inherited_count, source).map(Some)
    }
    fn summarize(&self, headers: Vec<Header>) -> Vec<Summary> {
        Self::summarize(self, headers)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub session_id: WireText,
    pub updated_at: f64,
    pub agent_available: bool,
    pub running: bool,
    pub format_status: &'static str,
    pub blank: bool,
    pub cwd: WireText,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_session_id: Option<WireText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projections: Option<Hints>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hints {
    kind: &'static str,
    as_of_seq: i64,
    values: indexmap::IndexMap<&'static str, Box<RawValue>>,
}

fn checkpoint_rows(cache: &crate::projection_cache::Reader<'_>, header: &Header) -> Option<(Option<u64>, HashMap<String, Fields>)> {
    let record = cache.record(&header.id)?;
    let identity: Fields = field(&record, "identity")?;
    if safe_count(&identity, "createdAt")? != header.created_at
        || optional::<WireText>(&identity, "cwd")? != header.cwd
        || optional::<bool>(&identity, "isSeeded")?.unwrap_or(false) != header.seeded
    {
        return None;
    }
    let version = if identity.contains_key("formatVersion") {
        Some(safe_count(&identity, "formatVersion")?)
    } else {
        None
    };
    if version.is_some_and(|v| v > header.version) {
        return None;
    }
    if identity.contains_key("inheritedEventCount") {
        safe_count(&identity, "inheritedEventCount")?;
    }
    let rows: HashMap<String, Fields> = field(&record, "rows")?;
    // The storage domain validates every row envelope. An incompatible unit
    // state, in contrast, is skipped by the projection registry independently.
    for row in rows.values() {
        safe_count(row, "ver")?;
        let seq: f64 = field(row, "seq")?;
        if seq != -1.0 && format_count(seq).is_none() {
            return None;
        }
        row.get("val")?;
    }
    Some((version, rows))
}
fn checkpoint(cache: &crate::projection_cache::Reader<'_>, header: &Header) -> Option<Hints> {
    let (version, rows) = checkpoint_rows(cache, header)?;
    let mut values = indexmap::IndexMap::new();
    let mut watermark = i64::MAX;
    for unit in cache.units {
        let key = unit.key;
        let Some(row) = rows.get(key) else { continue };
        if safe_count(row, "ver")? != unit.version
            || (version != Some(header.version) && key != "title")
        {
            continue;
        }
        let seq = field::<f64>(row, "seq")? as i64;
        let Some(accepted) = unit.read(row.get("val")?) else {
            continue;
        };
        watermark = watermark.min(seq);
        values.insert(key, accepted);
    }
    (!values.is_empty()).then_some(Hints {
        kind: "cached",
        as_of_seq: watermark,
        values,
    })
}
impl SessionStore {
    pub fn summarize(&self, headers: Vec<Header>) -> Vec<Summary> {
        let cache = self.cache.as_ref().and_then(|cache| cache.reader());
        let mut result = Vec::new();
        for header in headers {
            if header.cwd.is_none() {
                continue;
            }
            let projections = cache.as_ref().and_then(|p| checkpoint(p, &header));
            let meta: Option<Metadata> = projections
                .as_ref()
                .and_then(|p| p.values.get("sessionListMetadata"))
                .and_then(|v| serde_json::from_str(v.get()).ok());
            result.push(Summary {
                updated_at: (header.created_at as f64).max(
                    meta.as_ref()
                        .and_then(|m| m.f_lastPromptAt.map(|n| n.get()))
                        .unwrap_or(0.0),
                ),
                blank: meta.is_some_and(|m| m.f_blank),
                agent_available: false,
                running: false,
                session_id: header.id,
                format_status: if header.stored_version == CURRENT {
                    "current"
                } else {
                    "migration-required"
                },
                cwd: header.cwd.unwrap(),
                parent_session_id: header.parent,
                origin: header.origin,
                projections,
            });
        }
        result.sort_by(|a, b| b.updated_at.total_cmp(&a.updated_at));
        result
    }
}

impl SessionStore {
    pub fn read_history(
        &self,
        listed: &Header,
    ) -> Result<crate::session_history::Snapshot, String> {
        let missing =
            || crate::error_classes::session_sites::missing_jsonl(&listed.id).message_string();
        let cwd = listed.cwd.as_ref().ok_or_else(missing)?;
        let dir = crate::session_artifacts::session_dir(&self.root, Some(&cwd.0), &listed.id.0)?;
        let (version, path) = selected(&dir, self.encoding)?.ok_or_else(missing)?;
        if matches!(version, 0..=3) {
            return self.prepare_migration(listed, &path).map(|prepared| prepared.snapshot);
        }
        if version != CURRENT {
            return Err(format!(
                "Session format v{version} requires migration to v{CURRENT}"
            ));
        }
        let bytes = stable_read(&path)?;
        let (plain, committed) = match self.encoding {
            Encoding::Plain => (bytes, None),
            Encoding::Zstd => {
                let (out, cut) = crate::zstd_frames::records(&bytes)?;
                (out, Some(cut))
            }
        };
        let end = plain
            .iter()
            .position(|&b| b == b'\n')
            .ok_or("incomplete Session header")?;
        let obj = serde_json::from_str(&String::from_utf8_lossy(&plain[..end]))
            .map_err(|e| e.to_string())?;
        if crate::session_headers::read_header(&obj).into_header().as_ref()
            != Some(&jsonl_migration::current_header(listed))
        {
            return Err("Session header changed during open".into());
        }
        crate::session_history::restore(&plain, end + 1, committed, listed.seeded)
    }
}
fn stable_read(path: &Path) -> Result<Vec<u8>, String> {
    for attempt in 0..2 {
        let mut file = File::open(path).map_err(|e| e.to_string())?;
        let before = file.metadata().map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        (&mut file)
            .take(before.len())
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        let after = file.metadata().map_err(|e| e.to_string())?;
        let opened = same_file::Handle::from_file(file).map_err(|e| e.to_string())?;
        let current = same_file::Handle::from_path(path).map_err(|e| e.to_string())?;
        if opened == current
            && bytes.len() as u64 == before.len()
            && (after.len() == before.len() && before.modified().ok() == after.modified().ok()
                || attempt == 1 && after.len() > before.len())
        {
            return Ok(bytes);
        }
    }
    Err("Session file changed during read".into())
}
