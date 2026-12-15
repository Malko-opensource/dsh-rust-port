//! One running shell per profile (the Tauri shell's
//! `tauri-plugin-single-instance`). Toolkit-free.
//!
//! The first process takes an exclusive lock on `<data>/single-instance.lock`
//! and listens on a Unix socket; a later process finds the lock taken, sends
//! its arguments over the socket (one JSON line) and exits. The first process
//! receives them as [`Activation`]s and brings its window forward
//! (`model::deep_link::route_launch`; a link in the arguments only focuses,
//! as Electron's `second-instance` does).
//!
//! That is macOS and Linux. Windows uses a named mutex (`Local\dsh-gpui-<hash>`,
//! per logon session) and a named pipe (`\\.\pipe\dsh-gpui-<hash>`, local
//! clients only) under the same hash of the canonical data directory; the
//! pipe carries the same JSON line.
use std::io;
#[cfg(unix)]
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
#[cfg(unix)]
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
    /// The named mutex, held for the process's lifetime.
    #[cfg(windows)]
    _mutex: std::os::windows::io::OwnedHandle,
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
    std::env::temp_dir().join(format!("dsh-gpui-{}.sock", profile_hash(data)))
}

/// The per-profile name part (a hash of the canonical data directory).
pub fn profile_hash(data: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// The Windows mutex and pipe names for a profile's data directory.
pub fn windows_names(data: &Path) -> (String, String) {
    let hash = profile_hash(data);
    (format!("Local\\dsh-gpui-{hash}"), format!("\\\\.\\pipe\\dsh-gpui-{hash}"))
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

/// Take the profile, or hand `args` to the process that has it (Windows:
/// a named mutex says who owns it, a named pipe carries the line).
#[cfg(windows)]
pub fn acquire(data: &Path, args: &[String]) -> io::Result<Instance> {
    use std::os::windows::io::{FromRawHandle, OwnedHandle};
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    std::fs::create_dir_all(data)?;
    let data = &dunce::canonicalize(data)?;
    let (mutex_name, pipe_name) = windows_names(data);
    let wide_mutex = windows::wide(&mutex_name);
    // SAFETY: a NUL-terminated name and no security attributes.
    let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, wide_mutex.as_ptr()) };
    // Read before any other call can overwrite it.
    let already = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if mutex.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a fresh handle owned by nobody else.
    let mutex = unsafe { OwnedHandle::from_raw_handle(mutex as _) };
    if already {
        drop(mutex);
        windows::send(&pipe_name, args)?;
        return Ok(Instance::Secondary);
    }
    let (sender, activations) = mpsc::unbounded_channel();
    windows::serve(pipe_name, sender)?;
    Ok(Instance::Primary(Primary { _mutex: mutex, socket: None, activations }))
}

