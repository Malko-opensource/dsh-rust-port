//! Chokidar's Windows fs.watchFile mode. A directory sample detects changes
//! to its direct names. Each file has its own sample interval and stat history.
use super::{absent, contract, Entry, State};
use std::{
    collections::{HashMap, HashSet},
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

const UNIX_EPOCH_FILETIME: u64 = 116_444_736_000_000_000;

pub(super) struct Options {
    interval: f64,
}

impl Options {
    pub(super) fn environment() -> Option<Self> {
        let enabled = std::env::var_os(contract::POLL_MODE);
        let interval = std::env::var_os(contract::POLL_INTERVAL);
        Self::parse(enabled.as_deref(), interval.as_deref())
    }

    fn parse(enabled: Option<&OsStr>, interval: Option<&OsStr>) -> Option<Self> {
        let value = enabled?.to_string_lossy();
        if value.is_empty() || value.eq_ignore_ascii_case("false") || value == "0" {
            return None;
        }
        let interval = interval
            .filter(|s| !s.is_empty())
            .map_or(f64::from(contract::INTERVAL_MS), |s| {
                parse_int(&s.to_string_lossy())
            });
        Some(Self { interval })
    }

    fn cadence(&self, path: &Path) -> io::Result<Duration> {
        let binary = path
            .extension()
            .and_then(OsStr::to_str)
            .is_some_and(|ext| contract::BINARY_EXTENSIONS.contains(&ext.to_lowercase().as_str()));
        let value = if binary {
            f64::from(contract::BINARY_INTERVAL_MS)
        } else {
            self.interval
        };
        if !value.is_finite() || !(0.0..=f64::from(u32::MAX)).contains(&value) {
            let range = if value.is_finite() {
                ">= 0 && <= 4294967295"
            } else {
                "an integer"
            };
            let shown = if value == f64::INFINITY {
                "Infinity".into()
            } else if value == f64::NEG_INFINITY {
                "-Infinity".into()
            } else {
                value.to_string()
            };
            return Err(io::Error::new(io::ErrorKind::InvalidInput,
                format!("The value of \"interval\" is out of range. It must be {range}. Received {shown}")));
        }
        // uv_fs_poll_start normalizes an interval of zero to one millisecond.
        Ok(Duration::from_millis((value as u32).max(1).into()))
    }
}

fn parse_int(input: &str) -> f64 {
    let input =
        input.trim_start_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
    let (negative, digits) = match input.as_bytes().first() {
        Some(b'-') => (true, &input[1..]),
        Some(b'+') => (false, &input[1..]),
        _ => (false, input),
    };
    let length = digits.bytes().take_while(u8::is_ascii_digit).count();
    let value = digits[..length].parse::<f64>().unwrap_or(f64::NAN);
    if negative {
        -value
    } else {
        value
    }
}

struct Sample {
    last: Option<Entry>,
    due: Instant,
    interval: Duration,
}

impl Sample {
    fn new(options: &Options, path: &Path, last: Option<Entry>) -> io::Result<Self> {
        let interval = options.cadence(path)?;
        Ok(Self {
            last,
            due: Instant::now() + interval,
            interval,
        })
    }

    // libuv counts the time spent in stat against the interval, skipping
    // missed periods instead of enqueuing an unbounded series of callbacks.
    fn advance(&mut self, now: Instant) {
        let late = now.saturating_duration_since(self.due);
        let scale = self.interval.as_nanos();
        self.due = now + Duration::from_nanos((scale - late.as_nanos() % scale) as u64);
    }

    fn accepts(&self, current: Option<&Entry>) -> bool {
        match (&self.last, current) {
            (None, None) => false,
            (Some(_), None) | (None, Some(_)) => true,
            (Some(prev), Some(curr)) => {
                let unchanged = prev.modified == curr.modified
                    && prev.size == curr.size
                    && prev.creation == curr.creation
                    && prev.directory == curr.directory;
                !unchanged
                    && (curr.size != prev.size
                        || millis(curr.modified) > millis(prev.modified)
                        || curr.modified == UNIX_EPOCH_FILETIME)
            }
        }
    }
}

fn millis(time: u64) -> f64 {
    ((i128::from(time) - i128::from(UNIX_EPOCH_FILETIME)) as f64) / 10_000.0
}

pub(super) struct Polling {
    options: Options,
    root: Option<Sample>,
    files: HashMap<PathBuf, Sample>,
}

impl Polling {
    pub(super) fn open(
        state: &mut State,
        options: Options,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<Option<Self>> {
        let root = state.root.clone();
        let current = Entry::read(&root)?.map(|(meta, _)| meta);
        if current.is_none() && !state.directory {
            return Ok(None);
        }
        let mut poll = Self {
            options,
            root: None,
            files: HashMap::new(),
        };
        if current.as_ref().is_some_and(|e| !e.directory) {
            if !state.directory {
                return Ok(None);
            }
            state.sync_path(&root, true, false)?;
            poll.track(state)?;
        } else {
            if current.is_some() {
                poll.list(state, true, cancelled)?;
            }
            poll.root = Some(Sample::new(&poll.options, &root, current)?);
        }
        Ok(Some(poll))
    }

    fn track(&mut self, state: &State) -> io::Result<()> {
        self.files
            .retain(|path, _| state.entries.get(path).is_some_and(|e| !e.directory));
        for (path, entry) in &state.entries {
            if !entry.directory && !self.files.contains_key(path) {
                self.files.insert(
                    path.clone(),
                    Sample::new(&self.options, path, Some(entry.clone()))?,
                );
            }
        }
        Ok(())
    }

    fn list(
        &mut self,
        state: &mut State,
        initial: bool,
        cancelled: &dyn Fn() -> bool,
    ) -> io::Result<()> {
        let mut seen = HashSet::new();
        let entries = match fs::read_dir(&state.root) {
            Ok(entries) => entries,
            Err(e) if absent(&e) => return Ok(()),
            Err(e) => return Err(e),
        };
        for item in entries {
            if cancelled() || state.stop.load(Ordering::Acquire) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let path = item?.path();
            if state.allowed(&path) {
                if !state.entries.contains_key(&path) {
                    if let Some((entry, alias)) = Entry::read(&path)? {
                        if !entry.directory {
                            self.options.cadence(&path)?;
                        }
                        state.record_entry(&path, entry, alias, initial, false);
                    }
                }
                seen.insert(path);
            }
        }
        let removed: Vec<_> = state
            .entries
            .keys()
            .filter(|k| !seen.contains(*k))
            .cloned()
            .collect();
        for path in removed {
            state.removed(&path);
            state.aliases.remove(&path);
        }
        self.track(state)
    }

    pub(super) fn tick(&mut self, state: &mut State) -> io::Result<Option<Instant>> {
        let now = Instant::now();
        if let Some(root) = &mut self.root {
            if root.due <= now {
                let current = Entry::read(&state.root)
                    .ok()
                    .flatten()
                    .map(|(entry, _)| entry);
                // _handleDir skips the synthetic zero-mtime stat on removal.
                let rescan = root.accepts(current.as_ref())
                    && current
                        .as_ref()
                        .is_some_and(|s| s.directory && s.modified != UNIX_EPOCH_FILETIME);
                root.last = current;
                root.advance(now);
                if rescan {
                    self.list(state, false, &|| false)?;
                }
            }
        }
        let mut removed = Vec::new();
        for (path, sample) in &mut self.files {
            if state.stop.load(Ordering::Acquire) {
                break;
            }
            if sample.due > now {
                continue;
            }
            let current = Entry::read(path).ok().flatten().map(|(entry, _)| entry);
            if sample.accepts(current.as_ref()) {
                if let Some(current) = &current {
                    if let Some(previous) = state.entries.insert(path.clone(), current.clone()) {
                        if current.accessed == UNIX_EPOCH_FILETIME
                            || millis(current.accessed) <= millis(current.modified)
                            || millis(current.modified) != millis(previous.modified)
                        {
                            state.modification(path);
                        }
                    }
                } else {
                    state.removed(path);
                    removed.push(path.clone());
                }
            }
            sample.last = current;
            sample.advance(now);
        }
        if !removed.is_empty() {
            for path in removed {
                self.files.remove(&path);
                state.aliases.remove(&path);
            }
            // Chokidar removes the tracked root when its last tracked child
            // has vanished and that root can no longer be enumerated.
            if state.entries.is_empty() && self.root.is_some() && fs::read_dir(&state.root).is_err()
            {
                state.notify(&state.root);
                self.root = None;
            }
        }
        Ok(self
            .files
            .values()
            .map(|s| s.due)
            .chain(self.root.iter().map(|s| s.due))
            .min())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_requires_a_size_change_later_mtime_or_zero_stat_transition() {
        let previous = Entry {
            directory: false,
            creation: UNIX_EPOCH_FILETIME,
            modified: UNIX_EPOCH_FILETIME + 100_000,
            accessed: UNIX_EPOCH_FILETIME,
            size: 20,
        };
        let options = Options { interval: 20.0 };
        let sample = Sample::new(&options, Path::new("file.txt"), Some(previous.clone())).unwrap();
        let meta = |modified, size| Entry {
            modified,
            size,
            ..previous.clone()
        };
        assert!(!sample.accepts(Some(&previous)));
        assert!(!sample.accepts(Some(&meta(previous.modified - 10_000, 20))));
        assert!(sample.accepts(Some(&meta(previous.modified + 10_000, 20))));
        assert!(sample.accepts(Some(&meta(previous.modified, 21))));
        assert!(sample.accepts(Some(&meta(UNIX_EPOCH_FILETIME, 20))));
        assert!(sample.accepts(None));
        let missing = Sample::new(&options, Path::new("file.txt"), None).unwrap();
        assert!(!missing.accepts(None));
        assert!(missing.accepts(Some(&previous)));
    }

    #[test]
    fn environment_strings_and_binary_intervals_match_chokidar() {
        for flag in ["", "0", "fAlSe"] {
            assert!(Options::parse(Some(flag.as_ref()), None).is_none());
        }
        assert!(Options::parse(None, Some("23".as_ref())).is_none());
        for flag in ["TRUE", "1", "false ", "00", "other"] {
            let parsed =
                Options::parse(Some(flag.as_ref()), Some("\u{feff} +15.8ms".as_ref())).unwrap();
            assert_eq!(
                parsed.cadence(Path::new("target.txt")).unwrap(),
                Duration::from_millis(15)
            );
            assert_eq!(
                parsed.cadence(Path::new("target.PDF")).unwrap(),
                Duration::from_millis(300)
            );
        }
        for (text, interval) in [
            ("", 100),
            ("0x11", 1),
            ("-0", 1),
            ("4294967295", 4294967295),
        ] {
            let opts = Options::parse(Some("1".as_ref()), Some(text.as_ref())).unwrap();
            assert_eq!(
                opts.cadence(Path::new(".pdf")).unwrap(),
                Duration::from_millis(interval)
            );
        }
        for text in ["-1", "junk", "\u{85}1", "4294967296"] {
            let opts = Options::parse(Some("true".as_ref()), Some(text.as_ref())).unwrap();
            assert!(opts.cadence(Path::new("text")).is_err());
            assert_eq!(
                opts.cadence(Path::new("binary.pdf")).unwrap(),
                Duration::from_millis(300)
            );
        }
    }
}
