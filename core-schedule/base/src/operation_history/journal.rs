//! Two bounded diagnostic segments owned by one shell.
use super::{contract::SEGMENTS, journal_contract as owner, JournalStatus};
use std::{
    collections::VecDeque,
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

#[derive(Clone, Copy)]
pub struct JournalLimits {
    pub segment_bytes: usize,
    pub record_bytes: usize,
    pub queued_bytes: usize,
}

#[derive(Default)]
struct State {
    queue: VecDeque<Arc<[u8]>>,
    status: JournalStatus,
    running: bool,
    initialized: bool,
    closed: bool,
}

pub struct OperationJournal {
    directory: PathBuf,
    limits: JournalLimits,
    work: Arc<(Mutex<State>, Condvar)>,
}

impl OperationJournal {
    pub fn new(directory: PathBuf, limits: JournalLimits) -> Result<Self, &'static str> {
        let safe_integer = |value: usize| (1..=9_007_199_254_740_991).contains(&(value as u64));
        if !safe_integer(limits.segment_bytes)
            || !safe_integer(limits.queued_bytes)
            || limits.record_bytes == 0
            || limits.record_bytes > limits.segment_bytes
            || limits.record_bytes > limits.queued_bytes
        {
            return Err(owner::INVALID_LIMITS);
        }
        Ok(Self {
            directory,
            limits,
            work: Arc::default(),
        })
    }

    pub fn for_desktop(user_data: &Path) -> Self {
        Self::new(
            user_data.join(owner::DIRECTORY),
            JournalLimits {
                segment_bytes: owner::SEGMENT_BYTES,
                record_bytes: owner::RECORD_BYTES,
                queued_bytes: owner::QUEUED_BYTES,
            },
        )
        .expect("operation journal limits from the pinned desktop owner")
    }

    pub fn observed_status(&self) -> Option<JournalStatus> {
        let state = self.work.0.lock().unwrap();
        (state.running || state.initialized || state.status != JournalStatus::default())
            .then_some(state.status)
    }

    pub fn drain_desktop(&self) -> bool {
        self.drain(owner::DRAIN_MS)
            .expect("operation journal deadline from the pinned desktop owner")
    }

    pub fn enqueue(&self, record: &str) -> bool {
        let (state, changes) = &*self.work;
        let mut state = state.lock().unwrap();
        let bytes = record.len().saturating_add(1);
        if state.closed
            || state.status.disabled
            || bytes > self.limits.record_bytes
            || bytes as u64 > self.limits.queued_bytes as u64 - state.status.queued_bytes
            || record.contains(['\r', '\n'])
        {
            state.status.dropped += 1;
            return false;
        }
        let mut line = Vec::with_capacity(bytes);
        line.extend_from_slice(record.as_bytes());
        line.push(b'\n');
        state.queue.push_back(line.into());
        state.status.queued_bytes += bytes as u64;
        if !state.running {
            state.running = true;
            let work = Arc::clone(&self.work);
            let directory = self.directory.clone();
            let segment_bytes = self.limits.segment_bytes as u64;
            if thread::Builder::new()
                .name("plugin-operation-journal".into())
                .spawn(move || write_queue(&directory, segment_bytes, &work))
                .is_err()
            {
                fail(&mut state);
                changes.notify_all();
            }
        }
        true
    }

    pub fn status(&self) -> JournalStatus {
        self.work.0.lock().unwrap().status
    }

    pub fn close(&self) {
        let (state, changes) = &*self.work;
        let mut state = state.lock().unwrap();
        state.closed = true;
        drop(changes.wait_while(state, |state| state.running).unwrap());
    }

    pub fn drain(&self, timeout_ms: u64) -> Result<bool, &'static str> {
        if !(1..=9_007_199_254_740_991).contains(&timeout_ms) {
            return Err(owner::INVALID_DEADLINE);
        }
        // Node timers map delays above their signed 32-bit range to one millisecond.
        let timer_ms = if timeout_ms > i32::MAX as u64 {
            1
        } else {
            timeout_ms
        };
        let (state, changes) = &*self.work;
        let (mut state, _) = changes
            .wait_timeout_while(
                state.lock().unwrap(),
                Duration::from_millis(timer_ms),
                |state| state.running && !state.status.disabled,
            )
            .unwrap();
        if state.running && !state.status.disabled {
            state.status.disabled = true;
            changes.notify_all();
        }
        Ok(!state.status.disabled)
    }
}

