//! Bounded output tails and private spill files
//! (packages/subprocess/subprocess-local/src/output.ts, `OutputCollector`).
//!
//! The in-memory tail keeps the LAST `maxBytes` of a stream, byte-exact; with
//! spill options the complete stream is also written to a private spill file
//! once it first overflows, up to the spill cap. Spilling is best-effort: a
//! failure discards the spill, reports once, and collection continues.
use std::collections::VecDeque;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// One offset read (`SubprocessOutputRead`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutputRead {
    pub text: String,
    pub next_offset: u64,
    pub lossy: bool,
    pub spill_path: Option<String>,
}

/// One final collected stream (`CollectedOutput`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollectedOutput {
    pub text: String,
    pub truncated: bool,
    pub spill_path: Option<String>,
}

/// Cursor-free offset reads over a collected stream (`SubprocessOutputReader`).
pub trait OutputReader: Send + Sync {
    fn read_from(&self, from_byte: u64) -> OutputRead;
}

/// Spill storage for one stream (`SpillOptions`).
#[derive(Clone)]
pub struct SpillOptions {
    pub max_bytes: u64,
    pub dir: PathBuf,
}

static SPILL_COUNTER: AtomicU64 = AtomicU64::new(0);
static DEFAULT_SPILL_DIR: OnceLock<Result<PathBuf, String>> = OnceLock::new();

/// The private (0700) per-process spill directory under the OS temp dir,
/// created lazily once (`privateSpillDir`).
pub fn private_spill_dir() -> Result<PathBuf, String> {
    DEFAULT_SPILL_DIR
        .get_or_init(|| {
            let mut builder = tempfile::Builder::new();
            builder.prefix("dsh-subprocess-");
            // `mkdtemp`: owner-only (0700) on POSIX, whatever the default tempdir mode.
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                builder.permissions(std::fs::Permissions::from_mode(0o700));
            }
            builder
                .tempdir()
                .map(|dir| dir.keep())
                .map_err(|error| error.to_string())
        })
        .clone()
}

fn random_hex(bytes: usize) -> String {
    let uuid = uuid::Uuid::new_v4().simple().to_string();
    uuid[..bytes * 2].to_owned()
}

#[derive(Default)]
struct State {
    chunks: VecDeque<Vec<u8>>,
    bytes: u64,
    dropped: bool,
    spill: Option<File>,
    spill_file: Option<PathBuf>,
    spill_disabled: bool,
    total: u64,
    /// The stream ended (`seal`); later chunks are refused.
    sealed: bool,
}

/// Collects one stream with a bounded in-memory tail.
pub struct OutputCollector {
    max_bytes: u64,
    label: String,
    spill: Option<SpillOptions>,
    state: Mutex<State>,
}

impl OutputCollector {
    pub fn new(max_bytes: u64, label: &str, spill: Option<SpillOptions>) -> Self {
        Self {
            max_bytes,
            label: label.to_owned(),
            state: Mutex::new(State {
                spill_disabled: spill.is_none(),
                ..State::default()
            }),
            spill,
        }
    }

    /// Ingest one chunk (`push`).
    pub fn push(&self, chunk: &[u8]) {
        let mut state = self.state.lock().unwrap();
        if state.sealed {
            return;
        }
        state.total += chunk.len() as u64;
        let overflows = state.bytes + chunk.len() as u64 > self.max_bytes;
        if let Some(spill) = &self.spill {
            if !state.spill_disabled && (overflows || state.spill.is_some()) {
                self.spill_all(&mut state, spill, chunk);
            }
        }
        state.chunks.push_back(chunk.to_vec());
        state.bytes += chunk.len() as u64;
        while state.bytes > self.max_bytes {
            let excess = state.bytes - self.max_bytes;
            let head_len = state.chunks.front().map_or(0, |head| head.len() as u64);
            if head_len <= excess {
                state.chunks.pop_front();
                state.bytes -= head_len;
            } else {
                let head = state.chunks.front_mut().expect("over cap");
                head.drain(..excess as usize);
                state.bytes -= excess;
            }
            state.dropped = true;
        }
    }

    fn spill_all(&self, state: &mut State, spill: &SpillOptions, chunk: &[u8]) {
        if state.total > spill.max_bytes {
            Self::discard_spill(state);
            return;
        }
        let result = (|| -> std::io::Result<()> {
            if state.spill.is_none() {
                let counter = SPILL_COUNTER.fetch_add(1, Ordering::Relaxed) + 1;
                let file = spill.dir.join(format!(
                    "dsh-subprocess-{}-{counter}-{}-{}.log",
                    std::process::id(),
                    random_hex(6),
                    self.label
                ));
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let mut handle = options.open(&file)?;
                state.spill_file = Some(file);
                for prior in &state.chunks {
                    handle.write_all(prior)?;
                }
                state.spill = Some(handle);
            }
            state.spill.as_mut().expect("open spill").write_all(chunk)
        })();
        if let Err(error) = result {
            Self::discard_spill(state);
            eprintln!(
                "dsh-subprocess-local: {} spill failed; only the in-memory tail is retained: {error}",
                self.label
            );
        }
    }

