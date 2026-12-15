//! Current-generation JSONL Session creation, leased appends and torn-tail repair.
use super::{
    entries, filename, kind, selected, stable_read, Encoding, Header, SessionStore, CURRENT,
};
use crate::{
    session_artifacts::session_dir,
    session_history::{logical_sources, restore_with_cursor, Fields, Replay, Snapshot},
    session_lease::SessionWriteLease,
    sqlite_sessions::{durable_directory, publish_new, ForkSource},
    zstd_frames::{compress_frame, records_with_cut},
};
use serde::Serialize;
use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

struct State {
    next: usize,
    materialized: bool,
    truncate_to: Option<u64>,
    recovered: Vec<u8>,
    fatal: Option<String>,
}

pub struct JsonlSessionWriter {
    header: Header,
    path: PathBuf,
    encoding: Encoding,
    lease: SessionWriteLease,
    state: Mutex<State>,
}

#[derive(Serialize)]
pub(super) struct PhysicalHeader<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(flatten)]
    metadata: &'a Header,
}

pub(super) fn physical_header(header: &Header) -> PhysicalHeader<'_> {
    PhysicalHeader {
        kind: "session",
        metadata: header,
    }
}

#[derive(Serialize)]
#[serde(untagged)]
enum SequenceSpan {
    One(usize),
    Range([usize; 2]),
}

fn sequence_spans(sequences: Vec<usize>) -> Vec<SequenceSpan> {
    if sequences.windows(2).any(|pair| pair[0] >= pair[1]) {
        return sequences.into_iter().map(SequenceSpan::One).collect();
    }
    let mut spans = Vec::new();
    let mut sequences = sequences.into_iter().peekable();
    while let Some(start) = sequences.next() {
        let mut end = start;
        while sequences.next_if_eq(&(end + 1)).is_some() {
            end += 1;
        }
        if end - start >= 2 {
            spans.push(SequenceSpan::Range([start, end]));
        } else {
            spans.push(SequenceSpan::One(start));
            if end != start {
                spans.push(SequenceSpan::One(end));
            }
        }
    }
    spans
}

pub(super) fn physical_event(event: &str, expected: usize) -> Result<Vec<u8>, String> {
    let mut row: Fields = serde_json::from_str(event).map_err(|error| error.to_string())?;
    let seq = row
        .get("seq")
        .and_then(|value| serde_json::from_str::<f64>(value.get()).ok())
        .and_then(crate::session_files::format_count);
    if seq != Some(expected as u64) || event.as_bytes().contains(&b'\n') {
        return Err(format!(
            "Expected contiguous JSONL event sequence {expected}"
        ));
    }
    let known = row.get("type")
        .and_then(|raw| serde_json::from_str::<crate::wire::WireText>(raw.get()).ok())
        .is_some_and(|tag| crate::session_history::is_known_event_type(&tag));
    if let Some(raw) = row.get_mut("sourceEventSeqs").filter(|_| known) {
        let spans = sequence_spans(logical_sources(raw, expected)?);
        *raw = serde_json::value::to_raw_value(&spans).map_err(|error| error.to_string())?;
    }
    let mut line = serde_json::to_vec(&row).map_err(|error| error.to_string())?;
    line.push(b'\n');
    Ok(line)
}

pub(super) fn encode(plain: Vec<u8>, encoding: Encoding) -> Result<Vec<u8>, String> {
    match encoding {
        Encoding::Plain => Ok(plain),
        Encoding::Zstd => compress_frame(&plain).map_err(failure),
    }
}

fn failure(error: io::Error) -> String {
    error.to_string()
}

fn resize(path: &Path, bytes: u64) -> io::Result<()> {
    let file = OpenOptions::new().write(true).open(path)?;
    file.set_len(bytes)?;
    file.sync_all()
}

impl SessionStore {
    fn check_write_encoding(&self) -> Result<(), String> {
        for project in entries(&self.root, true)? {
            if kind(&project)?.is_dir() {
                for directory in entries(&project.path(), false)? {
                    if kind(&directory)?.is_dir() {
                        selected(&directory.path(), self.encoding)?;
                    }
                }
            }
        }
        Ok(())
    }

