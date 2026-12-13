//! Prepare historical logs without writes and publish verified V4 logs under the session lease.
use super::{
    filename,
    jsonl_write::{encode, physical_event, physical_header},
    stable_read, Encoding, Header, SessionStore, CURRENT,
};
use crate::{
    session_generation::{
        convert_v2_rows, convert_v3_rows, restore_v4_log, HistoricalChild, HistoricalLog,
    },
    session_history::{restore_with_cursor, Snapshot},
    sqlite_sessions::publish_new,
    wire::WireText,
    zstd_frames::records_with_cut,
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};

pub(super) fn current_header(header: &Header) -> Header {
    Header {
        stored_version: CURRENT,
        ..header.clone()
    }
}

struct Witness {
    path: PathBuf,
    identity: same_file::Handle,
    stamp: (u64, Option<SystemTime>),
    digest: [u8; 32],
}

impl Witness {
    fn read(path: &Path) -> Result<(Vec<u8>, Self), String> {
        let identity = same_file::Handle::from_path(path).map_err(|error| error.to_string())?;
        let stamp = Self::stamp(path)?;
        let bytes = stable_read(path)?;
        if stamp.0 != bytes.len() as u64
            || Self::stamp(path)? != stamp
            || same_file::Handle::from_path(path).map_err(|error| error.to_string())? != identity
        {
            return Err(format!(
                "Session source changed during migration read: {}",
                path.display()
            ));
        }
        let witness = Self {
            path: path.to_path_buf(),
            identity,
            stamp,
            digest: Sha256::digest(&bytes).into(),
        };
        Ok((bytes, witness))
    }

    fn stamp(path: &Path) -> Result<(u64, Option<SystemTime>), String> {
        let meta = fs::symlink_metadata(path).map_err(|error| error.to_string())?;
        if !meta.is_file() {
            return Err(format!(
                "Expected a regular Session file: {}",
                path.display()
            ));
        }
        Ok((meta.len(), meta.modified().ok()))
    }

    fn check(&self) -> Result<(), String> {
        let (_, current) = Self::read(&self.path)?;
        if current.identity != self.identity
            || current.stamp != self.stamp
            || current.digest != self.digest
        {
            return Err(format!(
                "Session source changed after migration read: {}",
                self.path.display()
            ));
        }
        Ok(())
    }
}

pub(super) struct PreparedMigration {
    source: Witness,
    children: Vec<Witness>,
    current: Header,
    pub(super) snapshot: Snapshot,
}

struct Decoded {
    plain: Vec<u8>,
    start: usize,
    committed: Option<usize>,
    torn: bool,
}

fn decode_current(bytes: Vec<u8>, encoding: Encoding, expected: &Header) -> Result<Decoded, String> {
    let (plain, committed, torn) = match encoding {
        Encoding::Plain => (bytes, None, false),
        Encoding::Zstd => {
            let (plain, committed, torn) = records_with_cut(&bytes)?;
            (plain, Some(committed), torn.is_some())
        }
    };
    let end = plain
        .iter()
        .position(|&byte| byte == b'\n')
        .ok_or("Incomplete Session header")?;
    let row: crate::wire_json::WireJson =
        serde_json::from_str(&String::from_utf8_lossy(&plain[..end]))
            .map_err(|error| error.to_string())?;
    if crate::session_headers::read_header(&row)
        .into_header()
        .as_ref()
        != Some(expected)
    {
        return Err("Session header changed during migration".into());
    }
    Ok(Decoded {
        plain,
        start: end + 1,
        committed,
        torn,
    })
}

impl SessionStore {
    fn historical_children(&self, parent: &WireText) -> Result<Vec<(Header, PathBuf)>, String> {
        let mut artifacts = self.artifacts()?;
        artifacts.retain(|(header, _)| {
            header.origin.as_deref() == Some("subagent") && header.parent.as_ref() == Some(parent)
        });
        artifacts.sort_by(|(_, left), (_, right)| left.cmp(right));
        Ok(artifacts)
    }