fn fail(state: &mut State) {
    state.status.disabled = true;
    state.status.failed += state.queue.len() as u64;
    state.queue.clear();
    state.status.queued_bytes = 0;
    state.running = false;
}

type Shared = (Mutex<State>, Condvar);

fn write_queue(directory: &Path, limit: u64, work: &Shared) {
    let current = directory.join(SEGMENTS[0]);
    let previous = directory.join(SEGMENTS[1]);
    let initialized = work.0.lock().unwrap().initialized;
    let mut writer = Writer { work, limit };
    let result = (|| {
        let mut opts = fs::DirBuilder::new();
        opts.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut opts, 0o700);
        opts.create(directory)?;
        writer.check()?;
        if !initialized {
            writer.prepare(&current, &previous)?;
            work.0.lock().unwrap().initialized = true;
        }
        loop {
            let line = {
                let mut state = work.0.lock().unwrap();
                let Some(line) = state.queue.front().cloned() else {
                    state.running = false;
                    work.1.notify_all();
                    return Ok(());
                };
                line
            };
            writer.append(&current, &previous, &line)?;
            let mut state = work.0.lock().unwrap();
            state.queue.pop_front();
            state.status.queued_bytes -= line.len() as u64;
        }
    })();
    if let Err::<(), io::Error>(_error) = result {
        fail(&mut work.0.lock().unwrap());
        work.1.notify_all();
    }
}

struct Writer<'a> {
    work: &'a Shared,
    limit: u64,
}