    pub(crate) fn open_jsonl_writer(
        &self,
        header: &Header,
    ) -> Result<(JsonlSessionWriter, Snapshot), String> {
        self.check_write_encoding()?;
        let (version, path) = self
            .find_jsonl(&header.id)?
            .ok_or("The JSONL Session does not exist")?;
        if !matches!(version, 0..=CURRENT) {
            return Err(format!("Session format v{version} requires migration to v{CURRENT}"));
        }
        let directory = path.parent().ok_or("JSONL Session path has no parent")?;
        let lease =
            SessionWriteLease::acquire(directory, &header.id).map_err(|error| error.to_string())?;
        let (version, mut path) = self
            .find_jsonl(&header.id)?
            .ok_or("The JSONL Session disappeared during open")?;
        if path.parent() != Some(directory) {
            return Err("The JSONL Session directory changed during open".into());
        }
        if matches!(version, 0..=3) {
            path = self.prepare_migration(header, &path)?.publish(self)?;
        } else if version != CURRENT {
            return Err("The JSONL Session generation changed during open".into());
        }
        let header = super::jsonl_migration::current_header(header);
        let bytes = stable_read(&path)?;
        let physical_len = bytes.len();
        let (plain, committed, physical_cut) = match self.encoding {
            Encoding::Plain => (bytes, None, None),
            Encoding::Zstd => {
                let (plain, committed, cut) = records_with_cut(&bytes)?;
                (plain, Some(committed), cut)
            }
        };
        let end = plain
            .iter()
            .position(|&byte| byte == b'\n')
            .ok_or("Incomplete Session header")?;
        let header_json = serde_json::from_str(&String::from_utf8_lossy(&plain[..end]))
            .map_err(|error| error.to_string())?;
        if crate::session_headers::read_header(&header_json)
            .into_header()
            .as_ref()
            != Some(&header)
        {
            return Err("Session header changed during write open".into());
        }
        let (snapshot, good) = restore_with_cursor(&plain, end + 1, committed, header.seeded)?;
        let (truncate_to, recovered) = match self.encoding {
            Encoding::Plain => ((good < physical_len).then_some(good as u64), Vec::new()),
            Encoding::Zstd => {
                let committed = committed.expect("compressed log has a committed prefix");
                (
                    physical_cut.map(|cut| cut as u64),
                    plain[committed..good].to_vec(),
                )
            }
        };
        let next = snapshot.event_count();
        let writer = JsonlSessionWriter {
            header,
            path,
            encoding: self.encoding,
            lease,
            state: Mutex::new(State {
                next,
                materialized: true,
                truncate_to,
                recovered,
                fatal: None,
            }),
        };
        Ok((writer, snapshot))
    }

    pub(crate) fn create_jsonl_writer(
        &self,
        header: &Header,
    ) -> Result<JsonlSessionWriter, String> {
        if header.seeded {
            return Err("Expected an ordinary current-generation JSONL header".into());
        }
        self.lease_new_jsonl_writer(header)
    }

    pub(crate) fn fork_jsonl_writer(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
        source: ForkSource<'_>,
    ) -> Result<(JsonlSessionWriter, Snapshot), String> {
        let inherited_count = inherited_count
            .filter(|_| header.seeded)
            .ok_or("Expected a seeded JSONL fork with an inherited event count")?;
        let end = usize::try_from(source.end_seq).map_err(|error| error.to_string())?;
        if source.end_seq > inherited_count
            || end > source.events.len()
            || source.session_id == &header.id
        {
            return Err("Invalid JSONL fork boundary".into());
        }
        let mut seed = if end == 0 {
            Vec::new()
        } else {
            let parent = self
                .header_for_id(source.session_id)?
                .ok_or("The JSONL fork source does not exist")?;
            self.read_history(&parent)?.stored_prefix(end)?
        };
        seed.extend_from_slice(&source.events[end..]);
        let mut replay = Replay::default();
        for row in &seed {
            replay.logical(serde_json::from_str(row).map_err(|error| error.to_string())?)?;
        }
        let history = replay.finish_sqlite(true, inherited_count, seed.len() as u64)?;
        let writer = self.lease_new_jsonl_writer(header)?;
        writer.append_batch(&seed)?;
        Ok((writer, history))
    }

