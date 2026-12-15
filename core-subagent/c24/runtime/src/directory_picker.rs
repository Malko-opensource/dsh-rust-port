//! Boot-time selection for the directory-picker backend and its client surface.

use crate::{
    data_values::Value, launch_environment::Snapshot,
    literal_initializers::port_probe_828bdffb1ee7::init_LINUX_CHOOSER_BINARIES,
    native_path_expressions::port_probe_828bdffb1ee7::expr_2a774c61d85e62dbe7,
    native_path_ops::Flavor, wire::WireText,
};
use std::{
    convert::Infallible,
    ffi::OsStr,
    fs::File,
    io,
    net::IpAddr,
    path::{Component, Path, PathBuf},
};

pub use crate::contracts::port_resolve_b9915cfcae3f::T_DirectoryPickerBackendKind as BackendKind;

pub struct HostFacts<'a> {
    /// Effective bind address after validation and removal of any IPv6 zone.
    pub bind_host: IpAddr,
    pub allows_remote_authorities: bool,
    pub platform: &'a str,
    pub ssh: bool,
    pub display: Option<&'a str>,
    pub wayland_display: Option<&'a str>,
    pub linux_chooser: bool,
}

pub fn resolve(facts: HostFacts<'_>) -> BackendKind {
    use BackendKind::{V_browse as Browse, V_native as Native};

    // The webserver normalizes IPv4-mapped IPv6 before checking for loopback.
    if facts.allows_remote_authorities || !facts.bind_host.to_canonical().is_loopback() {
        return Browse;
    }
    if facts.ssh {
        return Browse;
    }
    if matches!(facts.platform, "darwin" | "win32") {
        return Native;
    }
    if facts.platform != "linux" || !facts.linux_chooser {
        return Browse;
    }
    let present = |value: Option<&str>| value.is_some_and(|value| !value.is_empty());
    if present(facts.display) || present(facts.wayland_display) {
        Native
    } else {
        Browse
    }
}

/// Sample once per host attempt and retain the result with the mounted services.
pub fn sample(
    bind_host: IpAddr,
    allows_remote_authorities: bool,
    environment: &Snapshot,
) -> BackendKind {
    let platform = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        platform => platform,
    };
    let value = |name| environment.get(name).map(|entry| entry.value);
    resolve(HostFacts {
        bind_host,
        allows_remote_authorities,
        platform,
        ssh: environment.launched_through_ssh(),
        display: value("DISPLAY"),
        wayland_display: value("WAYLAND_DISPLAY"),
        linux_chooser: platform == "linux" && has_linux_chooser_binary(value("PATH"), can_execute),
    })
}

/// Linux PATH search order is directory first, then the source chooser order.
pub fn has_linux_chooser_binary(
    path: Option<&str>,
    mut is_executable: impl FnMut(&WireText) -> bool,
) -> bool {
    let Value::Array(binaries) = init_LINUX_CHOOSER_BINARIES() else {
        unreachable!("generated chooser list must be an array");
    };
    let binaries = binaries.borrow();
    for directory in path
        .unwrap_or_default()
        .split(':')
        .filter(|dir| !dir.is_empty())
    {
        let directory = WireText(directory.encode_utf16().collect());
        for binary in binaries.iter() {
            let Value::Text(binary) = binary else {
                unreachable!("generated chooser name must be text");
            };
            let Ok(candidate) = expr_2a774c61d85e62dbe7::<Infallible>(
                Flavor::Posix,
                || Ok(directory.clone()),
                || Ok(WireText(binary.clone())),
            );
            if is_executable(&candidate) {
                return true;
            }
        }
    }
    false
}

#[cfg(unix)]
fn can_execute(candidate: &WireText) -> bool {
    std::ffi::CString::new(String::from_utf16_lossy(&candidate.0))
        .is_ok_and(|path| unsafe { libc::access(path.as_ptr(), libc::X_OK) == 0 })
}

#[cfg(not(unix))]
fn can_execute(_: &WireText) -> bool {
    false
}

/// Native replies retain the original JSON null or UTF-16 path.
#[derive(serde::Serialize)]
#[serde(untagged)]
pub enum PickerReply {
    Picked(Option<Vec<u16>>),
    Browse { browse: Option<DirectoryListing> },
    Created { created: Vec<u16> },
}

#[derive(serde::Serialize)]
pub struct DirectoryListing {
    path: Vec<u16>,
    parent: Option<Vec<u16>>,
    folders: Vec<Folder>,
    truncated: bool,
}

#[derive(serde::Serialize)]
struct Folder {
    name: Vec<u16>,
    path: Vec<u16>,
    hidden: bool,
}