fn private_open() -> OpenOptions {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

fn size(path: &Path) -> io::Result<Option<u64>> {
    match fs::metadata(path) {
        Ok(meta) => Ok(Some(meta.len())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

impl Writer<'_> {
    fn check(&self) -> io::Result<()> {
        if self.work.0.lock().unwrap().status.disabled {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "journal disabled",
            ));
        }
        Ok(())
    }

    fn repaired(&self) {
        self.work.0.lock().unwrap().status.repaired_segments += 1;
    }

    fn prepare(&mut self, current: &Path, previous: &Path) -> io::Result<()> {
        let previous_size = size(previous)?;
        self.check()?;
        if previous_size.is_some_and(|bytes| bytes > self.limit) {
            private_open()
                .create(true)
                .write(true)
                .truncate(true)
                .open(previous)?;
            self.repaired();
        }
        self.check()?;
        let mut handle = match OpenOptions::new().read(true).write(true).open(current) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                self.check()?;
                private_open()
                    .read(true)
                    .write(true)
                    .create_new(true)
                    .open(current)?
            }
            Err(e) => return Err(e),
        };
        self.check()?;
        let size = handle.metadata()?.len();
        self.check()?;
        if size > self.limit {
            handle.set_len(0)?;
            self.repaired();
        } else if size > 0 {
            handle.seek(SeekFrom::Start(size - 1))?;
            let mut byte = [0];
            if handle.read(&mut byte)? != 1 || byte[0] != b'\n' {
                let length = self.last_complete_line(&mut handle, size)?;
                self.check()?;
                handle.set_len(length)?;
                self.repaired();
            }
        }
        self.check()
    }

    fn last_complete_line(&self, file: &mut File, mut end: u64) -> io::Result<u64> {
        let mut bytes = [0; 8192];
        while end > 0 {
            self.check()?;
            let start = end.saturating_sub(bytes.len() as u64);
            let chunk = &mut bytes[..(end - start) as usize];
            file.seek(SeekFrom::Start(start))?;
            let mut read = 0;
            while read < chunk.len() {
                self.check()?;
                let count = file.read(&mut chunk[read..])?;
                if count == 0 {
                    break;
                }
                read += count;
            }
            if let Some(index) = chunk[..read].iter().rposition(|byte| *byte == b'\n') {
                return Ok(start + index as u64 + 1);
            }
            end = start;
        }
        Ok(0)
    }

    fn append(&self, current: &Path, previous: &Path, line: &[u8]) -> io::Result<()> {
        self.check()?;
        let size = size(current)?.unwrap_or(0);
        self.check()?;
        if size > self.limit {
            private_open()
                .create(true)
                .write(true)
                .truncate(true)
                .open(current)?;
            self.repaired();
        } else if size + line.len() as u64 > self.limit {
            fs::rename(current, previous)?;
        }
        self.check()?;
        let mut file = private_open().create(true).append(true).open(current)?;
        let mut remaining = line;
        while !remaining.is_empty() {
            self.check()?;
            match file.write(remaining) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(count) => remaining = &remaining[count..],
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn journal(directory: &Path, segment_bytes: usize, queued_bytes: usize) -> OperationJournal {
        OperationJournal::new(
            directory.to_owned(),
            JournalLimits {
                segment_bytes,
                record_bytes: 32,
                queued_bytes,
            },
        )
        .unwrap()
    }

    #[test]
    fn rotation_retains_only_two_complete_segments() {
        let tmp = tempfile::tempdir().unwrap();
        let journal = journal(tmp.path(), 128, 128 * 1000);
        for index in 0..1000 {
            assert!(journal.enqueue(&format!(r#"{{"operation":{index}}}"#)));
        }
        journal.close();
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 2);
        for name in SEGMENTS {
            let bytes = fs::read(tmp.path().join(name)).unwrap();
            assert!(bytes.len() <= 128);
            assert_eq!(bytes.last(), Some(&b'\n'));
            for line in bytes
                .split(|byte| *byte == b'\n')
                .filter(|line| !line.is_empty())
            {
                assert!(serde_json::from_slice::<serde_json::Value>(line).is_ok());
            }
        }
        assert!(fs::read_to_string(tmp.path().join(SEGMENTS[0]))
            .unwrap()
            .contains("999"));
        assert_eq!(journal.status(), JournalStatus::default());
        assert!(!journal.enqueue("{}"));
    }

    #[test]
    fn repairs_only_the_uncommitted_line_and_bounds_the_previous_segment() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join(SEGMENTS[0]), b"{\"old\":1}\n{\"partial\":").unwrap();
        fs::write(tmp.path().join(SEGMENTS[1]), [b'x'; 1000]).unwrap();
        let journal = journal(tmp.path(), 64, 64);
        assert!(journal.enqueue("{\"new\":2}"));
        assert!(journal.drain(5000).unwrap());
        assert_eq!(
            fs::read(tmp.path().join(SEGMENTS[0])).unwrap(),
            b"{\"old\":1}\n{\"new\":2}\n"
        );
        assert_eq!(fs::metadata(tmp.path().join(SEGMENTS[1])).unwrap().len(), 0);
        assert_eq!(journal.status().repaired_segments, 2);
        assert!(journal.enqueue("{}"));
        journal.close();
    }

    #[test]
    fn queue_admission_counts_utf8_and_deadline_cancels_future_writes() {
        let tmp = tempfile::tempdir().unwrap();
        let journal = OperationJournal::new(
            tmp.path().to_owned(),
            JournalLimits {
                segment_bytes: 32,
                record_bytes: 8,
                queued_bytes: 16,
            },
        )
        .unwrap();
        // Hold the writer at the operating-system boundary without a timing race.
        journal.work.0.lock().unwrap().running = true;
        assert!(!journal.enqueue("{\"中\":1}"));
        assert!(!journal.enqueue("a\nb"));
        assert!(journal.enqueue("{\"a\":1}"));
        assert!(journal.enqueue("{\"a\":2}"));
        assert!(!journal.enqueue("{\"a\":3}"));
        assert_eq!(journal.status().queued_bytes, 16);
        assert!(!journal.drain(1).unwrap());
        assert!(!journal.drain(1000).unwrap());
        assert!(!journal.enqueue("{}"));
        assert_eq!(journal.status().queued_bytes, 16);
        write_queue(tmp.path(), 32, &journal.work);
        journal.close();
        assert_eq!(
            journal.status(),
            JournalStatus {
                dropped: 4,
                failed: 2,
                disabled: true,
                ..JournalStatus::default()
            }
        );
        assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 0);
    }

    #[test]
    fn write_failure_reports_omission_without_mutating_the_blocking_file() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("file");
        fs::write(&path, "untouched").unwrap();
        let journal = journal(&path, 64, 64);
        assert!(journal.enqueue("{\"operation\":1}"));
        journal.close();
        assert_eq!(
            journal.status(),
            JournalStatus {
                failed: 1,
                disabled: true,
                ..JournalStatus::default()
            }
        );
        assert_eq!(fs::read_to_string(path).unwrap(), "untouched");
    }
}
