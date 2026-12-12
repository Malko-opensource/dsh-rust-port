//! Isolated Windows type check of plugins/fs/local.rs `mod win32` (copied verbatim, paths rewritten).
#![allow(dead_code)]
mod paths { pub fn to_namespaced_path(p: &str) -> String { p.to_owned() } }
pub struct IoFailure { pub error: std::io::Error, pub syscall: &'static str, pub path: String, pub dest: Option<String> }
pub struct PresetErrno { pub code: &'static str, pub message: String }
impl PresetErrno { pub fn into_io(self, kind: std::io::ErrorKind) -> std::io::Error { std::io::Error::new(kind, self.message) } }
pub struct Stat { pub meta: std::fs::Metadata, pub version: String, pub size: u64 }
mod file_version {
    pub struct FileVersion { pub size: u64 }
    impl FileVersion {
        pub fn from_entry(_f: &std::fs::File) -> std::io::Result<Self> { Ok(FileVersion { size: 0 }) }
        pub fn wire_version(&self) -> crate::Wire { crate::Wire(Vec::new()) }
    }
}
pub struct Wire(pub Vec<u16>);
#[cfg(windows)]
pub mod win32 {
    use crate::IoFailure;
    use crate::PresetErrno;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::Security::{
        GetFileSecurityW, SetFileSecurityW, DACL_SECURITY_INFORMATION,
        PROTECTED_DACL_SECURITY_INFORMATION,
    };
    use windows_sys::Win32::Storage::FileSystem::ReplaceFileW;

    fn wide(path: &str) -> Vec<u16> {
        std::ffi::OsStr::new(&crate::paths::to_namespaced_path(path))
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    /// `win32Error(syscall, code, path)`: ENOENT for 2/3, EACCES for 5, else
    /// EIO, with the original's own message (not a libuv one).
    fn win32_error(syscall: &'static str, code: u32, path: &str) -> IoFailure {
        let (kind, errno) = match code {
            2 | 3 => (io::ErrorKind::NotFound, "ENOENT"),
            5 => (io::ErrorKind::PermissionDenied, "EACCES"),
            _ => (io::ErrorKind::Other, "EIO"),
        };
        let preset = PresetErrno {
            code: errno,
            message: format!("{syscall} {errno} (Win32 {code}): {path}"),
        };
        IoFailure {
            error: preset.into_io(kind),
            syscall,
            path: path.to_owned(),
            dest: None,
        }
    }

    pub(super) fn read_file_dacl(path: &str) -> Result<Vec<u8>, IoFailure> {
        let native = wide(path);
        let mut needed = 0u32;
        unsafe {
            GetFileSecurityW(native.as_ptr(), DACL_SECURITY_INFORMATION, std::ptr::null_mut(), 0, &mut needed);
        }
        if needed == 0 {
            return Err(win32_error("GetFileSecurityW", unsafe { GetLastError() }, path));
        }
        let mut descriptor = vec![0u8; needed as usize];
        let ok = unsafe {
            GetFileSecurityW(
                native.as_ptr(),
                DACL_SECURITY_INFORMATION,
                descriptor.as_mut_ptr().cast(),
                descriptor.len() as u32,
                &mut needed,
            )
        };
        if ok == 0 {
            return Err(win32_error("GetFileSecurityW", unsafe { GetLastError() }, path));
        }
        descriptor.truncate(needed as usize);
        Ok(descriptor)
    }

    /// `copyFileDaclWin32(source, destination)`.
    pub fn copy_file_dacl(source: &str, destination: &str) -> Result<(), IoFailure> {
        let mut descriptor = read_file_dacl(source)?;
        let native = wide(destination);
        let information = DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION;
        if unsafe { SetFileSecurityW(native.as_ptr(), information, descriptor.as_mut_ptr().cast()) } == 0 {
            return Err(win32_error("SetFileSecurityW", unsafe { GetLastError() }, destination));
        }
        Ok(())
    }

    /// `replaceFileWin32(replaced, replacement)`.
    pub fn replace_file(replaced: &str, replacement: &str) -> Result<(), IoFailure> {
        let target = wide(replaced);
        let source = wide(replacement);
        let ok = unsafe {
            ReplaceFileW(
                target.as_ptr(),
                source.as_ptr(),
                std::ptr::null(),
                0,
                std::ptr::null(),
                std::ptr::null(),
            )
        };
        if ok == 0 {
            return Err(win32_error("ReplaceFileW", unsafe { GetLastError() }, replaced));
        }
        Ok(())
    }

    /// libuv's bigint stat: volume serial, file index, size, and write/change
    /// times in Unix nanoseconds, plus the metadata, all from one open handle.
    /// Any failure to open or query the handle is the stat error.
    pub fn stat_entry(path: &std::path::Path, follow: bool) -> io::Result<crate::Stat> {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        let mut options = std::fs::OpenOptions::new();
        options.access_mode(0x80); // FILE_READ_ATTRIBUTES
        options.share_mode(7);
        let mut flags = FILE_FLAG_BACKUP_SEMANTICS;
        if !follow {
            flags |= FILE_FLAG_OPEN_REPARSE_POINT;
        }
        options.custom_flags(flags);
        let file = options.open(path)?;
        // Type and mode only: the size is the version query's own.
        let meta = file.metadata()?;
        let version = crate::file_version::FileVersion::from_entry(&file)?;
        Ok(crate::Stat {
            meta,
            version: String::from_utf16_lossy(&version.wire_version().0),
            size: version.size,
        })
    }
}