/// Workspace file listings require an admitted stored Session. The desktop
/// picker runs before a workspace exists and uses its owning window instead.
pub fn browse(
    home: &Path,
    requested: &[u16],
    cancelled: impl Fn() -> bool,
) -> Result<DirectoryListing, String> {
    use crate::{js_text, workspaces::path_units};
    const MAX_FOLDERS: usize = 1000;

    let active = || {
        if cancelled() {
            Err("Folder browser closed".to_owned())
        } else {
            Ok(())
        }
    };
    active()?;
    let path = if requested.is_empty() {
        local_path(home)?
    } else {
        requested_path(requested)?
    };
    let mut directory = open_local_directory(&path).map_err(|error| error.to_string())?;
    let parent_handle = directory.try_clone().map_err(|error| error.to_string())?;
    let collator = js_text::collator(&js_text::host_locale())?;
    let mut folders: Vec<Folder> = Vec::new();
    let mut truncated = false;
    for entry in fs_at::read_dir(&mut directory).map_err(|error| error.to_string())? {
        active()?;
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.name();
        if !single_component(name)
            || open_child(&parent_handle, name)
                .and_then(local_filesystem)
                .is_err()
        {
            continue;
        }
        let (Ok(name), Ok(path)) = (path_units(Path::new(name)), path_units(&path.join(name)))
        else {
            continue;
        };
        if folders.len() == MAX_FOLDERS {
            truncated = true;
            if folders
                .last()
                .is_some_and(|last| collator.compare_utf16(&name, &last.name).is_ge())
            {
                continue;
            }
            folders.pop();
        }
        let index = folders.partition_point(|row| collator.compare_utf16(&row.name, &name).is_lt());
        let hidden = name.first() == Some(&u16::from(b'.'));
        folders.insert(index, Folder { name, path, hidden });
    }
    active()?;
    Ok(DirectoryListing {
        path: path_units(&path)?,
        parent: path.parent().map(path_units).transpose()?,
        folders,
        truncated,
    })
}

pub fn create_directory(
    parent: &[u16],
    name: &[u16],
    cancelled: impl Fn() -> bool,
) -> Result<Vec<u16>, String> {
    use crate::{
        remote_details::{
            D_directory_picker_create_failed, D_directory_picker_exists, RemoteDetails,
        },
        remote_failure::RemoteFailure,
        workspaces::{input_path, path_units},
    };

    // ECMAScript trim is the blank test only. Keep the caller's original spelling.
    let blank = crate::js_text::trim(name).is_empty();
    if blank
        || name == [46]
        || name == [46, 46]
        || name.iter().any(|unit| matches!(unit, 0 | 47 | 92))
    {
        return Err(RemoteFailure::bad_request("Enter one non-blank folder name").into_ipc());
    }
    let name = input_path(name)?;
    if !single_component(name.as_os_str()) {
        return Err(RemoteFailure::bad_request("Enter one valid folder name").into_ipc());
    }
    let create_failed = |path: &[u16], message: String| {
        RemoteFailure {
            message: WireText(message.encode_utf16().collect()),
            failure: RemoteDetails::directory_picker_create_failed(
                D_directory_picker_create_failed {
                    f_path: WireText(path.to_vec()),
                },
            ),
        }
        .into_ipc()
    };
    let parent = requested_path(parent).map_err(|message| create_failed(parent, message))?;
    let target = parent.join(&name);
    let result = path_units(&target)?;
    if cancelled() {
        return Err("Folder browser closed".into());
    }
    let directory = open_local_directory(&parent).map_err(|error| {
        create_failed(
            &result,
            format!("Cannot create {}: {error}", target.display()),
        )
    })?;
    if cancelled() {
        return Err("Folder browser closed".into());
    }
    mkdir_child(&directory, &name).map_err(|error| {
        if error.kind() == io::ErrorKind::AlreadyExists {
            RemoteFailure {
                message: WireText(
                    format!("{} already exists", target.display())
                        .encode_utf16()
                        .collect(),
                ),
                failure: RemoteDetails::directory_picker_exists(D_directory_picker_exists {
                    f_path: WireText(result.clone()),
                }),
            }
            .into_ipc()
        } else {
            create_failed(
                &result,
                format!("Cannot create {}: {error}", target.display()),
            )
        }
    })?;
    Ok(result)
}

fn requested_path(units: &[u16]) -> Result<PathBuf, String> {
    if units.contains(&0) {
        return Err("Enter an absolute folder path".into());
    }
    local_path(&crate::workspaces::input_path(units)?)
}

fn local_path(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() {
        return Err("Enter an absolute folder path".into());
    }
    let mut normalized = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                normalized.pop();
            }
            Component::CurDir => {}
            Component::Normal(name) if !single_component(name) => {
                return Err("Enter a valid local folder path".into());
            }
            #[cfg(windows)]
            Component::Prefix(prefix) if !matches!(prefix.kind(), std::path::Prefix::Disk(_)) => {
                return Err("Enter a path on a local drive".into());
            }
            _ => normalized.push(part.as_os_str()),
        }
    }
    Ok(normalized)
}

