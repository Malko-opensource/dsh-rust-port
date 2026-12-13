//! Hold the checked native handle for all content reads. A last-component
//! symlink or a non-file is never opened as the result of a preview request.
use super::{absent, active, internal, Kind, Located};
use crate::{
    file_version::FileVersion,
    office_preview::{CancelCheck, FileStat, ReadFailure, Reason, ResolvedFile, Result},
    wire::WireText,
    workspaces::path_units,
};
use std::{
    fs::{self, File, Metadata},
    io,
    path::Path,
};

pub(super) struct NativeFile {
    file: File,
    stat: FileStat,
    version: FileVersion,
}

fn entry_kind(meta: &Metadata) -> Option<Kind> {
    if meta.file_type().is_symlink() {
        Some(Kind::V1)
    } else if meta.is_dir() {
        Some(Kind::V0)
    } else if !meta.is_file() {
        Some(Kind::V2)
    } else {
        None
    }
}

fn open(path: &Path, read: bool) -> io::Result<File> {
    let mut options = File::options();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let flags = libc::O_NOFOLLOW | libc::O_NONBLOCK;
        #[cfg(any(target_os = "linux", target_os = "android"))]
        let flags = if read { flags } else { flags | libc::O_PATH };
        #[cfg(target_os = "macos")]
        let flags = if read { flags } else { flags | libc::O_EVTONLY };
        let _ = read;
        options.custom_flags(flags);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
        };
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
        if !read {
            options.access_mode(FILE_READ_ATTRIBUTES);
        }
    }
    options.open(path)
}

pub(super) fn locate(display: &Path, read: bool) -> Result<Located> {
    let meta = match fs::symlink_metadata(display) {
        Ok(meta) => meta,
        Err(e) if absent(&e) => return Ok(Located::Missing),
        Err(e) => return Err(internal(e)),
    };
    if let Some(kind) = entry_kind(&meta) {
        return Ok(Located::NonRegular(kind));
    }
    let file = match open(display, read) {
        Ok(file) => file,
        Err(e) if absent(&e) => return Ok(Located::Missing),
        Err(e) => return Err(internal(e)),
    };
    if let Some(kind) = entry_kind(&file.metadata().map_err(internal)?) {
        return Ok(Located::NonRegular(kind));
    }
    let Some(version) = FileVersion::from_file(&file).map_err(internal)? else {
        return Ok(Located::NonRegular(Kind::V2));
    };
    let absolute = match dunce::canonicalize(display) {
        Ok(path) => path,
        Err(e) if absent(&e) => return Ok(Located::Missing),
        Err(e) => return Err(internal(e)),
    };
    // The canonical process path returned to the client must identify the same
    // file that the no-follow open authorized, including across parent renames.
    let named = match open(&absolute, false) {
        Ok(file) => file,
        Err(e) if absent(&e) => return Ok(Located::Missing),
        Err(e) => return Err(internal(e)),
    };
    if FileVersion::from_file(&named).map_err(internal)? != Some(version) {
        return Err(Reason::V_source_changed.into());
    }
    let stat = FileStat {
        absolute_path: WireText(path_units(&absolute).map_err(internal)?),
        bytes: Some(version.size),
        version: version.wire_version(),
    };
    Ok(Located::File(NativeFile {
        file,
        stat,
        version,
    }))
}

impl NativeFile {
    pub(super) fn reader(&mut self) -> &mut File {
        &mut self.file
    }

    pub(super) fn read_at(
        &self,
        start: u64,
        length: u64,
        cancelled: &CancelCheck<'_>,
    ) -> Result<Vec<u8>> {
        let mut data = Vec::new();
        let mut buffer = [0u8; 64 * 1024];
        while (data.len() as u64) < length {
            active(cancelled)?;
            let total = data.len() as u64;
            let amount = (length - total).min(buffer.len() as u64) as usize;
            #[cfg(unix)]
            let read = std::os::unix::fs::FileExt::read_at(
                &self.file,
                &mut buffer[..amount],
                start + total,
            );
            #[cfg(windows)]
            let read = std::os::windows::fs::FileExt::seek_read(
                &self.file,
                &mut buffer[..amount],
                start + total,
            );
            match read {
                Ok(0) => break,
                Ok(n) => {
                    data.try_reserve(n).map_err(internal)?;
                    data.extend_from_slice(&buffer[..n]);
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(internal(e)),
            }
        }
        active(cancelled)?;
        if FileVersion::from_file(&self.file).map_err(internal)? != Some(self.version) {
            return Err(Reason::V_source_changed.into());
        }
        Ok(data)
    }
}
impl ResolvedFile for NativeFile {
    fn stat(&self) -> &FileStat {
        &self.stat
    }
    fn read(
        &self,
        limit: u64,
        cancelled: &CancelCheck<'_>,
    ) -> std::result::Result<Vec<u8>, ReadFailure> {
        active(cancelled).map_err(ReadFailure::Other)?;
        if self.version.size > limit {
            return Err(ReadFailure::TooLarge);
        }
        let data = self
            .read_at(0, limit.saturating_add(1), cancelled)
            .map_err(ReadFailure::Other)?;
        if data.len() as u64 > limit {
            return Err(ReadFailure::TooLarge);
        }
        Ok(data)
    }
}
