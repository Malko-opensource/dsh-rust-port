#![allow(dead_code)]
use std::io::{Read, Write}; use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering}; use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
/// Shutdown state shared by one owned pipe transport's halves.
struct TransportControl {
    shut: AtomicBool,
    in_flight: AtomicUsize,
    /// Cancels I/O blocked on the owned handle; safe to repeat.
    interrupt: Box<dyn Fn() + Send + Sync>,
    /// Closes the owned handle once in-flight I/O has returned, so the peer sees a
    /// disconnect even while the transport's halves are still referenced (`socket.destroy`).
    release: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl TransportControl {
    fn guard<T>(&self, op: impl FnOnce() -> std::io::Result<T>) -> std::io::Result<T> {
        let closed = || {
            std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "Windows pipe transport is closed",
            )
        };
        if self.shut.load(Ordering::SeqCst) {
            return Err(closed());
        }
        self.in_flight.fetch_add(1, Ordering::SeqCst);
        let outcome = if self.shut.load(Ordering::SeqCst) {
            Err(closed())
        } else {
            op()
        };
        self.in_flight.fetch_sub(1, Ordering::SeqCst);
        if self.shut.load(Ordering::SeqCst) {
            // The last operation to leave a shut transport completes its pending release.
            self.release_if_drained();
            return Err(closed());
        }
        outcome
    }

    /// Run the pending release once the transport is shut and no I/O is in flight. `shut`
    /// is set before any caller checks, and `guard` re-checks it after entering, so no
    /// operation can start on the handle once the count was seen at zero.
    fn release_if_drained(&self) {
        if !self.shut.load(Ordering::SeqCst) || self.in_flight.load(Ordering::SeqCst) > 0 {
            return;
        }
        let release = self.release.lock().expect("transport release").take();
        if let Some(release) = release {
            release();
        }
    }
}

/// Lasting shutdown of an owned pipe transport (`socket.destroy`): every later
/// read and write fails, and I/O already blocked is interrupted until it returns,
/// so a shutdown racing between two operations cannot leave the next one blocked.
#[derive(Clone)]
pub struct PipeShutdown {
    control: Arc<TransportControl>,
}

impl PipeShutdown {
    pub fn shutdown(&self) {
        if self.control.shut.swap(true, Ordering::SeqCst) {
            return;
        }
        (self.control.interrupt)();
        let control = Arc::clone(&self.control);
        std::thread::spawn(move || {
            let until = Instant::now() + Duration::from_secs(30);
            while control.in_flight.load(Ordering::SeqCst) > 0 && Instant::now() < until {
                (control.interrupt)();
                std::thread::sleep(Duration::from_millis(5));
            }
            // Never close a handle under I/O that has not returned: if some is still in
            // flight, the last operation to return completes the release instead.
            control.release_if_drained();
        });
    }

    pub fn is_shut(&self) -> bool {
        self.control.shut.load(Ordering::SeqCst)
    }
}

/// The read half of an owned pipe transport.
pub struct PipeReader {
    inner: Box<dyn Read + Send>,
    control: Arc<TransportControl>,
}

impl Read for PipeReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let inner = &mut self.inner;
        self.control.guard(|| inner.read(buf))
    }
}

/// The write half of an owned pipe transport.
pub struct PipeWriter {
    inner: Box<dyn Write + Send>,
    control: Arc<TransportControl>,
}

impl Write for PipeWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let inner = &mut self.inner;
        self.control.guard(|| inner.write(buf))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        let inner = &mut self.inner;
        self.control.guard(|| inner.flush())
    }
}

/// Wrap owned stream halves and a repeatable interrupt into one transport.
pub fn pipe_transport(
    reader: impl Read + Send + 'static,
    writer: impl Write + Send + 'static,
    interrupt: impl Fn() + Send + Sync + 'static,
) -> (PipeReader, PipeWriter, PipeShutdown) {
    pipe_transport_releasing(reader, writer, interrupt, || {})
}

