//! One running shell per profile (the Tauri shell's
//! `tauri-plugin-single-instance`). Toolkit-free.
//!
//! The first process takes an exclusive lock on `<data>/single-instance.lock`
//! and listens on a Unix socket; a later process finds the lock taken, sends
//! its arguments over the socket (one JSON line) and exits. The first process
//! receives them as [`Activation`]s and brings its window forward (deep-link
//! arguments are handled once deep links land; see handoff/gpui.md).
//!
//! macOS is the target of this slice. The same code runs on Linux; Windows
//! needs a named mutex + pipe and is left to the Windows step (it always
//! reports [`Instance::Primary`] there today).
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tokio::sync::mpsc;

/// A later launch's arguments (without the program path).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activation {
    pub args: Vec<String>,
}

/// The outcome of [`acquire`].
pub enum Instance {
    /// This process owns the profile. Keep the value alive for the process's
    /// lifetime (dropping it releases the lock and stops listening).
    Primary(Primary),
    /// Another process owns the profile and was told to activate.
    Secondary,
}

pub struct Primary {
    #[cfg(unix)]
    _lock: std::fs::File,
    socket: Option<PathBuf>,
    /// Activations from later launches (runtime-agnostic receiver).
    pub activations: mpsc::UnboundedReceiver<Activation>,
}

impl Drop for Primary {
    fn drop(&mut self) {
        if let Some(socket) = &self.socket {
            let _ = std::fs::remove_file(socket);
        }
    }
}

/// The socket path for a profile's data directory. Unix socket paths are
/// limited to ~104 bytes, so it lives in the per-user temp directory under a
/// hash of the data directory.
pub fn socket_path(data: &Path) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut hasher);
    std::env::temp_dir().join(format!("dsh-gpui-{:016x}.sock", hasher.finish()))
}

/// Connections read at the same time.
const MAX_READERS: usize = 8;

/// The longest activation line read (arguments of one launch).
const MAX_LINE: u64 = 64 * 1024;

/// Encode one activation line.
pub fn encode(args: &[String]) -> String {
    serde_json::to_string(args).expect("strings encode") + "\n"
}

/// Decode one activation line (`None` for a malformed one).
pub fn decode(line: &str) -> Option<Activation> {
    serde_json::from_str::<Vec<String>>(line.trim_end()).ok().map(|args| Activation { args })
}