    pub(super) fn prepare_migration(
        &self,
        listed: &Header,
        path: &Path,
    ) -> Result<PreparedMigration, String> {
        if !matches!(listed.stored_version, 0..=3) {
            return Err("Expected a listed V0–V3 Session for migration".into());
        }
        let (bytes, source) = Witness::read(path)?;
        let log = HistoricalLog::read(&bytes, self.encoding, listed)?;
        drop(bytes);
        let (events, source_cut) = log.events(listed)?;
        let (events, source_cut) = if listed.stored_version <= 2 {
            let v2_header = Header {
                stored_version: 2,
                ..listed.clone()
            };
            convert_v2_rows(&v2_header, source_cut, &events)?
        } else {
            (events, source_cut)
        };
        let v3_header = Header {
            stored_version: 3,
            ..listed.clone()
        };
        let mut facts = Vec::new();
        let mut children = Vec::new();
        for (header, path) in self.historical_children(&listed.id)? {
            if !matches!(header.stored_version, 0..=CURRENT) {
                return Err(format!(
                    "Historical child v{} requires its released decoder: {}",
                    header.stored_version,
                    path.display()
                ));
            }
            let (bytes, witness) = Witness::read(&path)?;
            // Header mismatches indicate a changed source. Only child-local
            // body/descriptor failures produce an unknown catalog fact.
            let listed_header =
                super::read_header(&self.root, &path, header.stored_version, self.encoding)?;
            if listed_header.as_ref() != Some(&header) {
                return Err(format!("Child Session header changed: {}", path.display()));
            }
            let display = path.to_string_lossy();
            let fact = if header.stored_version < CURRENT {
                HistoricalLog::read(&bytes, self.encoding, &header)
                    .and_then(|log| log.child(&header, &display))
            } else {
                decode_current(bytes, self.encoding, &header).and_then(|log| {
                    let (snapshot, _) = restore_with_cursor(&log.plain, log.start, log.committed, header.seeded)?;
                    let events = snapshot.stored_prefix(snapshot.event_count())?;
                    let cut = snapshot.inherited_count();
                    restore_v4_log(&header, cut, &events)?;
                    HistoricalChild::collect(&header, cut, &events, Some(&display))
                })
            }.or_else(|_| HistoricalChild::unavailable(&header, &display))?;
            facts.push(fact);
            children.push(witness);
        }
        let converted = convert_v3_rows(&v3_header, Some(source_cut), &events, &facts)?;
        let current = current_header(listed);
        let snapshot =
            restore_v4_log(&current, converted.inherited_event_count, &converted.events)?;
        Ok(PreparedMigration {
            source,
            children,
            current,
            snapshot,
        })
    }
}

impl PreparedMigration {
    pub(super) fn publish(self, store: &SessionStore) -> Result<PathBuf, String> {
        let directory = self
            .source
            .path
            .parent()
            .ok_or("Session source has no directory")?;
        let target = directory.join(filename(CURRENT, store.encoding)?);
        let mut temp = tempfile::Builder::new()
            .prefix("session.migration.")
            .suffix(".tmp")
            .tempfile_in(directory)
            .map_err(|error| error.to_string())?;
        let mut header = serde_json::to_vec(&physical_header(&self.current))
            .map_err(|error| error.to_string())?;
        header.push(b'\n');
        temp.write_all(&encode(header, store.encoding)?)
            .map_err(|error| error.to_string())?;
        let events = self.snapshot.stored_prefix(self.snapshot.event_count())?;
        match store.encoding {
            Encoding::Plain => {
                write_rows(BufWriter::new(temp.as_file_mut()), &events)?;
            }
            Encoding::Zstd if !events.is_empty() => {
                let buf = BufWriter::new(temp.as_file_mut());
                let encoder =
                    zstd::stream::write::Encoder::new(buf, 0).map_err(|error| error.to_string())?;
                let encoder = write_rows(encoder, &events)?;
                encoder
                    .finish()
                    .map_err(|error| error.to_string())?
                    .flush()
                    .map_err(|error| error.to_string())?;
            }
            Encoding::Zstd => {}
        }
        temp.as_file()
            .sync_all()
            .map_err(|error| error.to_string())?;
        let staged = temp.into_temp_path();
        let (bytes, written) = Witness::read(staged.as_ref())?;
        self.verify(bytes, store.encoding, &events)?;
        if store
            .historical_children(&self.current.id)?
            .iter()
            .map(|(_, path)| path)
            .ne(self.children.iter().map(|child| &child.path))
        {
            return Err("Session child membership changed during migration".into());
        }
        for child in &self.children {
            child.check()?;
        }
        self.source.check()?;
        written.check()?;
        // Close the staged identity handle before the write-through move on Windows.
        let digest = written.digest;
        drop(written);
        match publish_new(staged.as_ref(), &target) {
            Ok(()) => {
                #[cfg(not(windows))]
                fs::File::open(directory)
                    .and_then(|file| file.sync_all())
                    .map_err(|error| {
                        format!("Published V4 Session but could not sync its directory: {error}")
                    })?;
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                let (bytes, winner) = Witness::read(&target)?;
                if winner.digest != digest {
                    return Err("Conflicting V4 Session already exists".into());
                }
                self.verify(bytes, store.encoding, &events)?;
            }
            Err(error) => return Err(error.to_string()),
        }
        Ok(target)
    }

    fn verify(&self, bytes: Vec<u8>, encoding: Encoding, events: &[String]) -> Result<(), String> {
        let log = decode_current(bytes, encoding, &self.current)?;
        let (snapshot, good) =
            restore_with_cursor(&log.plain, log.start, log.committed, self.current.seeded)?;
        if log.torn
            || good != log.plain.len()
            || snapshot.inherited_count() != self.snapshot.inherited_count()
            || snapshot.stored_prefix(snapshot.event_count())? != events
        {
            return Err("Staged Session generation differs from the verified V4 log".into());
        }
        Ok(())
    }
}