/// [`pipe_transport`] with `release`, run once by the first shutdown after in-flight I/O
/// returned: it closes the underlying handle.
pub fn pipe_transport_releasing(
    reader: impl Read + Send + 'static,
    writer: impl Write + Send + 'static,
    interrupt: impl Fn() + Send + Sync + 'static,
    release: impl FnOnce() + Send + 'static,
) -> (PipeReader, PipeWriter, PipeShutdown) {
    let control = Arc::new(TransportControl {
        shut: AtomicBool::new(false),
        in_flight: AtomicUsize::new(0),
        interrupt: Box::new(interrupt),
        release: Mutex::new(Some(Box::new(release))),
    });
    (
        PipeReader {
            inner: Box::new(reader),
            control: Arc::clone(&control),
        },
        PipeWriter {
            inner: Box::new(writer),
            control: Arc::clone(&control),
        },
        PipeShutdown { control },
    )
}

/// Whether `endpoint` names a local named pipe (`\\.\pipe\<name>`, no further separators).
pub fn is_local_pipe_name(endpoint: &str) -> bool {
    endpoint
        .strip_prefix(r"\\.\pipe\")
        .is_some_and(|name| !name.is_empty() && !name.contains(['\\', '/', '\0']))
}

/// Open the helper's named pipe for overlapped (duplex) I/O; refuses other namespaces and
/// any handle that is not a pipe before writing. Use the handle only through [`owned_pipe`]:
/// overlapped handles need per-operation `OVERLAPPED` state.
///
/// # Errors
/// Invalid endpoint, open failure, or a non-pipe handle.
#[cfg(windows)]
pub fn connect_pipe(endpoint: &str) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileType, FILE_FLAG_OVERLAPPED, FILE_TYPE_PIPE,
    };
    if !is_local_pipe_name(endpoint) {
        return Err(std::io::Error::other(
            "Windows helper announced a non-pipe endpoint",
        ));
    }
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(FILE_FLAG_OVERLAPPED)
        .open(endpoint)?;
    // SAFETY: the handle is owned by `file` and valid for this call.
    if unsafe { GetFileType(file.as_raw_handle() as _) } != FILE_TYPE_PIPE {
        return Err(std::io::Error::other(
            "Windows helper endpoint is not a named pipe",
        ));
    }
    Ok(file)
}

