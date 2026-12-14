//! One completion port per generation. Each armed directory owns its buffer,
//! OVERLAPPED and file until its own completion packet has been dequeued.
use std::cell::UnsafeCell;
use std::collections::VecDeque;
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows_sys::Win32::Foundation::{
    ERROR_IO_PENDING, ERROR_NOTIFY_ENUM_DIR, INVALID_HANDLE_VALUE, WAIT_TIMEOUT,
};
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::Threading::INFINITE;
use windows_sys::Win32::System::IO::*;

pub(super) struct Port {
    handle: OwnedHandle,
    deferred: Mutex<VecDeque<Wake>>,
    close_error: Mutex<Option<String>>,
}
pub(super) enum Wake {
    Stop,
    Timer,
    Read(usize, io::Result<u32>),
}

impl Port {
    pub fn new() -> io::Result<Self> {
        let handle = unsafe { CreateIoCompletionPort(INVALID_HANDLE_VALUE, null_mut(), 0, 1) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            handle: unsafe { OwnedHandle::from_raw_handle(handle) },
            deferred: Mutex::default(),
            close_error: Mutex::default(),
        })
    }

    pub fn stop(&self) -> io::Result<()> {
        if unsafe { PostQueuedCompletionStatus(self.handle.as_raw_handle(), 0, 0, null()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    pub fn next(&self, timeout: Option<Duration>) -> io::Result<Wake> {
        if let Some(wake) = self.deferred.lock().unwrap().pop_front() {
            return Ok(wake);
        }
        self.receive(timeout)
    }

    // Exactly one owner consumes this port (first the opener, then the worker).
    // While retiring an installation, save completions for the remaining
    // readers. The OS can update its status block when the packet is dequeued.
    fn retire(&self, key: usize) -> io::Result<()> {
        let mut deferred = self.deferred.lock().unwrap();
        if let Some(i) = deferred
            .iter()
            .position(|w| matches!(w, Wake::Read(k, _) if *k == key))
        {
            deferred.remove(i);
            return Ok(());
        }
        loop {
            let wake = self.receive(None)?;
            if matches!(wake, Wake::Read(k, _) if k == key) {
                return Ok(());
            }
            deferred.push_back(wake);
        }
    }

    pub fn close_result(&self) -> Result<(), String> {
        self.close_error.lock().unwrap().take().map_or(Ok(()), Err)
    }

    fn receive(&self, timeout: Option<Duration>) -> io::Result<Wake> {
        let mut bytes = 0;
        let mut key = 0;
        let mut request = null_mut();
        let wait = timeout.map_or(INFINITE, |d| {
            d.as_nanos().div_ceil(1_000_000).min((INFINITE - 1) as u128) as u32
        });
        let result = unsafe {
            GetQueuedCompletionStatus(
                self.handle.as_raw_handle(),
                &mut bytes,
                &mut key,
                &mut request,
                wait,
            )
        };
        if result != 0 {
            return Ok(if request.is_null() {
                Wake::Stop
            } else {
                Wake::Read(key, Ok(bytes))
            });
        }
        let error = io::Error::last_os_error();
        if !request.is_null() {
            // An overflow asks the host to enumerate the directory again.
            let bytes = if error.raw_os_error() == Some(ERROR_NOTIFY_ENUM_DIR as i32) {
                Ok(0)
            } else {
                Err(error)
            };
            return Ok(Wake::Read(key, bytes));
        }
        if error.raw_os_error() == Some(WAIT_TIMEOUT as i32) {
            Ok(Wake::Timer)
        } else {
            Err(error)
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub(super) enum Action {
    Add,
    Remove,
    Modify,
}
pub(super) struct Record {
    pub path: PathBuf,
    pub action: Action,
}

const BUFFER_WORDS: usize = 16384;
struct Payload {
    request: OVERLAPPED,
    // DWORD aligned; 64 KiB is also supported by remote Windows filesystems.
    buffer: [u32; BUFFER_WORDS],
}

pub(super) struct DirectoryRead {
    port: Arc<Port>,
    key: usize,
    file: File,
    payload: Option<Box<UnsafeCell<Payload>>>,
    pending: bool,
}
// No kernel-visible allocation moves with this object. Only the kernel
// accesses an outstanding payload, until its completion packet is consumed.
unsafe impl Send for DirectoryRead {}

impl DirectoryRead {
    pub fn open(port: &Arc<Port>, key: usize, path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new()
            .access_mode(FILE_LIST_DIRECTORY)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED)
            .open(path)?;
        if !file.metadata()?.is_dir() {
            return Err(io::ErrorKind::NotADirectory.into());
        }
        if unsafe {
            CreateIoCompletionPort(file.as_raw_handle(), port.handle.as_raw_handle(), key, 0)
        }
        .is_null()
        {
            return Err(io::Error::last_os_error());
        }
        let mut read = Self {
            port: port.clone(),
            key,
            file,
            payload: Some(Box::new(UnsafeCell::new(Payload {
                request: OVERLAPPED::default(),
                buffer: [0; BUFFER_WORDS],
            }))),
            pending: false,
        };
        read.arm()?;
        Ok(read)
    }

    fn arm(&mut self) -> io::Result<()> {
        let p = self.payload.as_ref().unwrap().get();
        let result = unsafe {
            (*p).request = OVERLAPPED::default();
            ReadDirectoryChangesW(
                self.file.as_raw_handle(),
                (&raw mut (*p).buffer).cast(),
                (BUFFER_WORDS * size_of::<u32>()) as u32,
                0,
                FILE_NOTIFY_CHANGE_FILE_NAME
                    | FILE_NOTIFY_CHANGE_DIR_NAME
                    | FILE_NOTIFY_CHANGE_SIZE
                    | FILE_NOTIFY_CHANGE_ATTRIBUTES
                    | FILE_NOTIFY_CHANGE_LAST_WRITE
                    | FILE_NOTIFY_CHANGE_CREATION
                    | FILE_NOTIFY_CHANGE_SECURITY,
                null_mut(),
                &raw mut (*p).request,
                None,
            )
        };
        if result == 0 {
            let err = io::Error::last_os_error();
            if err.raw_os_error() != Some(ERROR_IO_PENDING as i32) {
                return Err(err);
            }
        }
        self.pending = true;
        Ok(())
    }

    /// A read on a deleted directory can fail with ACCESS_DENIED after a
    /// different directory has already been created under the same name.
    pub fn still_names(&self, path: &Path) -> io::Result<bool> {
        fn identity(file: &File) -> io::Result<(u32, u32, u32)> {
            let mut data = BY_HANDLE_FILE_INFORMATION::default();
            if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut data) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok((
                data.dwVolumeSerialNumber,
                data.nFileIndexHigh,
                data.nFileIndexLow,
            ))
        }
        let named = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)?;
        Ok(identity(&named)? == identity(&self.file)?)
    }

    pub fn completed(&mut self, bytes: io::Result<u32>) -> io::Result<Option<Vec<Record>>> {
        self.pending = false;
        let count = bytes? as usize;
        let p = self.payload.as_ref().unwrap().get();
        let data = unsafe {
            std::slice::from_raw_parts(
                (&raw const (*p).buffer).cast(),
                BUFFER_WORDS * size_of::<u32>(),
            )
        };
        let result = if count == 0 {
            None
        } else {
            Some(decode(
                data.get(..count).ok_or(io::ErrorKind::InvalidData)?,
            )?)
        };
        self.arm()?;
        Ok(result)
    }
}

impl Drop for DirectoryRead {
    fn drop(&mut self) {
        if self.pending {
            let p = self.payload.as_ref().unwrap().get();
            unsafe { CancelIoEx(self.file.as_raw_handle(), &raw const (*p).request) };
            if let Err(error) = self.port.retire(self.key) {
                // Even an unusable completion port does not prove the driver
                // has released these addresses. Preserve them on this OS error.
                std::mem::forget(self.payload.take());
                self.port
                    .close_error
                    .lock()
                    .unwrap()
                    .get_or_insert_with(|| error.to_string());
            }
        }
    }
}

fn decode(mut data: &[u8]) -> io::Result<Vec<Record>> {
    let mut records = Vec::new();
    loop {
        let header = data.get(..12).ok_or(io::ErrorKind::InvalidData)?;
        let word = |i| u32::from_le_bytes(header[i..i + 4].try_into().unwrap());
        let next = word(0) as usize;
        let action = match word(4) {
            FILE_ACTION_ADDED | FILE_ACTION_RENAMED_NEW_NAME => Action::Add,
            FILE_ACTION_REMOVED | FILE_ACTION_RENAMED_OLD_NAME => Action::Remove,
            FILE_ACTION_MODIFIED => Action::Modify,
            _ => return Err(io::ErrorKind::InvalidData.into()),
        };
        let len = word(8) as usize;
        if len == 0 || len % 2 != 0 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let end = 12usize.checked_add(len).ok_or(io::ErrorKind::InvalidData)?;
        let name = data.get(12..end).ok_or(io::ErrorKind::InvalidData)?;
        let units: Vec<_> = name
            .chunks_exact(2)
            .map(|x| u16::from_le_bytes([x[0], x[1]]))
            .collect();
        let path = PathBuf::from(OsString::from_wide(&units));
        if path.file_name() != Some(path.as_os_str()) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        records.push(Record { path, action });
        if next == 0 {
            return Ok(records);
        }
        if next < end {
            return Err(io::ErrorKind::InvalidData.into());
        }
        data = data.get(next..).ok_or(io::ErrorKind::InvalidData)?;
    }
}