#[cfg(windows)]
mod windows {
    use super::{Activation, MAX_LINE, MAX_READERS, decode, encode};
    use std::io::{self, Write};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use tokio::sync::mpsc;
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_BROKEN_PIPE, ERROR_IO_PENDING, ERROR_MORE_DATA, ERROR_NO_DATA, ERROR_PIPE_CONNECTED, GetLastError, HANDLE,
        INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FlushFileBuffers, PIPE_ACCESS_INBOUND, ReadFile,
    };
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
    use windows_sys::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE,
        PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
    };
    use windows_sys::Win32::System::Threading::{CreateEventW, ResetEvent, WaitForSingleObject};

    /// How long one client may take to send its line.
    const READ_WAIT_MS: u32 = 2000;
    /// How long a later launch waits for the owner to read its line.
    const DELIVERY_WAIT_MS: u64 = 5000;
    /// How often the accept loop checks whether the owner still listens.
    const ACCEPT_POLL_MS: u32 = 500;

    pub(super) fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// A handle closed on drop.
    struct Handle(HANDLE);
    // SAFETY: kernel handles may be used from any thread.
    unsafe impl Send for Handle {}
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: owned, closed once.
            unsafe { CloseHandle(self.0) };
        }
    }

    fn event() -> io::Result<Handle> {
        // SAFETY: an unnamed manual-reset event.
        let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        if event.is_null() { Err(io::Error::last_os_error()) } else { Ok(Handle(event)) }
    }

    /// The later launch: open the owner's pipe (retry ~2 s while the owner
    /// is still creating it or another client holds the instance), write one
    /// line and wait until the owner has read it. Closing right after the write
    /// could lose the line: an instance the owner has not called
    /// ConnectNamedPipe on yet fails that call with ERROR_NO_DATA once the client
    /// is gone. Electron's second instance (the original's
    /// `requestSingleInstanceLock`) likewise waits for the owner's answer.
    /// The owner normally ends the wait itself (its reader gives up after
    /// READ_WAIT_MS and disconnects); DELIVERY_WAIT_MS bounds it for an owner
    /// that is alive but not serving. As on Unix, a written line counts as
    /// sent: the flush's result is not an error (it also fails when the owner
    /// disconnects right after reading).
    pub(super) fn send(pipe: &str, args: &[String]) -> io::Result<()> {
        use std::os::windows::io::AsRawHandle;
        let mut last = None;
        for _ in 0..40 {
            match std::fs::OpenOptions::new().write(true).open(pipe) {
                Ok(mut stream) => {
                    stream.write_all(encode(args).as_bytes())?;
                    let (done, flushed) = std::sync::mpsc::channel();
                    let waiter = std::thread::Builder::new().name("dsh-single-instance-send".into()).spawn(move || {
                        // SAFETY: a valid handle owned by `stream`, which this thread keeps open.
                        unsafe { FlushFileBuffers(stream.as_raw_handle() as HANDLE) };
                        let _ = done.send(());
                    });
                    if waiter.is_ok() {
                        let _ = flushed.recv_timeout(std::time::Duration::from_millis(DELIVERY_WAIT_MS));
                    }
                    return Ok(());
                }
                Err(error) => last = Some(error),
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        Err(last.unwrap_or_else(|| io::Error::other("the running shell does not answer")))
    }

    /// One pipe instance waiting for a client.
    fn instance(pipe: &[u16], first: bool) -> io::Result<Handle> {
        let mode = PIPE_ACCESS_INBOUND | FILE_FLAG_OVERLAPPED | if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { 0 };
        // SAFETY: a NUL-terminated name; default security (the creator and
        // administrators may write, others may only read).
        let handle = unsafe {
            CreateNamedPipeW(
                pipe.as_ptr(),
                mode,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                0,
                MAX_LINE as u32,
                0,
                std::ptr::null(),
            )
        };
        if handle == INVALID_HANDLE_VALUE { Err(io::Error::last_os_error()) } else { Ok(Handle(handle)) }
    }

    /// Wait for a client on `pipe`; `Ok(false)` when the owner stopped listening.
    fn connect(pipe: &Handle, sender: &mpsc::UnboundedSender<Activation>) -> io::Result<bool> {
        let event = event()?;
        // SAFETY: zeroed OVERLAPPED is valid; it outlives the operation (we wait or cancel below).
        let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        overlapped.hEvent = event.0;
        // SAFETY: a valid pipe handle and OVERLAPPED.
        if unsafe { ConnectNamedPipe(pipe.0, &mut overlapped) } != 0 {
            return Ok(true);
        }
        match unsafe { GetLastError() } {
            ERROR_PIPE_CONNECTED => return Ok(true),
            // A client connected, wrote and closed before this call: what it
            // wrote is still in the pipe, so read it.
            ERROR_NO_DATA => return Ok(true),
            ERROR_IO_PENDING => {}
            _ => return Err(io::Error::last_os_error()),
        }
        loop {
            // SAFETY: a valid event handle.
            if unsafe { WaitForSingleObject(event.0, ACCEPT_POLL_MS) } == WAIT_OBJECT_0 {
                let mut transferred = 0;
                // SAFETY: the operation completed on this OVERLAPPED.
                let ok = unsafe { GetOverlappedResult(pipe.0, &overlapped, &mut transferred, 0) } != 0;
                return if ok { Ok(true) } else { Err(io::Error::last_os_error()) };
            }
            if sender.is_closed() {
                cancel(pipe, &overlapped);
                return Ok(false);
            }
        }
    }

    /// Cancel a pending operation and wait until the system is done with the OVERLAPPED.
    fn cancel(pipe: &Handle, overlapped: &OVERLAPPED) {
        let mut transferred = 0;
        // SAFETY: the OVERLAPPED belongs to a pending operation on this handle.
        unsafe {
            CancelIoEx(pipe.0, overlapped);
            GetOverlappedResult(pipe.0, overlapped, &mut transferred, 1);
        }
    }

    /// Read one line, bounded in size and time; only a complete line counts.
    fn read_line(pipe: &Handle) -> Option<String> {
        let event = event().ok()?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(READ_WAIT_MS as u64);
        let mut line = Vec::new();
        let mut buffer = [0u8; 4096];
        loop {
            // SAFETY: zeroed OVERLAPPED is valid; we wait for or cancel the read before it drops.
            let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
            // A completed earlier read left the manual-reset event signalled.
            // SAFETY: a valid event handle.
            unsafe { ResetEvent(event.0) };
            overlapped.hEvent = event.0;
            let mut read = 0u32;
            // SAFETY: the buffer and OVERLAPPED outlive the read.
            let started = unsafe { ReadFile(pipe.0, buffer.as_mut_ptr(), buffer.len() as u32, &mut read, &mut overlapped) } != 0;
            if !started {
                match unsafe { GetLastError() } {
                    ERROR_IO_PENDING => {
                        let left = deadline.saturating_duration_since(std::time::Instant::now()).as_millis() as u32;
                        // SAFETY: a valid event handle.
                        if unsafe { WaitForSingleObject(event.0, left) } != WAIT_OBJECT_0 {
                            cancel(pipe, &overlapped);
                            return None;
                        }
                        // SAFETY: the read completed on this OVERLAPPED.
                        if unsafe { GetOverlappedResult(pipe.0, &overlapped, &mut read, 0) } == 0
                            && unsafe { GetLastError() } != ERROR_MORE_DATA
                        {
                            return None;
                        }
                    }
                    ERROR_MORE_DATA => {}
                    ERROR_BROKEN_PIPE => return None,
                    _ => return None,
                }
            }
            if read == 0 {
                return None;
            }
            line.extend_from_slice(&buffer[..read as usize]);
            if let Some(end) = line.iter().position(|b| *b == b'\n') {
                line.truncate(end + 1);
                return String::from_utf8(line).ok();
            }
            if line.len() as u64 >= MAX_LINE {
                return None;
            }
        }
    }

    /// Accept clients on a thread of its own until the owner stops listening.
    pub(super) fn serve(pipe: String, sender: mpsc::UnboundedSender<Activation>) -> io::Result<()> {
        let name = wide(&pipe);
        // The first instance proves the name is ours (FILE_FLAG_FIRST_PIPE_INSTANCE).
        let mut next = Some(instance(&name, true)?);
        let readers = Arc::new(AtomicUsize::new(0));
        std::thread::Builder::new().name("dsh-single-instance".into()).spawn(move || {
            loop {
                let pipe = match next.take().map_or_else(|| instance(&name, false), Ok) {
                    Ok(pipe) => pipe,
                    Err(_) => {
                        if sender.is_closed() {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        continue;
                    }
                };
                match connect(&pipe, &sender) {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(_) => continue,
                }
                // Bounded readers, as on Unix: a burst beyond the limit is dropped.
                if readers.fetch_add(1, Ordering::AcqRel) >= MAX_READERS {
                    readers.fetch_sub(1, Ordering::AcqRel);
                    // SAFETY: a connected pipe instance.
                    unsafe { DisconnectNamedPipe(pipe.0) };
                    continue;
                }
                let slot = readers.clone();
                let reader_sender = sender.clone();
                let spawned = std::thread::Builder::new().name("dsh-single-instance-read".into()).spawn(move || {
                    if let Some(activation) = read_line(&pipe).as_deref().and_then(decode) {
                        let _ = reader_sender.send(activation);
                    }
                    // SAFETY: a connected pipe instance, closed by `Handle`'s drop after this.
                    unsafe { DisconnectNamedPipe(pipe.0) };
                    slot.fetch_sub(1, Ordering::AcqRel);
                });
                if spawned.is_err() {
                    readers.fetch_sub(1, Ordering::AcqRel);
                }
                if sender.is_closed() {
                    break;
                }
            }
        })?;
        Ok(())
    }
}

#[cfg(not(any(unix, windows)))]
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

#[cfg(test)]
mod name_tests {
    use super::*;

    #[test]
    fn windows_names_are_per_profile_and_well_formed() {
        let (mutex, pipe) = windows_names(Path::new("C:/Users/a/profile"));
        let hash = profile_hash(Path::new("C:/Users/a/profile"));
        assert_eq!(mutex, format!("Local\\dsh-gpui-{hash}"));
        assert_eq!(pipe, format!("\\\\.\\pipe\\dsh-gpui-{hash}"));
        assert!(mutex.starts_with("Local\\") && pipe.starts_with(r"\\.\pipe\"));
        assert_ne!(windows_names(Path::new("C:/Users/b/profile")).0, mutex);
        assert!(socket_path(Path::new("/p")).to_string_lossy().ends_with(&format!("dsh-gpui-{}.sock", profile_hash(Path::new("/p")))));
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;
    use std::io::Write;

    fn next(primary: &mut Primary) -> Option<Activation> {
        for _ in 0..500 {
            if let Ok(activation) = primary.activations.try_recv() {
                return Some(activation);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        None
    }

    /// A raw client, as `send` opens one: the owner creates the next pipe
    /// instance only after the previous one connected, so retry while all
    /// instances are busy (ERROR_PIPE_BUSY).
    fn open_client(pipe: &str) -> std::fs::File {
        for _ in 0..100 {
            match std::fs::OpenOptions::new().write(true).open(pipe) {
                Ok(file) => return file,
                Err(error) if error.raw_os_error() == Some(231) => std::thread::sleep(std::time::Duration::from_millis(20)),
                Err(error) => panic!("open {pipe}: {error}"),
            }
        }
        panic!("open {pipe}: all pipe instances stayed busy")
    }

    #[test]
    fn a_second_launch_hands_its_arguments_to_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let Instance::Primary(mut primary) = acquire(dir.path(), &[]).unwrap() else { panic!("first is primary") };
        let args = vec!["dsh://open".to_string(), "한글 path".to_string()];
        assert!(matches!(acquire(dir.path(), &args).unwrap(), Instance::Secondary));
        assert_eq!(next(&mut primary).expect("delivered").args, args);
        // A silent client, then a cut line: neither blocks nor counts.
        let (_, pipe) = windows_names(&dunce::canonicalize(dir.path()).unwrap());
        let _silent = open_client(&pipe);
        let mut cut = open_client(&pipe);
        cut.write_all(b"[\"cut\"]").unwrap();
        drop(cut);
        assert!(matches!(acquire(dir.path(), &["again".to_string()]).unwrap(), Instance::Secondary));
        assert_eq!(next(&mut primary).expect("delivered despite the others").args, ["again"]);
        // The owner gone, the next launch owns the profile.
        drop(primary);
        std::thread::sleep(std::time::Duration::from_millis(700));
        assert!(matches!(acquire(dir.path(), &[]).unwrap(), Instance::Primary(_)));
    }
}