/// Overlapped I/O on a pipe handle opened with `FILE_FLAG_OVERLAPPED`: a pending read on
/// one half does not serialize a write on the other, unlike synchronous handle I/O.
#[cfg(windows)]
mod overlapped {
    use std::fs::File;
    use std::os::windows::io::AsRawHandle;
    use std::sync::Arc;

    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_BROKEN_PIPE, ERROR_HANDLE_EOF, ERROR_IO_PENDING,
        ERROR_PIPE_NOT_CONNECTED, HANDLE,
    };
    use windows_sys::Win32::Storage::FileSystem::{ReadFile, WriteFile};
    use windows_sys::Win32::System::Threading::CreateEventW;
    use windows_sys::Win32::System::IO::{GetOverlappedResult, OVERLAPPED};

    /// A manual-reset event owned by one half; each half has its own.
    struct Event(HANDLE);
    // SAFETY: an event handle may be used and closed from any thread.
    unsafe impl Send for Event {}
    impl Drop for Event {
        fn drop(&mut self) {
            // SAFETY: the event was created by `Half::new` and is closed once.
            unsafe { CloseHandle(self.0) };
        }
    }

    /// The pipe handle: halves use the raw value inside the transport's in-flight guard;
    /// `release` closes it by dropping the file.
    pub(super) struct PipeHandle {
        pub(super) raw: usize,
        pub(super) file: std::sync::Mutex<Option<File>>,
    }

    impl PipeHandle {
        pub(super) fn new(file: File) -> Self {
            Self {
                raw: file.as_raw_handle() as usize,
                file: std::sync::Mutex::new(Some(file)),
            }
        }
    }

    pub(super) struct Half {
        handle: Arc<PipeHandle>,
        event: Event,
    }

    impl Half {
        pub(super) fn new(handle: Arc<PipeHandle>) -> std::io::Result<Self> {
            // SAFETY: default security, manual reset, initially unsignaled, unnamed.
            let event = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
            if event.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            Ok(Self {
                handle,
                event: Event(event),
            })
        }

        /// Issue one overlapped operation and wait for its completion. `CancelIoEx` on the
        /// handle completes it with `ERROR_OPERATION_ABORTED`.
        fn complete(
            &mut self,
            start: impl FnOnce(HANDLE, *mut OVERLAPPED) -> i32,
            eof_is_zero: bool,
        ) -> std::io::Result<usize> {
            if self
                .handle
                .file
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .is_none()
            {
                return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
            }
            let handle = self.handle.raw as HANDLE;
            // SAFETY: OVERLAPPED is plain data; all-zero is its documented initial state.
            let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
            overlapped.hEvent = self.event.0;
            let eof = |code: u32| {
                eof_is_zero
                    && matches!(
                        code,
                        ERROR_BROKEN_PIPE | ERROR_HANDLE_EOF | ERROR_PIPE_NOT_CONNECTED
                    )
            };
            if start(handle, &mut overlapped) == 0 {
                // SAFETY: reads the calling thread's last error.
                let code = unsafe { GetLastError() };
                if eof(code) {
                    return Ok(0);
                }
                if code != ERROR_IO_PENDING {
                    return Err(std::io::Error::from_raw_os_error(code as i32));
                }
            }
            let mut transferred = 0u32;
            // SAFETY: `overlapped` and the caller's buffer outlive the operation: this call
            // waits (bWait = TRUE) until the operation completes or is cancelled.
            if unsafe { GetOverlappedResult(handle, &overlapped, &mut transferred, 1) } == 0 {
                // SAFETY: reads the calling thread's last error.
                let code = unsafe { GetLastError() };
                if eof(code) {
                    return Ok(0);
                }
                return Err(std::io::Error::from_raw_os_error(code as i32));
            }
            Ok(transferred as usize)
        }
    }

    impl std::io::Read for Half {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
            let ptr = buf.as_mut_ptr();
            // SAFETY: `ptr` is valid for `len` bytes until `complete` returns.
            self.complete(
                |handle, overlapped| unsafe {
                    ReadFile(handle, ptr, len, std::ptr::null_mut(), overlapped)
                },
                true,
            )
        }
    }

    impl std::io::Write for Half {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            let len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
            let ptr = buf.as_ptr();
            // SAFETY: `ptr` is valid for `len` bytes until `complete` returns.
            self.complete(
                |handle, overlapped| unsafe {
                    WriteFile(handle, ptr, len, std::ptr::null_mut(), overlapped)
                },
                false,
            )
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}

/// Own an opened pipe (from [`connect_pipe`]) as a transport. Both halves issue overlapped
/// I/O with their own event, so a pending read never blocks a write. The interrupt cancels
/// I/O pending on the handle (`CancelIoEx`), and [`PipeShutdown`] repeats it until in-flight
/// operations return, then closes the handle so the shared service sees the disconnect
/// even while the channel is still referenced.
///
/// # Errors
/// Event creation failures.
#[cfg(windows)]
pub fn owned_pipe(file: std::fs::File) -> std::io::Result<(PipeReader, PipeWriter, PipeShutdown)> {
    let handle = Arc::new(overlapped::PipeHandle::new(file));
    let reader = overlapped::Half::new(Arc::clone(&handle))?;
    let writer = overlapped::Half::new(Arc::clone(&handle))?;
    let (interrupting, releasing) = (Arc::clone(&handle), handle);
    Ok(pipe_transport_releasing(
        reader,
        writer,
        move || {
            // Cancel under the lock that `release` takes the file with, and only while the
            // file is still owned: the handle value cannot be closed (and reused) meanwhile.
            let file = interrupting
                .file
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(file) = file.as_ref() {
                use std::os::windows::io::AsRawHandle;
                // SAFETY: `file` is open while the guard is held; CancelIoEx only cancels
                // I/O pending on it.
                unsafe {
                    windows_sys::Win32::System::IO::CancelIoEx(
                        file.as_raw_handle() as _,
                        std::ptr::null(),
                    );
                }
            }
        },
        move || {
            drop(
                releasing
                    .file
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .take(),
            );
        },
    ))
}