    fn discard_spill(state: &mut State) {
        state.spill = None;
        state.spill_disabled = true;
        if let Some(file) = state.spill_file.take() {
            let _ = std::fs::remove_file(file);
        }
    }

    /// Incremental read in whole-stream byte coordinates (`readFrom`).
    pub fn read_from(&self, from_byte: u64) -> OutputRead {
        let state = self.state.lock().unwrap();
        let window_start = state.total - state.bytes;
        let buffer: Vec<u8> = state.chunks.iter().flatten().copied().collect();
        let lossy = from_byte < window_start;
        let slice = if lossy {
            &buffer[..]
        } else {
            let start = ((from_byte - window_start) as usize).min(buffer.len());
            &buffer[start..]
        };
        OutputRead {
            text: String::from_utf8_lossy(slice).into_owned(),
            next_offset: state.total,
            lossy,
            spill_path: state.spill_file.as_ref().map(path_text),
        }
    }

    /// Close the spill file once the stream ended (`seal`).
    pub fn seal(&self) {
        let mut state = self.state.lock().unwrap();
        state.sealed = true;
        if let Some(mut file) = state.spill.take() {
            if file.flush().and_then(|()| file.sync_all()).is_err() {
                state.spill_file = None;
            }
        }
    }

    /// Seal and return the final output (`finalize`).
    pub fn finalize(&self) -> CollectedOutput {
        self.seal();
        let state = self.state.lock().unwrap();
        let bytes: Vec<u8> = state.chunks.iter().flatten().copied().collect();
        CollectedOutput {
            text: String::from_utf8_lossy(&bytes).into_owned(),
            truncated: state.dropped,
            spill_path: state.spill_file.as_ref().map(path_text),
        }
    }
}

impl OutputReader for OutputCollector {
    fn read_from(&self, from_byte: u64) -> OutputRead {
        OutputCollector::read_from(self, from_byte)
    }
}

fn path_text(path: &PathBuf) -> String {
    Path::new(path).to_string_lossy().into_owned()
}

/// A reader over nothing (the executor's stand-in before a spawn).
pub struct EmptyReader;

impl OutputReader for EmptyReader {
    fn read_from(&self, _from_byte: u64) -> OutputRead {
        OutputRead::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(unix)]
    fn the_spill_directory_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = private_spill_dir().unwrap();
        assert_eq!(std::fs::metadata(dir).unwrap().permissions().mode() & 0o777, 0o700);
    }

    #[test]
    fn refuses_chunks_after_the_stream_was_sealed() {
        let collector = OutputCollector::new(64, "stdout", None);
        collector.push(b"before");
        collector.seal();
        collector.push(b" after");
        assert_eq!(collector.read_from(0).text, "before");
        assert_eq!(collector.finalize().text, "before");
    }

    #[test]
    fn keeps_a_byte_exact_tail_and_reports_lossy_reads() {
        let collector = OutputCollector::new(4, "stdout", None);
        collector.push(b"abc");
        assert_eq!(collector.read_from(0).text, "abc");
        collector.push(b"defg");
        let read = collector.read_from(0);
        assert_eq!((read.text.as_str(), read.next_offset, read.lossy), ("defg", 7, true));
        assert_eq!(collector.read_from(5).text, "fg");
        assert_eq!(collector.read_from(7).text, "");
        let done = collector.finalize();
        assert!(done.truncated && done.spill_path.is_none());
    }

    #[test]
    fn spills_the_complete_stream_once_it_overflows_and_discards_past_the_cap() {
        let dir = tempfile::tempdir().unwrap();
        let spill = SpillOptions {
            max_bytes: 10,
            dir: dir.path().to_owned(),
        };
        let collector = OutputCollector::new(3, "stdout", Some(spill.clone()));
        collector.push(b"ab");
        assert!(collector.read_from(0).spill_path.is_none());
        collector.push(b"cdef");
        let done = collector.finalize();
        assert_eq!(done.text, "def");
        let path = done.spill_path.expect("spill");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "abcdef");
        assert!(path.contains("-stdout.log"));

        let collector = OutputCollector::new(3, "stderr", Some(spill));
        collector.push(b"abcdef");
        let first = collector.read_from(0).spill_path.unwrap();
        collector.push(b"ghijk");
        assert!(collector.read_from(0).spill_path.is_none());
        assert!(!Path::new(&first).exists());
    }
}
