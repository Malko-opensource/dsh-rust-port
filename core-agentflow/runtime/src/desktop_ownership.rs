//! Installer and desktop profile paths and the shared short-lived preparation lock.
#[path = "desktop_ownership_contract.rs"]
mod contract;
use crate::atomic_write;
use same_file::Handle;
use std::{
    fs::{self, File, TryLockError},
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
};

pub struct DesktopPaths {
    pub profile: PathBuf,
    pub lock: PathBuf,
}
impl DesktopPaths {
    pub fn from_home(home: &Path) -> Self {
        let joined = contract::profile(home);
        let mut profile = PathBuf::new();
        for part in joined.components() {
            match part {
                Component::CurDir => {}
                Component::ParentDir if profile.file_name().is_some() => {
                    profile.pop();
                }
                Component::ParentDir if profile.has_root() => {}
                c => profile.push(c.as_os_str()),
            }
        }
        let lock = profile.join(contract::LOCK_NAME);
        Self { profile, lock }
    }
    pub fn resolve(
        home: Option<&Path>,
        os_home: &Path,
        env_home: Option<&Path>,
    ) -> Result<Self, String> {
        match home {
            Some(path) => Ok(Self::from_home(path)),
            None => Ok(Self::from_home(&crate::home_paths::resolve_home(
                os_home, None, env_home,
            )?)),
        }
    }
}
fn error(path: &Path, e: io::Error) -> String {
    format!("{}: {e}", path.display())
}
// Number.parseInt(text.trim(), 10) accepts a signed decimal prefix. Only a
// positive pid accepted by Node's signal-zero probe can establish a dead owner.
fn owner(bytes: &[u8]) -> Option<u32> {
    let units: Vec<u16> = String::from_utf8_lossy(bytes).encode_utf16().collect();
    let text = crate::js_text::trim(&units);
    let digits = text.strip_prefix(&[43]).unwrap_or(text);
    let mut value = 0u32;
    for &c in digits.iter().take_while(|c| (48..=57).contains(*c)) {
        value = value.checked_mul(10)?.checked_add(u32::from(c) - 48)?;
    }
    (value > 0 && value <= i32::MAX as u32).then_some(value)
}
fn regular(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path).map_err(|e| error(path, e))?;
    if !meta.file_type().is_file() {
        return Err(contract::INVALID.into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err(contract::INVALID.into());
        }
    }
    Ok(())
}
#[cfg(not(windows))]
fn same(held: &Handle, path: &Path) -> Result<bool, String> {
    regular(path)?;
    Ok(held == &Handle::from_path(path).map_err(|e| error(path, e))?)
}
fn read_existing(path: &Path) -> Result<File, String> {
    regular(path)?;
    let mut opts = File::options();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    opts.open(path).map_err(|e| error(path, e))
}
#[cfg(windows)]
fn remove_owned(held: &Handle, path: &Path) -> Result<(), String> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::{
        FileDispositionInfo, SetFileInformationByHandle, DELETE, FILE_DISPOSITION_INFO,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
    };
    regular(path)?;
    let file = File::options()
        .read(true)
        .access_mode(DELETE | FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|e| error(path, e))?;
    let candidate = Handle::from_file(file).map_err(|e| error(path, e))?;
    if held != &candidate {
        return Err(contract::ACTIVE.into());
    }
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    let ok = unsafe {
        SetFileInformationByHandle(
            candidate.as_file().as_raw_handle(),
            FileDispositionInfo,
            std::ptr::from_ref(&disposition).cast(),
            std::mem::size_of_val(&disposition) as u32,
        )
    };
    if ok == 0 {
        return Err(error(path, io::Error::last_os_error()));
    }
    Ok(())
}
#[cfg(not(windows))]
fn remove_owned(held: &Handle, path: &Path) -> Result<(), String> {
    if !same(held, path)? {
        return Err(contract::ACTIVE.into());
    }
    fs::remove_file(path).map_err(|e| error(path, e))
}
fn reclaim(path: &Path) -> Result<(), String> {
    let mut file = read_existing(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(|e| error(path, e))?;
    if !owner(&bytes).is_some_and(atomic_write::exited) {
        return Err(contract::ACTIVE.into());
    }
    // Only one native reclaimer can remove this stale inode. A subsequently
    // published lock must survive even if the path changed while we probed it.
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Err(contract::ACTIVE.into()),
        Err(TryLockError::Error(e)) => return Err(error(path, e)),
    }
    let held = Handle::from_file(file).map_err(|e| error(path, e))?;
    remove_owned(&held, path)
}
struct Claim {
    path: PathBuf,
    handle: Option<Handle>,
}
impl Claim {
    fn release(&mut self) -> Result<(), String> {
        let Some(handle) = self.handle.take() else {
            return Ok(());
        };
        remove_owned(&handle, &self.path)
    }
}
impl Drop for Claim {
    fn drop(&mut self) {
        let _ = self.release();
    }
}
pub fn with_profile_lock<T>(
    paths: &DesktopPaths,
    operation: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    atomic_write::mkdir(&paths.profile, Some(0o700)).map_err(|e| error(&paths.profile, e))?;
    let real = fs::canonicalize(&paths.profile).map_err(|e| error(&paths.profile, e))?;
    let path = real.join(contract::LOCK_NAME);
    let new_file = || {
        let mut opts = File::options();
        opts.read(true).write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        opts.open(&path)
    };
    let file = match new_file() {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            reclaim(&path)?;
            new_file().map_err(|e| error(&path, e))?
        }
        Err(e) => {
            if e.kind() == io::ErrorKind::PermissionDenied && fs::symlink_metadata(&path).is_ok() {
                regular(&path)?;
            }
            return Err(error(&path, e));
        }
    };
    let handle = Handle::from_file(file).map_err(|e| {
        // No PID has been published; cooperating contenders leave an empty claim alone.
        let _ = fs::remove_file(&path);
        error(&path, e)
    })?;
    let mut claim = Claim {
        path,
        handle: Some(handle),
    };
    let file = claim.handle.as_mut().unwrap().as_file_mut();
    let result = writeln!(file, "{}", std::process::id())
        .and_then(|_| file.sync_all())
        .map_err(|e| error(&claim.path, e))
        .and_then(|_| operation());
    claim.release()?;
    result
}
