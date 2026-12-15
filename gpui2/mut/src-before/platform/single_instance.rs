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
    let lock = File::options().create(true).truncate(false).write(true).open(data.join("single-instance.lock"))?;
    let socket = socket_path(data);
    match lock.try_lock() {
        Ok(()) => {
            // A crashed owner leaves its socket file behind; the lock says it is gone.
            let _ = std::fs::remove_file(&socket);
            let listener = UnixListener::bind(&socket)?;
            let (sender, activations) = mpsc::unbounded_channel();
            std::thread::Builder::new().name("dsh-single-instance".into()).spawn(move || {
                for stream in listener.incoming() {
                    let Ok(stream) = stream else { continue };
                    let mut line = String::new();
                    if io::BufReader::new(stream).read_line(&mut line).is_ok() {
                        if let Some(activation) = decode(&line) {
                            if sender.send(activation).is_err() {
                                break;
                            }
                        }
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
    fn activation_lines_round_trip_and_reject_garbage() {
        let args = vec!["a b".to_string(), "\"q\"".to_string()];
        assert_eq!(decode(&encode(&args)).unwrap().args, args);
        assert!(decode("not json\n").is_none());
    }
}
