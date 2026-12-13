//! Stored-session directory listings. An authorized directory handle owns both
//! enumeration and every child metadata probe, including across path replacement.
use super::{
    absent, active, bad_request, changes, changes_contract, contract, internal,
    OfficeWorkspaceFiles,
};
use crate::{
    js_text::host_locale,
    office_preview::{CancelCheck, Failure, Result, Scope},
    remote_details::{
        D_workspace_file_not_directory, D_workspace_file_not_directory_f_kind as RejectedKind,
        D_workspace_file_not_found, D_workspace_file_outside_workspace, RemoteDetails,
    },
    remote_failure::RemoteFailure,
    wire::{MaybeMissing, WireNumber, WireText},
    wire_records::port_types_66fe058bd9a6::N_25_T_WorkspaceDirectoryEntry_f_type as Kind,
    workspaces::{input_path, path_units},
};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub use crate::wire_records::port_types_66fe058bd9a6::{
    T_WorkspaceDirectoryEntry as DirectoryEntry, T_WorkspaceDirectoryListing as DirectoryListing,
};
#[path = "list_contract.rs"]
mod source;
pub(super) const DEFAULT_MAX_ENTRIES: f64 = source::DEFAULT_MAX_ENTRIES;

pub(super) fn missing(path: &WireText) -> Failure {
    RemoteFailure {
        message: contract::missing(path),
        failure: RemoteDetails::workspace_file_not_found(D_workspace_file_not_found {
            f_path: path.clone(),
        }),
    }
    .into()
}

pub(super) fn not_directory(path: &WireText, kind: RejectedKind, message: WireText) -> Failure {
    RemoteFailure {
        message,
        failure: RemoteDetails::workspace_file_not_directory(D_workspace_file_not_directory {
            f_path: path.clone(),
            f_kind: kind,
        }),
    }
    .into()
}

fn fs_error(operation: &str, path: &Path, error: io::Error) -> Failure {
    let reason = if absent(&error) {
        "not found".to_owned()
    } else if error.kind() == io::ErrorKind::PermissionDenied {
        "permission denied".to_owned()
    } else {
        error.to_string()
    };
    let mut message: Vec<_> = format!("cannot {operation} \"").encode_utf16().collect();
    message.extend(
        path_units(path).unwrap_or_else(|_| path.to_string_lossy().encode_utf16().collect()),
    );
    message.extend(format!("\": {reason}").encode_utf16());
    RemoteFailure {
        message: WireText(message),
        failure: RemoteDetails::gateway_internal(crate::remote_details::D_gateway_internal {}),
    }
    .into()
}

fn inspect(display: &Path, path: &WireText) -> Result<bool> {
    let entry = fs::symlink_metadata(display).map_err(|error| {
        if absent(&error) {
            missing(path)
        } else {
            fs_error("stat", display, error)
        }
    })?;
    if entry.file_type().is_symlink() {
        return Ok(true);
    }
    if entry.is_dir() {
        return Ok(false);
    }
    let (kind, name) = if entry.is_file() {
        (RejectedKind::V2, "file")
    } else {
        (RejectedKind::V1, "other")
    };
    Err(not_directory(path, kind, contract::not_regular(path, name)))
}

struct DirectoryTarget {
    absolute: PathBuf,
    workspace_path: WireText,
}
fn confine(root: &Path, display: &Path, path: &WireText) -> Result<DirectoryTarget> {
    let root_key = changes::resolve(root).map_err(|e| fs_error("resolve", root, e))?;
    let absolute = changes::resolve(display).map_err(|e| fs_error("resolve", display, e))?;
    let units = if changes::contains(&root_key, &absolute) {
        let mut relative = Vec::new();
        for name in absolute.components().skip(root_key.components().count()) {
            if !relative.is_empty() {
                relative.push(47);
            }
            // fileURLToPath's pathname components have already been decoded here.
            relative.extend(name.as_os_str().to_string_lossy().encode_utf16());
        }
        relative
    } else {
        changes_contract::descent(
            &path_units(root).map_err(internal)?,
            &path_units(display).map_err(internal)?,
        )
        .ok_or_else(|| RemoteFailure {
            message: source::outside(path),
            failure: RemoteDetails::workspace_file_outside_workspace(
                D_workspace_file_outside_workspace {
                    f_path: path.clone(),
                },
            ),
        })?
    };
    Ok(DirectoryTarget {
        absolute,
        workspace_path: WireText(units),
    })
}

fn open_directory(path: &Path) -> io::Result<fs::File> {
    let mut options = fs::File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_LIST_DIRECTORY,
            FILE_READ_ATTRIBUTES, FILE_TRAVERSE,
        };
        options
            .access_mode(FILE_LIST_DIRECTORY | FILE_TRAVERSE | FILE_READ_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_dir() {
        return Err(io::ErrorKind::NotADirectory.into());
    }
    Ok(file)
}

#[cfg(unix)]
fn child_metadata(directory: &fs::File, name: &Path) -> io::Result<(Kind, Option<u64>)> {
    use std::{
        ffi::CString,
        mem::MaybeUninit,
        os::{fd::AsRawFd, unix::ffi::OsStrExt},
    };
    let name = CString::new(name.as_os_str().as_bytes())?;
    let mut info = MaybeUninit::uninit();
    // The zero flags follow the child target without opening its contents (a FIFO can block on open).
    let result =
        unsafe { libc::fstatat(directory.as_raw_fd(), name.as_ptr(), info.as_mut_ptr(), 0) };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    let info = unsafe { info.assume_init() };
    Ok(match info.st_mode & libc::S_IFMT {
        libc::S_IFREG => (Kind::V0, Some(info.st_size as u64)),
        libc::S_IFDIR => (Kind::V1, None),
        _ => (Kind::V2, None),
    })
}

