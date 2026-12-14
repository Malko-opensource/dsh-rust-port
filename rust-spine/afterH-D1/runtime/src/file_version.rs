//! Identity and freshness from one open filesystem handle. The desktop reopens the
//! supplied path before handing it to the Shell, so replacements are detected.
use std::{
    fs::{self, File},
    io,
    path::Path,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FileVersion {
    device: u64,
    inode: u64,
    pub(crate) size: u64,
    modified: i128,
    changed: i128,
}

impl FileVersion {
    pub(crate) fn identity(self) -> (u64, u64) { (self.device, self.inode) }

    pub(crate) fn wire_version(self) -> crate::wire::WireText {
        // fs-local serializes the five bigint stat fields in decimal. Windows
        // native timestamps count 100 ns intervals since 1601; libuv returns Unix ns.
        #[cfg(windows)]
        let nanos = |ticks: i128| (ticks - 116_444_736_000_000_000) * 100;
        #[cfg(not(windows))]
        let nanos = |value: i128| value;
        crate::workspace_files::version(self.device, self.inode, self.size,
            nanos(self.modified), nanos(self.changed))
    }

    pub(crate) fn from_file(file: &File) -> io::Result<Option<Self>> {
        if file.metadata()?.is_file() {
            Self::from_entry(file).map(Some)
        } else {
            Ok(None)
        }
    }

    #[cfg(unix)]
    pub(crate) fn from_entry(file: &File) -> io::Result<Self> {
        use std::os::unix::fs::MetadataExt;
        let meta = file.metadata()?;
        Ok(Self {
            device: meta.dev(),
            inode: meta.ino(),
            size: meta.len(),
            modified: i128::from(meta.mtime()) * 1_000_000_000 + i128::from(meta.mtime_nsec()),
            changed: i128::from(meta.ctime()) * 1_000_000_000 + i128::from(meta.ctime_nsec()),
        })
    }

    #[cfg(windows)]
    pub(crate) fn from_entry(file: &File) -> io::Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            FileBasicInfo, GetFileInformationByHandle, GetFileInformationByHandleEx,
            BY_HANDLE_FILE_INFORMATION, FILE_BASIC_INFO,
        };
        let mut identity = BY_HANDLE_FILE_INFORMATION::default();
        let mut basic = FILE_BASIC_INFO::default();
        // Both queries use one open handle. Never pair the identity of one
        // directory entry with timestamps read by reopening a replacement.
        unsafe {
            if GetFileInformationByHandle(file.as_raw_handle(), &mut identity) == 0
                || GetFileInformationByHandleEx(
                    file.as_raw_handle(),
                    FileBasicInfo,
                    (&raw mut basic).cast(),
                    std::mem::size_of_val(&basic) as u32,
                ) == 0
            {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(Self {
            device: u64::from(identity.dwVolumeSerialNumber),
            inode: u64::from(identity.nFileIndexHigh) << 32 | u64::from(identity.nFileIndexLow),
            size: u64::from(identity.nFileSizeHigh) << 32 | u64::from(identity.nFileSizeLow),
            modified: i128::from(basic.LastWriteTime),
            changed: i128::from(basic.ChangeTime),
        })
    }

    pub(crate) fn at(path: &Path) -> io::Result<Option<Self>> {
        // Metadata inspection must not open a FIFO for reading.
        match fs::metadata(path) {
            Ok(meta) if !meta.is_file() => return Ok(None),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                return Ok(None)
            }
            Err(e) => return Err(e),
            _ => (),
        }
        let mut options = File::options();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.access_mode(windows_sys::Win32::Storage::FileSystem::FILE_READ_ATTRIBUTES);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NONBLOCK);
        }
        match options.open(path) {
            Ok(file) => Self::from_file(&file),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }
}

// File::drop discards close errors. The source awaits close in a finally block.
pub(crate) fn close_file(file: fs::File) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::fd::IntoRawFd;
        // into_raw_fd transfers ownership; close must only be attempted once.
        if unsafe { libc::close(file.into_raw_fd()) } == -1 {
            return Err(io::Error::last_os_error());
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::IntoRawHandle;
        if unsafe { windows_sys::Win32::Foundation::CloseHandle(file.into_raw_handle()) } == 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}