fn write_rows<W: Write>(mut out: W, events: &[String]) -> Result<W, String> {
    for (seq, event) in events.iter().enumerate() {
        out.write_all(&physical_event(event, seq)?)
            .map_err(|error| error.to_string())?;
    }
    out.flush().map_err(|error| error.to_string())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{session_artifacts::session_dir, workspaces::path_units};
    use serde_json::json;

    #[test]
    #[cfg_attr(not(windows), ignore = "Generation publication is verified on Windows")]
    fn normalizes_v0_rows_before_verified_v4_publication() {
        let root = tempfile::tempdir().unwrap();
        let store = SessionStore {
            root: root.path().join("sessions"),
            encoding: Encoding::Plain,
            cache: None,
        };
        let cwd = WireText(path_units(root.path()).unwrap());
        let id = WireText::from("v0");
        let dir = session_dir(&store.root, Some(&cwd.0), &id.0).unwrap();
        fs::create_dir_all(&dir).unwrap();
        let rows = [
            json!({"type":"session","version":0,"id":"v0","createdAt":0,"cwd":cwd,"delegationDepth":0}),
            json!({"type":"turn/start","seq":0,"time":0,"data":{"turn":1,"trigger":{"kind":"message"}}}),
            json!({"type":"step/start","seq":1,"time":1,"data":{"turn":1,"step":1}}),
            json!({"type":"steering/message","seq":2,"time":2,"surfaceOp":"append","data":{
                "turn":1,"content":[{"type":"text","text":"Hi"}],"source":{"kind":"user"}
            }}),
            json!({"type":"request/header","seq":3,"time":3,"data":{
                "header":{"config":{"provider":"mock","model":"mock"},"messagePrefix":[],"system":"Example"},
                "reason":"initial"
            }}),
            json!({"type":"step/end","seq":4,"time":4,"data":{"turn":1,"step":1}}),
            json!({"type":"turn/end","seq":5,"time":5,"data":{"turn":1,"reason":{"kind":"disposed"}}}),
        ];
        let source = dir.join(filename(0, store.encoding).unwrap());
        let bytes: String = rows.iter().map(|row| format!("{row}\n")).collect();
        fs::write(&source, &bytes).unwrap();
        let header = store.header_for_id(&id).unwrap().unwrap();
        let (writer, snapshot) = store.open_jsonl_writer(&header).unwrap();
        let logical = snapshot.stored_prefix(snapshot.event_count()).unwrap();
        let logical: Vec<serde_json::Value> = logical
            .iter()
            .map(|row| serde_json::from_str(row).unwrap())
            .collect();
        assert_eq!(logical[3]["data"]["id"], "legacy-message:v0:2");
        assert_eq!(
            logical[4]["data"]["message"]["content"][0]["text"],
            "Example"
        );
        assert!(logical[5]["data"]["header"].get("messagePrefix").is_none());
        assert_eq!(
            logical.last().unwrap()["data"]["reason"],
            json!({"kind":"aborted","reason":{"kind":"disposed"}})
        );
        drop(writer);
        assert_eq!(
            store.header_for_id(&id).unwrap().unwrap().stored_version,
            CURRENT
        );
        assert_eq!(fs::read_to_string(&source).unwrap(), bytes);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Generation publication is verified on Windows")]
    fn reads_v3_passively_and_publishes_on_the_first_write_open() {
        for encoding in [Encoding::Plain, Encoding::Zstd] {
            let root = tempfile::tempdir().unwrap();
            let store = SessionStore {
                root: root.path().join("sessions"),
                encoding,
                cache: None,
            };
            let cwd = WireText(path_units(root.path()).unwrap());
            let header = Header {
                version: 4,
                stored_version: 3,
                id: WireText::from("parent"),
                created_at: 1,
                cwd: Some(cwd.clone()),
                parent: None,
                seeded: false,
                origin: None,
                delegation_depth: 0,
                agent_preset: None,
            };
            let dir = session_dir(&store.root, Some(&cwd.0), &header.id.0).unwrap();
            fs::create_dir_all(&dir).unwrap();
            let historical = Header {
                version: 3,
                ..header.clone()
            };
            let mut head = serde_json::to_vec(&physical_header(&historical)).unwrap();
            head.push(b'\n');
            let title = |seq| {
                json!({"type":"session/title","seq":seq,"time":2,"data":{
                    "title":"Example","messageSeqs":[],"source":{"kind":"user"}
                }})
                .to_string()
            };
            let mut physical = encode(head, encoding).unwrap();
            physical.extend_from_slice(
                &encode(physical_event(&title(0), 0).unwrap(), encoding).unwrap(),
            );
            let old = dir.join(filename(3, encoding).unwrap());
            let current = dir.join(filename(CURRENT, encoding).unwrap());
            fs::write(&old, &physical).unwrap();
            assert_eq!(store.read_history(&header).unwrap().event_count(), 1);
            assert!(!current.exists());
            let (writer, resumed) = store.open_jsonl_writer(&header).unwrap();
            assert_eq!(resumed.event_count(), 1);
            assert!(current.is_file());
            assert_eq!(fs::read(old).unwrap(), physical);
            writer.append_batch(&[title(1)]).unwrap();
            assert_eq!(store.read_history(&header).unwrap().event_count(), 2);
        }
    }
}
