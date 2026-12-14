//! The development launchers pass a private desktop directory alongside DSH_HOME.
use std::{ffi::OsString, io, path::PathBuf};
include!("desktop_user_data_contract.rs");

pub struct DevelopmentData {
    pub directory: PathBuf,
    pub instance_suffix: String,
}

impl DevelopmentData {
    pub fn is_directory(&self, other: &std::path::Path) -> bool {
        same_file::is_same_file(&self.directory, other).unwrap_or(false)
    }
}

pub fn development_data(
    args: impl IntoIterator<Item = OsString>,
) -> io::Result<Option<DevelopmentData>> {
    let mut selected = None;
    for arg in args {
        if arg == "--" {
            break;
        }
        if let Some(value) = arg
            .as_os_str()
            .as_encoded_bytes()
            .strip_prefix(USER_DATA_SWITCH.as_bytes())
        {
            // The ASCII switch boundary is a valid OsStr boundary on Windows and Unix.
            let path = unsafe { std::ffi::OsStr::from_encoded_bytes_unchecked(value) };
            if !path.is_empty() {
                selected = Some(PathBuf::from(path));
            }
        }
    }
    let Some(path) = selected else {
        return Ok(None);
    };
    std::fs::create_dir_all(&path)?;
    // Resolve aliases before keying the process lock. The directory exists before
    // either the explicit launcher or a concurrent caller can create a profile.
    let directory = dunce::canonicalize(path)?;
    let instance_suffix = crate::digest::hex_sha256(directory.as_os_str().as_encoded_bytes());
    Ok(Some(DevelopmentData {
        directory,
        instance_suffix,
    }))
}