    fn lease_new_jsonl_writer(&self, header: &Header) -> Result<JsonlSessionWriter, String> {
        if header.version != CURRENT || header.stored_version != CURRENT {
            return Err("Expected a current-generation JSONL header".into());
        }
        let json =
            serde_json::to_string(&physical_header(header)).map_err(|error| error.to_string())?;
        let json = serde_json::from_str(&json).map_err(|error| error.to_string())?;
        if crate::session_headers::read_header(&json)
            .into_header()
            .as_ref()
            != Some(header)
        {
            return Err("Invalid JSONL Session header".into());
        }
        self.check_write_encoding()?;
        let cwd = header
            .cwd
            .as_ref()
            .ok_or("Missing JSONL Session working directory")?;
        let directory = session_dir(&self.root, Some(&cwd.0), &header.id.0)?;
        durable_directory(&directory).map_err(failure)?;
        let lease = SessionWriteLease::acquire(&directory, &header.id)
            .map_err(|error| error.to_string())?;
        if self.find_jsonl(&header.id)?.is_some() {
            return Err("A JSONL log already exists for this Session".into());
        }
        Ok(JsonlSessionWriter {
            header: header.clone(),
            path: directory.join(filename(CURRENT, self.encoding)?),
            encoding: self.encoding,
            lease,
            state: Mutex::new(State {
                next: 0,
                materialized: false,
                truncate_to: None,
                recovered: Vec::new(),
                fatal: None,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{wire::WireText, workspaces::path_units};
    use serde_json::json;
    use std::sync::Arc;

    fn title(seq: usize) -> String {
        json!({
            "type":"session/title","seq":seq,"time":seq + 1,
            "data":{"title":format!("Title {seq}"),"messageSeqs":[],"source":{"kind":"user"}},
        })
        .to_string()
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "JSONL forks are verified on Windows")]
    async fn fork_copies_the_durable_prefix_and_reopens_at_the_seed_boundary() {
        use crate::{sqlite_sessions::LiveSqliteSessions, wire::WireText};
        let root = tempfile::tempdir().unwrap();
        let store = Arc::new(SessionStore {
            root: root.path().join("sessions"),
            encoding: Encoding::Plain,
            cache: None,
        });
        let parent = Header {
            version: CURRENT,
            stored_version: CURRENT,
            id: WireText::from("parent"),
            created_at: 1,
            cwd: Some(WireText(path_units(root.path()).unwrap())),
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let writer = store.create_jsonl_writer(&parent).unwrap();
        let parent_path = writer.path.clone();
        let related = json!({
            "type":"user/message","seq":3,"time":4,"surfaceOp":"append","sourceEventSeqs":[0,1,2],
            "data":{"id":"child-source-message","role":"user","source":{"kind":"schedule"},
                "content":[{"type":"text","text":"Source with references"}]},
        });
        let source_events = [title(0), title(1), title(2), related.to_string()];
        writer.append_batch(&source_events).unwrap();
        writer.release().unwrap();
        let parent_bytes = std::fs::read_to_string(&parent_path).unwrap();
        let first: serde_json::Value =
            serde_json::from_str(parent_bytes.lines().next().unwrap()).unwrap();
        let last: serde_json::Value =
            serde_json::from_str(parent_bytes.lines().last().unwrap()).unwrap();
        assert_eq!(first["type"], "session");
        assert_eq!(last["sourceEventSeqs"], json!([[0, 2]]));

        let child = Header {
            id: WireText::from("child"),
            seeded: true,
            parent: Some(parent.id.clone()),
            origin: Some("side".into()),
            ..parent.clone()
        };
        let live = LiveSqliteSessions::new(store.clone());
        let invalid = ForkSource {
            session_id: &parent.id,
            end_seq: 4,
            events: &source_events,
        };
        assert!(live.fork(&child, Some(4), invalid).is_err());
        assert!(store.header_for_id(&child.id).unwrap().is_none());
        let mut seed = source_events.to_vec();
        seed.push(
            json!({"type":"session/end-seed","seq":4,"time":4,"data":{"inherited":true}})
                .to_string(),
        );
        let source = ForkSource {
            session_id: &parent.id,
            end_seq: 4,
            events: &seed,
        };
        let binding = live.fork(&child, Some(4), source).unwrap().unwrap();
        binding.publish(vec![title(5)]).unwrap();
        binding.flush(None).await.unwrap();
        live.dispose(&binding).await.unwrap();
        let restored = store.read_history(&child).unwrap();
        let page = serde_json::to_value(restored.page(&Default::default()).unwrap()).unwrap();
        assert_eq!(
            page["records"][3]["event"]["sourceEventSeqs"],
            json!([0, 1, 2])
        );
        assert_eq!(page["records"][4]["event"]["type"], "session/end-seed");
        assert_eq!(page["records"][5]["event"]["seq"], 5);
        assert_eq!(std::fs::read_to_string(parent_path).unwrap(), parent_bytes);
        live.close().await.unwrap();
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "JSONL writes are verified on Windows")]
    async fn live_inbox_uses_the_jsonl_provider_and_restores_its_acknowledged_message() {
        use crate::{
            session_inbox::{InboxMessage, InboxTarget},
            sqlite_sessions::LiveSqliteSessions,
        };
        let root = tempfile::tempdir().unwrap();
        let store = Arc::new(SessionStore {
            root: root.path().join("sessions"),
            encoding: Encoding::Zstd,
            cache: None,
        });
        let header = Header {
            version: CURRENT,
            stored_version: CURRENT,
            id: WireText::from("jsonl-live"),
            created_at: 1,
            cwd: Some(WireText(path_units(root.path()).unwrap())),
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let live = LiveSqliteSessions::new(store.clone());
        let binding = live.create(&header, None).unwrap().unwrap();
        let reminder =
            InboxMessage::schedule_reminder(&WireText::from("Persisted reminder")).unwrap();
        let id = reminder.id().clone();
        binding
            .append_inbox(InboxTarget::NextTurn, reminder)
            .unwrap();
        binding.flush(None).await.unwrap();
        live.dispose(&binding).await.unwrap();

        let reopened = live.open(&header).unwrap().unwrap();
        let inbox = reopened.inbox().unwrap();
        assert_eq!(inbox.queue(InboxTarget::NextTurn).len(), 1);
        assert_eq!(inbox.queue(InboxTarget::NextTurn)[0].id(), &id);
        live.close().await.unwrap();
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "JSONL writes are verified on Windows")]
    fn leases_reopens_and_repairs_both_current_jsonl_encodings() {
        let root = tempfile::tempdir().unwrap();
        for (name, encoding) in [("plain", Encoding::Plain), ("zstd", Encoding::Zstd)] {
            let session_root = root.path().join(name);
            let store = SessionStore {
                root: session_root,
                encoding,
                cache: None,
            };
            let header = Header {
                version: CURRENT,
                stored_version: CURRENT,
                id: WireText::from(name),
                created_at: 1,
                cwd: Some(WireText(path_units(root.path()).unwrap())),
                parent: None,
                seeded: false,
                origin: None,
                delegation_depth: 0,
                agent_preset: None,
            };
            let writer = store.create_jsonl_writer(&header).unwrap();
            assert!(store.header_for_id(&header.id).unwrap().is_none());
            assert!(writer.append_batch(&[title(1)]).is_err());
            writer.append_batch(&[title(0)]).unwrap();
            assert!(store.open_jsonl_writer(&header).is_err());
            let path = writer.path.clone();
            writer.release().unwrap();

            let mut append = OpenOptions::new().append(true).open(&path).unwrap();
            match encoding {
                Encoding::Plain => append.write_all(b"{\"seq\":").unwrap(),
                Encoding::Zstd => {
                    let mut tail = compress_frame(format!("{}\n", title(1)).as_bytes()).unwrap();
                    tail.truncate(tail.len() - 2);
                    append.write_all(&tail).unwrap();
                }
            }
            append.sync_all().unwrap();
            drop(append);
            let (writer, history) = store.open_jsonl_writer(&header).unwrap();
            let next = if encoding == Encoding::Plain { 1 } else { 2 };
            assert_eq!(history.event_count(), next);
            writer.append_batch(&[title(next)]).unwrap();
            writer.release().unwrap();
            let (writer, history) = store.open_jsonl_writer(&header).unwrap();
            assert_eq!(history.event_count(), next + 1);
            assert!(history.has_title());
            assert!(writer.state.lock().unwrap().truncate_to.is_none());
            writer.release().unwrap();
        }
    }
}

impl JsonlSessionWriter {
    pub(crate) fn id(&self) -> &crate::wire::WireText {
        &self.header.id
    }

    pub(crate) fn cursor(&self) -> usize {
        self.state.lock().unwrap().next
    }

    fn materialize(&self, state: &mut State, body: Vec<u8>) -> Result<(), String> {
        let directory = self
            .path
            .parent()
            .ok_or("JSONL Session path has no parent")?;
        if selected(directory, self.encoding)?.is_some() {
            return Err("Refusing to replace a committed JSONL Session generation".into());
        }
        let mut head = serde_json::to_vec(&physical_header(&self.header))
            .map_err(|error| error.to_string())?;
        head.push(b'\n');
        let mut temp = tempfile::NamedTempFile::new_in(directory).map_err(failure)?;
        temp.write_all(&encode(head, self.encoding)?)
            .map_err(failure)?;
        if !body.is_empty() {
            temp.write_all(&encode(body, self.encoding)?)
                .map_err(failure)?;
        }
        temp.as_file().sync_all().map_err(failure)?;
        let staged = temp.into_temp_path();
        publish_new(staged.as_ref(), &self.path).map_err(failure)?;
        #[cfg(not(windows))]
        if let Err(error) = File::open(directory).and_then(|file| file.sync_all()) {
            let message =
                format!("JSONL generation was published but directory sync failed: {error}");
            state.fatal = Some(message.clone());
            return Err(message);
        }
        state.materialized = true;
        Ok(())
    }

    fn append_bytes(&self, body: &[u8], state: &mut State) -> Result<(), String> {
        let mut file = OpenOptions::new()
            .append(true)
            .open(&self.path)
            .map_err(failure)?;
        let before = file.metadata().map_err(failure)?.len();
        if let Err(error) = file.write_all(body).and_then(|()| file.sync_all()) {
            drop(file);
            if let Err(rollback) = resize(&self.path, before) {
                let message =
                    format!("JSONL append failed: {error}, and rollback failed: {rollback}");
                state.fatal = Some(message.clone());
                return Err(message);
            }
            return Err(failure(error));
        }
        Ok(())
    }

    pub(crate) fn append_batch(&self, events: &[String]) -> Result<(), String> {
        if events.is_empty() {
            return Ok(());
        }
        let mut state = self.state.lock().unwrap();
        if let Some(error) = &state.fatal {
            return Err(error.clone());
        }
        let next = state
            .next
            .checked_add(events.len())
            .ok_or("JSONL Session sequence overflow")?;
        let mut body = Vec::new();
        for (offset, event) in events.iter().enumerate() {
            body.extend(physical_event(event, state.next + offset)?);
        }
        if state.materialized {
            if let Some(cut) = state.truncate_to {
                resize(&self.path, cut).map_err(failure)?;
                state.truncate_to = None;
            }
            if !state.recovered.is_empty() {
                let recovered = encode(state.recovered.clone(), self.encoding)?;
                self.append_bytes(&recovered, &mut state)?;
                state.recovered.clear();
            }
            self.append_bytes(&encode(body, self.encoding)?, &mut state)?;
        } else {
            self.materialize(&mut state, body)?;
        }
        state.next = next;
        Ok(())
    }

    pub(crate) fn flush(&self) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        if let Some(error) = &state.fatal {
            return Err(error.clone());
        }
        if !state.materialized {
            self.materialize(&mut state, Vec::new())?;
        }
        Ok(())
    }

    pub(crate) fn release(mut self) -> Result<(), String> {
        self.lease.release().map_err(failure)
    }
}