#[cfg(windows)]
fn child_metadata(directory: &fs::File, name: &Path) -> io::Result<(Kind, Option<u64>)> {
    use fs_at::os::windows::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_READ_ATTRIBUTES;
    let info = fs_at::OpenOptions::default()
        .desired_access(FILE_READ_ATTRIBUTES)
        .follow(true)
        .open_at(directory, name)?
        .metadata()?;
    Ok(if info.is_file() {
        (Kind::V0, Some(info.len()))
    } else if info.is_dir() {
        (Kind::V1, None)
    } else {
        (Kind::V2, None)
    })
}

pub(super) fn collator(locale: &str) -> Result<icu_collator::CollatorBorrowed<'static>> {
    crate::js_text::collator(locale).map_err(internal)
}

fn read_children(
    directory: &mut fs::File,
    display: &Path,
    max: usize,
    cancelled: &CancelCheck<'_>,
) -> Result<(Vec<DirectoryEntry>, bool)> {
    let mut names = Vec::new();
    for entry in fs_at::read_dir(directory).map_err(|e| fs_error("list", display, e))? {
        active(cancelled)?;
        let entry = entry.map_err(|e| fs_error("list", display, e))?;
        if entry.name().is_empty() || entry.name() == "." || entry.name() == ".." {
            continue;
        }
        // fs-local requests readdir with encoding utf8, including replacement for undecodable names.
        names.push(entry.name().to_string_lossy().into_owned());
    }
    active(cancelled)?;
    let collator = collator(&host_locale())?;
    // On POSIX libuv's scandir preorders dirents by byte spelling. Stable
    // localeCompare retains that order when two spellings collate equally.
    #[cfg(unix)]
    names.sort_unstable();
    names.sort_by(|left, right| collator.compare(left, right));
    let truncated = names.len() > max;
    let mut entries = Vec::with_capacity(names.len().min(max));
    for name in names {
        active(cancelled)?;
        if name
            .trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
            .is_empty()
        {
            return Err(internal("file_path must be a non-empty string"));
        }
        let (kind, size) = match child_metadata(directory, Path::new(&name)) {
            Ok(pair) => pair,
            Err(e) if absent(&e) => (Kind::V2, None),
            Err(e) => return Err(fs_error("list", &display.join(&name), e)),
        };
        // The backend probes every child before the API applies its cap.
        if entries.len() < max {
            entries.push(DirectoryEntry {
                f_name: WireText::from(name.as_str()),
                f_type: kind,
                f_size: size
                    .and_then(|n| WireNumber::from_finite(n as f64))
                    .map(MaybeMissing::Present)
                    .unwrap_or_default(),
            });
        }
        active(cancelled)?;
    }
    Ok((entries, truncated))
}

impl OfficeWorkspaceFiles {
    pub fn list_directory(
        &self,
        scope: &Scope,
        path: &WireText,
        cancelled: &CancelCheck<'_>,
    ) -> Result<DirectoryListing> {
        if path.0.is_empty() {
            return Err(bad_request(contract::PATH_REQUIRED));
        }
        let root = self.current_root(scope, cancelled)?;
        let root = self
            .host
            .workspace_display_path(&root, &root)
            .map_err(internal)?;
        let display = self
            .host
            .workspace_display_path(&root, &input_path(&path.0).map_err(internal)?)
            .map_err(internal)?;
        let link = inspect(&display, path)?;
        active(cancelled)?;
        let target = confine(&root, &display, path)?;
        if link {
            let directory = match fs::metadata(&target.absolute) {
                Ok(info) => info.is_dir(),
                Err(error) if absent(&error) => false,
                Err(error) => return Err(fs_error("stat", &target.absolute, error)),
            };
            if !directory {
                return Err(not_directory(
                    path,
                    RejectedKind::V0,
                    source::link_not_directory(path),
                ));
            }
        }
        let directory =
            open_directory(&target.absolute).map_err(|e| fs_error("list", &display, e))?;
        let mut held = same_file::Handle::from_file(directory).map_err(internal)?;
        let confirm = |held: &same_file::Handle| -> Result<()> {
            self.current_root(scope, cancelled)?;
            let current = confine(&root, &display, path)?;
            if current.workspace_path != target.workspace_path
                || current.absolute != target.absolute
                || *held
                    != same_file::Handle::from_file(
                        open_directory(&current.absolute).map_err(internal)?,
                    )
                    .map_err(internal)?
            {
                return Err(internal("Workspace directory changed during listing"));
            }
            active(cancelled)
        };
        confirm(&held)?;
        let (entries, truncated) = read_children(
            held.as_file_mut(),
            &display,
            self.max_entries as usize,
            cancelled,
        )?;
        confirm(&held)?;
        Ok(DirectoryListing {
            f_path: target.workspace_path,
            f_entries: entries,
            f_truncated: truncated,
        })
    }
}

#[cfg(test)]
pub(super) fn expected_entries(
    links: bool,
) -> &'static [(&'static str, &'static str, Option<u64>)] {
    if links {
        source::LINK_ENTRIES
    } else {
        source::ROOT_ENTRIES
    }
}
