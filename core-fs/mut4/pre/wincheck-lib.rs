//! Isolated Windows type check of plugins/fs/local.rs `mod win32` (copied verbatim, paths rewritten).
#![allow(dead_code)]
mod paths { pub fn to_namespaced_path(p: &str) -> String { p.to_owned() } }
pub struct IoFailure { pub error: std::io::Error, pub syscall: &'static str, pub path: String, pub dest: Option<String> }
mod file_version {
    pub struct FileVersion;
    impl FileVersion {
        pub fn from_entry(_f: &std::fs::File) -> std::io::Result<Self> { Ok(FileVersion) }
        pub fn wire_version(&self) -> crate::Wire { crate::Wire(Vec::new()) }
    }
}
pub struct Wire(pub Vec<u16>);
#[cfg(windows)]
pub mod win32 {
    use crate::IoFailure;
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

    /// `win32Error(syscall, code, path)`: ENOENT for 2/3, EACCES for 5, else EIO.
    fn win32_error(syscall: &'static str, code: u32, path: &str) -> IoFailure {
        let kind = match code {
            2 | 3 => io::ErrorKind::NotFound,
            5 => io::ErrorKind::PermissionDenied,
            _ => io::ErrorKind::Other,
        };
        let errno = match code {
            2 | 3 => "ENOENT",
            5 => "EACCES",
            _ => "EIO",
        };
        IoFailure {
            error: io::Error::new(kind, format!("{syscall} {errno} (Win32 {code}): {path}")),
            syscall,
            path: path.to_owned(),
            dest: None,
        }
    }

    fn read_file_dacl(path: &str) -> Result<Vec<u8>, IoFailure> {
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

    /// libuv's bigint stat identity: volume serial, file index, size, and
    /// write/change times in Unix nanoseconds from one open handle.
    pub fn version(meta: &std::fs::Metadata, path: &std::path::Path, follow: bool) -> String {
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
        let version = options
            .open(path)
            .and_then(|file| crate::file_version::FileVersion::from_entry(&file));
        match version {
            Ok(version) => String::from_utf16_lossy(&version.wire_version().0),
            Err(_) => format!("0:0:{}:0:0", meta.len()),
        }
    }
}