/// Take the profile, or hand `args` to the process that has it.
#[cfg(unix)]
pub fn acquire(data: &Path, args: &[String]) -> io::Result<Instance> {
    use std::fs::{File, TryLockError};
    use std::os::unix::net::{UnixListener, UnixStream};
    std::fs::create_dir_all(data)?;
    // One spelling per profile: the socket path hashes the canonical path.
    let data = &std::fs::canonicalize(data)?;
    let lock = File::options().create(true).truncate(false).write(true).open(data.join("single-instance.lock"))?;
    let socket = socket_path(data);
    match lock.try_lock() {
        Ok(()) => {
            // A crashed owner leaves its socket file behind; the lock says it is gone.
            let _ = std::fs::remove_file(&socket);
            let listener = UnixListener::bind(&socket)?;
            let (sender, activations) = mpsc::unbounded_channel();
            let readers = Arc::new(AtomicUsize::new(0));
            std::thread::Builder::new().name("dsh-single-instance".into()).spawn(move || {
                for stream in listener.incoming() {
                    let Ok(stream) = stream else { continue };
                    // One reader per connection, bounded in time and size: a
                    // client that never finishes its line holds up nobody.
                    // A burst of clients gets a bounded number of readers;
                    // the rest are dropped (the launcher retries or gives up).
                    if readers.fetch_add(1, Ordering::AcqRel) >= MAX_READERS {
                        readers.fetch_sub(1, Ordering::AcqRel);
                        continue;
                    }
                    let slot = readers.clone();
                    let reader_sender = sender.clone();
                    let spawned = std::thread::Builder::new().name("dsh-single-instance-read".into()).spawn(move || {
                        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                        let mut line = String::new();
                        let mut reader = io::BufReader::new(io::Read::take(stream, MAX_LINE));
                        // Only a complete line counts (EOF or the size limit
                        // before the newline is a broken launch).
                        if reader.read_line(&mut line).is_ok() && line.ends_with('\n') {
                            if let Some(activation) = decode(&line) {
                                let _ = reader_sender.send(activation);
                            }
                        }
                        slot.fetch_sub(1, Ordering::AcqRel);
                    });
                    // No reader thread: give the slot back.
                    if spawned.is_err() {
                        readers.fetch_sub(1, Ordering::AcqRel);
                    }
                    if sender.is_closed() {
                        break;
                    }
                }
            })?;
            Ok(Instance::Primary(Primary { _lock: lock, socket: Some(socket), activations }))
        }
        Err(TryLockError::WouldBlock) => {
            // The owner may still be binding its socket: retry for ~2 s.
            let mut last = None;
            for _ in 0..40 {
                match UnixStream::connect(&socket) {
                    Ok(mut stream) => {
                        stream.write_all(encode(args).as_bytes())?;
                        return Ok(Instance::Secondary);
                    }
                    Err(error) => last = Some(error),
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(last.unwrap_or_else(|| io::Error::other("the running shell does not answer")))
        }
        Err(TryLockError::Error(error)) => Err(error),
    }
}

#[cfg(not(unix))]
pub fn acquire(_data: &Path, _args: &[String]) -> io::Result<Instance> {
    let (_sender, activations) = mpsc::unbounded_channel();
    Ok(Instance::Primary(Primary { socket: None, activations }))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn a_second_launch_hands_its_arguments_to_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let Instance::Primary(mut primary) = acquire(dir.path(), &[]).unwrap() else { panic!("first is primary") };
        let args = vec!["--open".to_string(), "한글 path".to_string()];
        assert!(matches!(acquire(dir.path(), &args).unwrap(), Instance::Secondary));
        // The listener thread delivers asynchronously: wait up to 5 s.
        let mut activation = None;
        for _ in 0..500 {
            if let Ok(received) = primary.activations.try_recv() {
                activation = Some(received);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let activation = activation.expect("the first launch heard the second");
        assert_eq!(activation.args, args);
        // The owner gone, the next launch takes over (stale socket removed).
        drop(primary);
        assert!(matches!(acquire(dir.path(), &[]).unwrap(), Instance::Primary(_)));
    }

    #[test]
    fn a_silent_client_does_not_block_later_activations() {
        let dir = tempfile::tempdir().unwrap();
        let Instance::Primary(mut primary) = acquire(dir.path(), &[]).unwrap() else { panic!("first is primary") };
        let real = std::fs::canonicalize(dir.path()).unwrap();
        // Connects and never sends a line.
        let _silent = std::os::unix::net::UnixStream::connect(socket_path(&real)).unwrap();
        // Another spelling of the same profile reaches the same socket.
        let spelled = dir.path().join(".").join("");
        assert!(matches!(acquire(&spelled, &["again".to_string()]).unwrap(), Instance::Secondary));
        let mut got = None;
        for _ in 0..300 {
            if let Ok(activation) = primary.activations.try_recv() {
                got = Some(activation);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(got.expect("delivered despite the silent client").args, ["again"]);
    }

    #[test]
    fn activation_lines_round_trip_and_reject_garbage() {
        // A line cut off before its newline is not an activation.
        let dir = tempfile::tempdir().unwrap();
        let Instance::Primary(mut primary) = acquire(dir.path(), &[]).unwrap() else { panic!("first is primary") };
        let real = std::fs::canonicalize(dir.path()).unwrap();
        let mut cut = std::os::unix::net::UnixStream::connect(socket_path(&real)).unwrap();
        cut.write_all(encode(&["cut".to_string()]).trim_end().as_bytes()).unwrap();
        drop(cut);
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(primary.activations.try_recv().is_err());
        let args = vec!["a b".to_string(), "\"q\"".to_string()];
        assert_eq!(decode(&encode(&args)).unwrap().args, args);
        assert!(decode("not json\n").is_none());
    }
}