fn single_component(name: &OsStr) -> bool {
    let mut parts = Path::new(name).components();
    if !matches!(parts.next(), Some(Component::Normal(value)) if value == name)
        || parts.next().is_some()
    {
        return false;
    }
    #[cfg(windows)]
    {
        let text = name.to_string_lossy();
        if text.ends_with([' ', '.'])
            || text
                .chars()
                .any(|ch| ch < ' ' || "<>:\"/\\|?*".contains(ch))
        {
            return false;
        }
        let stem = text
            .split('.')
            .next()
            .unwrap_or_default()
            .trim_end_matches(' ')
            .to_ascii_uppercase();
        if matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(*prefix).is_some_and(|tail| {
                matches!(
                    tail,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        }) {
            return false;
        }
    }
    true
}

// Walk using directory handles so replacing an ancestor with a link cannot
// redirect either a listing or a child creation.
fn open_local_directory(path: &Path) -> io::Result<File> {
    let mut root = PathBuf::new();
    let mut parts = path.components().peekable();
    while matches!(
        parts.peek(),
        Some(Component::Prefix(_) | Component::RootDir)
    ) {
        root.push(parts.next().expect("root component").as_os_str());
    }
    let mut directory = local_filesystem(open_root(&root)?)?;
    for part in parts {
        directory = local_filesystem(open_child(&directory, part.as_os_str())?)?;
    }
    Ok(directory)
}

#[cfg(unix)]
fn open_root(root: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    File::options()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(root)
}

#[cfg(unix)]
fn open_child(parent: &File, name: &OsStr) -> io::Result<File> {
    use std::os::{
        fd::{AsRawFd, FromRawFd},
        unix::ffi::OsStrExt,
    };
    let name = std::ffi::CString::new(name.as_bytes())?;
    // A single child name and O_NOFOLLOW prevent redirected lookups.
    let fd = unsafe {
        libc::openat(
            parent.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY | libc::O_CLOEXEC | libc::O_DIRECTORY | libc::O_NOFOLLOW,
        )
    };
    if fd < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(unsafe { File::from_raw_fd(fd) })
    }
}

#[cfg(unix)]
fn mkdir_child(parent: &File, name: &Path) -> io::Result<()> {
    use std::os::{fd::AsRawFd, unix::ffi::OsStrExt};
    let name = std::ffi::CString::new(name.as_os_str().as_bytes())?;
    // mkdirat creates exactly one child and reports a collision atomically.
    if unsafe { libc::mkdirat(parent.as_raw_fd(), name.as_ptr(), 0o777) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(windows)]
fn open_root(root: &Path) -> io::Result<File> {
    use std::os::windows::{ffi::OsStrExt, fs::OpenOptionsExt};
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, GetDriveTypeW,
    };
    let wide: Vec<_> = root.as_os_str().encode_wide().chain([0]).collect();
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;
    const DRIVE_RAMDISK: u32 = 6;
    if !matches!(
        unsafe { GetDriveTypeW(wide.as_ptr()) },
        DRIVE_REMOVABLE | DRIVE_FIXED | DRIVE_RAMDISK
    ) {
        return Err(unsupported_location());
    }
    File::options()
        .read(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(root)
}

#[cfg(windows)]
fn open_child(parent: &File, name: &OsStr) -> io::Result<File> {
    use fs_at::os::windows::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_TRAVERSE,
    };
    const FILE_DIRECTORY_FILE: u32 = 1;
    const FILE_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    fs_at::OpenOptions::default()
        .desired_access(FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | FILE_TRAVERSE)
        .create_options(FILE_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT)
        .open_at(parent, Path::new(name))
}

#[cfg(windows)]
fn mkdir_child(parent: &File, name: &Path) -> io::Result<()> {
    fs_at::OpenOptions::default()
        .mkdir_at(parent, name)
        .map(drop)
}

fn unsupported_location() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        "Folder is outside the supported local filesystem",
    )
}

#[cfg(windows)]
fn local_filesystem(directory: File) -> io::Result<File> {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    let metadata = directory.metadata()?;
    if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(unsupported_location());
    }
    Ok(directory)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn local_filesystem(directory: File) -> io::Result<File> {
    use std::{mem::MaybeUninit, os::fd::AsRawFd};
    let mut info = MaybeUninit::<libc::statfs>::uninit();
    if unsafe { libc::fstatfs(directory.as_raw_fd(), info.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let info = unsafe { info.assume_init() };
    #[cfg(target_os = "macos")]
    let local = info.f_flags & libc::MNT_LOCAL as u32 != 0;
    #[cfg(target_os = "linux")]
    let local = matches!(
        info.f_type,
        libc::EXT4_SUPER_MAGIC
            | libc::XFS_SUPER_MAGIC
            | libc::BTRFS_SUPER_MAGIC
            | libc::F2FS_SUPER_MAGIC
            | libc::MSDOS_SUPER_MAGIC
            | libc::TMPFS_MAGIC
            | libc::OVERLAYFS_SUPER_MAGIC
    );
    if !local {
        return Err(unsupported_location());
    }
    Ok(directory)
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn local_filesystem(_: File) -> io::Result<File> {
    Err(unsupported_location())
}
