//! Node's `pathToFileURL` / `fileURLToPath` and the realpath helpers HMR uses
//! (POSIX spelling; Windows drive letters keep their `file:///C:/` form).
use std::io;
use std::path::{Component, Path, PathBuf};

/// Node's `pathToFileURL(path).href` for an absolute path.
pub fn path_to_file_url(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file://");
    // win32 `pathToFileURL`: a UNC path `\\server\share` keeps its host
    // (`file://server/share`); a drive path gets `file:///C:/`.
    let text = match text.strip_prefix("//") {
        Some(unc) if cfg!(windows) => unc.to_owned(),
        _ => {
            if !text.starts_with('/') {
                out.push('/');
            }
            text
        }
    };
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' => out.push(byte as char),
            b'-' | b'.' | b'_' | b'~' | b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+'
            | b',' | b';' | b'=' | b':' | b'@' | b'/' | b'[' | b']' | b'|' | b'^' => {
                out.push(byte as char)
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// Node's `fileURLToPath(url)`; `None` for a URL that is not `file:`.
pub fn file_url_to_path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let mut bytes = Vec::with_capacity(rest.len());
    let raw = rest.as_bytes();
    let mut index = 0;
    while index < raw.len() {
        if raw[index] == b'%' && index + 2 < raw.len() {
            let hex = std::str::from_utf8(&raw[index + 1..index + 3]).ok();
            if let Some(value) = hex.and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
                bytes.push(value);
                index += 3;
                continue;
            }
        }
        bytes.push(raw[index]);
        index += 1;
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    // The drive and UNC forms of win32 `fileURLToPath`: backslash separators,
    // `/C:/x` loses its leading slash, and a host names a UNC share
    // (`file://server/share` -> `\\server\share`). Root prefixes must match
    // the realpaths HMR compares. Forms Node rejects are not validated here.
    #[cfg(windows)]
    let text = {
        let text = text.replace('/', "\\");
        let drive = text.as_bytes();
        if drive.len() >= 3 && drive[0] == b'\\' && drive[1].is_ascii_alphabetic() && drive[2] == b':' {
            text[1..].to_owned()
        } else if !text.starts_with('\\') {
            format!("\\\\{text}")
        } else {
            text
        }
    };
    Some(PathBuf::from(text))
}

/// Node's `path.resolve(path)`: absolute and lexically normalized.
pub fn resolve(path: &Path) -> PathBuf {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    };
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// A Node-style error text for a failed filesystem call
/// (`ENOENT: no such file or directory, stat '/x'`).
pub fn node_error(error: &io::Error, syscall: &str, path: &Path) -> String {
    let code: Option<(&str, &str)> = match error.raw_os_error() {
        #[cfg(unix)]
        Some(libc::ENOENT) => Some(("ENOENT", "no such file or directory")),
        #[cfg(unix)]
        Some(libc::ENOTDIR) => Some(("ENOTDIR", "not a directory")),
        #[cfg(unix)]
        Some(libc::EACCES) => Some(("EACCES", "permission denied")),
        #[cfg(unix)]
        Some(libc::EISDIR) => Some(("EISDIR", "illegal operation on a directory")),
        #[cfg(unix)]
        Some(libc::EPERM) => Some(("EPERM", "operation not permitted")),
        #[cfg(unix)]
        Some(libc::ELOOP) => Some(("ELOOP", "too many symbolic links encountered")),
        // Win32 codes as libuv's `uv_translate_sys_error` (src/win/error.c)
        // maps them to the same six names (ENOTDIR has no Win32 source there).
        #[cfg(windows)]
        Some(161 | 267 | 203 | 2 | 123 | 15 | 4392 | 126 | 3 | 11001 | 11004) => {
            Some(("ENOENT", "no such file or directory"))
        }
        #[cfg(windows)]
        Some(10013 | 740 | 1920) => Some(("EACCES", "permission denied")),
        #[cfg(windows)]
        Some(1) => Some(("EISDIR", "illegal operation on a directory")),
        #[cfg(windows)]
        Some(5 | 1314) => Some(("EPERM", "operation not permitted")),
        #[cfg(windows)]
        Some(1921) => Some(("ELOOP", "too many symbolic links encountered")),
        _ => None,
    };
    match code {
        Some((code, text)) => format!("{code}: {text}, {syscall} '{}'", path.display()),
        None => format!("{error}, {syscall} '{}'", path.display()),
    }
}

/// Node's `canonicalPath()` of index.ts: the real path, or for a missing
/// file the real path of its nearest existing ancestor joined with the rest.
pub fn canonical_path(filename: &Path) -> Result<PathBuf, String> {
    match realpath(filename) {
        Ok(path) => Ok(path),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let parent = filename.parent().filter(|parent| *parent != filename);
            let (Some(parent), Some(name)) = (parent, filename.file_name()) else {
                return Err(node_error(&error, "realpath", filename));
            };
            Ok(canonical_path(parent)?.join(name))
        }
        Err(error) => Err(node_error(&error, "realpath", filename)),
    }
}

/// Node's `realpathSync(path)`: the resolved path, without the `\\?\`
/// verbatim prefix `std::fs::canonicalize` adds on Windows.
pub fn realpath(path: &Path) -> io::Result<PathBuf> {
    dunce::canonicalize(path)
}

/// The error of a failed `open` + read of `path` (`readFileSync`). libuv opens
/// a directory on Windows (backup semantics) and its read fails with EISDIR;
/// a plain `CreateFileW` refuses it with access denied instead.
pub fn read_error(error: &io::Error, path: &Path) -> String {
    #[cfg(windows)]
    if std::fs::metadata(path).is_ok_and(|metadata| metadata.is_dir()) {
        // ERROR_INVALID_FUNCTION, which libuv reports as EISDIR.
        return node_error(&io::Error::from_raw_os_error(1), "open", path);
    }
    node_error(error, "open", path)
}

/// The error of a failed `readdirSync(path)`. On Windows libuv's scandir
/// reports a path that is not a directory as ENOTDIR, where `FindFirstFileW`
/// fails with a path-not-found code.
pub fn scandir_error(error: &io::Error, path: &Path) -> String {
    #[cfg(windows)]
    if std::fs::metadata(path).is_ok_and(|metadata| !metadata.is_dir()) {
        return format!("ENOTDIR: not a directory, scandir '{}'", path.display());
    }
    node_error(error, "scandir", path)
}
