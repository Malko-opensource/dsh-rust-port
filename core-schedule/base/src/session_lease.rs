//! Cross-process ownership of a materialized Session, shared with both upstream stores.
use crate::{session_artifacts::session_dir, session_files::Header, wire::WireText};
use crate::digest::hex_sha256;
use std::{fmt, io, path::Path};

mod contract {
    include!("session_lease_contract.rs");
}

#[derive(Debug)]
pub enum LeaseError {
    Owned(String),
    Io(io::Error),
}
impl fmt::Display for LeaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Owned(id) => {
                let native =
                    crate::error_classes::port_errors_9433e41f428d::SessionAlreadyOwnedError(
                        &WireText::from(id.as_str()),
                    );
                f.write_str(&native.message_string())
            }
            Self::Io(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for LeaseError {}
impl From<io::Error> for LeaseError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
fn owned(id: &WireText) -> LeaseError {
    LeaseError::Owned(String::from_utf16_lossy(&id.0))
}

pub struct SessionWriteLease {
    held: Option<platform::Held>,
}
impl SessionWriteLease {
    pub fn acquire(directory: &Path, id: &WireText) -> Result<Self, LeaseError> {
        Ok(Self {
            held: Some(platform::acquire(directory, id)?),
        })
    }
    pub fn release(&mut self) -> io::Result<()> {
        match self.held.take() {
            Some(held) => platform::release(held),
            None => Ok(()),
        }
    }
}
impl Drop for SessionWriteLease {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

pub struct StoreWriteLease {
    artifact: SessionWriteLease,
    shared: SessionWriteLease,
}
pub(crate) fn shared_lease_root(database: &Path) -> io::Result<std::path::PathBuf> {
    let mut root = dunce::canonicalize(database)?.into_os_string();
    root.push(".session-locks");
    Ok(root.into())
}

impl StoreWriteLease {
    pub fn acquire(
        database: &Path,
        legacy_root: &Path,
        header: &Header,
    ) -> Result<Self, LeaseError> {
        let shared_root = shared_lease_root(database)?;
        let hash = hex_sha256(String::from_utf16_lossy(&header.id.0).as_bytes());
        let directory = session_dir(
            legacy_root,
            header.cwd.as_ref().map(|s| s.0.as_slice()),
            &header.id.0,
        )
        .map_err(io::Error::other)?;
        let mut shared =
            SessionWriteLease::acquire(&shared_root.join(hash), &header.id)?;
        match SessionWriteLease::acquire(&directory, &header.id) {
            Ok(artifact) => Ok(Self { artifact, shared }),
            Err(err) => match shared.release() {
                Ok(()) => Err(err),
                Err(cleanup) => Err(io::Error::other(format!(
                    "SQLite write ownership acquisition and rollback failed: {err}, {cleanup}"
                ))
                .into()),
            },
        }
    }
    pub fn release(&mut self) -> io::Result<()> {
        let artifact = self.artifact.release();
        let shared = self.shared.release();
        match (artifact, shared) {
            (Err(a), Err(b)) => Err(io::Error::other(format!(
                "SQLite write ownership release failed: {a}, {b}"
            ))),
            (a, b) => a.and(b),
        }
    }
}

#[cfg(unix)]
mod platform {
    use super::{contract, owned, LeaseError, WireText};
    use std::{
        fs::{self, File, OpenOptions},
        io,
        os::unix::{
            fs::{DirBuilderExt, MetadataExt},
            io::{AsRawFd, IntoRawFd},
        },
        path::Path,
    };
    pub type Held = File;
    pub fn acquire(directory: &Path, id: &WireText) -> Result<Held, LeaseError> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(contract::DIRECTORY_MODE)
            .create(directory)?;
        let path = directory.join(contract::LEASE_FILENAME);
        for _ in 0..contract::RETRIES {
            let file = OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .open(&path)?;
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
                let err = io::Error::last_os_error();
                if err.kind() == io::ErrorKind::WouldBlock {
                    return Err(owned(id));
                }
                return Err(err.into());
            }
            let held = file.metadata()?;
            match fs::metadata(&path) {
                Ok(now) if held.ino() == now.ino() && held.dev() == now.dev() => return Ok(file),
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
            release(file)?;
        }
        Err(owned(id))
    }
    pub fn release(held: Held) -> io::Result<()> {
        if unsafe { libc::close(held.into_raw_fd()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

#[cfg(windows)]
mod platform {
    use super::{contract, hex_sha256, owned, LeaseError, WireText};
    use std::{
        fs, io,
        os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle, OwnedHandle},
        path::Path,
        ptr,
    };
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{CreateSemaphoreW, ReleaseSemaphore, WaitForSingleObject},
    };
    pub type Held = OwnedHandle;
    pub fn acquire(directory: &Path, id: &WireText) -> Result<Held, LeaseError> {
        fs::create_dir_all(directory)?;
        let path = crate::profile_preflight::absolute(directory, contract::LEASE_FILENAME)
            .map_err(io::Error::other)?;
        let folded = path.to_string_lossy().to_lowercase();
        let name = format!(
            "{}{}",
            contract::SEMAPHORE_PREFIX,
            hex_sha256(folded.as_bytes())
        );
        let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let raw = unsafe {
            CreateSemaphoreW(
                ptr::null(),
                contract::INITIAL,
                contract::MAXIMUM,
                wide.as_ptr(),
            )
        };
        if raw.is_null() {
            return Err(io::Error::last_os_error().into());
        }
        let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
        match unsafe { WaitForSingleObject(raw, contract::WAIT_MS) } {
            contract::ACQUIRED => Ok(handle),
            contract::TIMED_OUT => Err(owned(id)),
            _ => Err(io::Error::last_os_error().into()),
        }
    }
    pub fn release(held: Held) -> io::Result<()> {
        let released =
            unsafe { ReleaseSemaphore(held.as_raw_handle(), contract::RELEASE, ptr::null_mut()) };
        let failure = (released == 0).then(io::Error::last_os_error);
        let closed = unsafe { CloseHandle(held.into_raw_handle()) };
        if let Some(error) = failure {
            return Err(error);
        }
        if closed == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}
