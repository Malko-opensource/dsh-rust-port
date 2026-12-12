import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/worktree/spec.rs'
s=open(p).read()
def rep(old,new,count=1):
    global s
    assert s.count(old)==count,(old[:90],s.count(old))
    s=s.replace(old,new)

# 1. generic reset builder private; creation reset public
rep('''/// The populating reset of a new or restored checkout, carrying the filter overrides of its checkout
/// (`revision` is the base commit on creation and `HEAD` on restoration).
pub fn reset_command(path: &str, revision: &str, filter_query_stdout: &str) -> GitCommand {''','''/// The populating reset of a new or restored checkout, carrying the filter overrides of its checkout
/// (`revision` is the base commit on creation and `HEAD` on restoration). Private: creation uses
/// [`create_reset_command`], restoration [`restore_checkout`].
fn reset_command(path: &str, revision: &str, filter_query_stdout: &str) -> GitCommand {''')
rep('''/// The Git commands of a creation after the checks, in order (`createCheckout`), up to the filter query; the
/// caller then runs [`reset_command`] with the query's output, so the reset never runs a configured filter.''','''/// The populating `reset --hard <base commit>` of a created checkout, with the filter overrides from the
/// [`filter_query`] output that [`create_commands`] ends with.
pub fn create_reset_command(path: &str, base_commit: &str, filter_query_stdout: &str) -> GitCommand {
    reset_command(path, base_commit, filter_query_stdout)
}

/// The Git commands of a creation after the checks, in order (`createCheckout`), up to the filter query; the
/// caller then runs [`create_reset_command`] with the query's output, so the reset never runs a configured filter.''')

# 2. win32 resolve + libuv simplification
a=s.index('/// Node\'s `path.resolve(cwd, path)`: absolute, `.` and `..` collapsed lexically.')
b=s.index('/// `expandHomePrefix(path)`.')
s=s[:a]+r'''/// Node's `path.resolve(cwd, path)`: absolute, `.` and `..` collapsed lexically. On Windows this is
/// [`win32_resolve`] (a drive-relative `C:pool` resolves against the cwd of its drive).
fn lexical_resolve(cwd: &std::path::Path, path: &str) -> std::path::PathBuf {
    use std::path::{Component, PathBuf};
    if cfg!(windows) {
        let process_cwd = std::env::current_dir().unwrap_or_default();
        let resolved = win32_resolve(
            &[&cwd.to_string_lossy(), path],
            &|device| std::env::var(format!("={device}")).ok(),
            &process_cwd.to_string_lossy(),
        );
        return PathBuf::from(resolved);
    }
    let base = if cwd.is_absolute() {
        cwd.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(cwd)
    };
    let mut out = PathBuf::new();
    for component in base.join(path).components() {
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

fn win32_separator(unit: u8) -> bool {
    unit == b'\\' || unit == b'/'
}

/// Node's internal `normalizeString(path, allowAboveRoot, '\\', isPathSeparator)`.
fn win32_normalize(path: &str, allow_above_root: bool) -> String {
    let bytes = path.as_bytes();
    let mut res = String::new();
    let mut last_segment_length: usize = 0;
    let mut last_slash: isize = -1;
    let mut dots: i32 = 0;
    let mut code: u8 = 0;
    let mut i: usize = 0;
    while i <= bytes.len() {
        if i < bytes.len() {
            code = bytes[i];
        } else if win32_separator(code) {
            break;
        } else {
            code = b'/';
        }
        if win32_separator(code) {
            if last_slash == i as isize - 1 || dots == 1 {
                // A repeated separator or a `.` segment adds nothing.
            } else if dots == 2 {
                let ends_in_dots = res.len() >= 2 && last_segment_length == 2 && res.ends_with("..");
                if !ends_in_dots {
                    if res.len() > 2 {
                        match res.rfind('\\') {
                            None => {
                                res.clear();
                                last_segment_length = 0;
                            }
                            Some(index) => {
                                res.truncate(index);
                                last_segment_length = res.len() - 1 - res.rfind('\\').map_or(usize::MAX, |p| p).wrapping_add(0);
                                last_segment_length = match res.rfind('\\') {
                                    Some(p) => res.len() - 1 - p,
                                    None => res.len(),
                                };
                            }
                        }
                        last_slash = i as isize;
                        dots = 0;
                        i += 1;
                        continue;
                    } else if !res.is_empty() {
                        res.clear();
                        last_segment_length = 0;
                        last_slash = i as isize;
                        dots = 0;
                        i += 1;
                        continue;
                    }
                }
                if allow_above_root {
                    res.push_str(if res.is_empty() { ".." } else { "\\.." });
                    last_segment_length = 2;
                }
            } else {
                let segment = &path[(last_slash + 1) as usize..i];
                if !res.is_empty() {
                    res.push('\\');
                }
                res.push_str(segment);
                last_segment_length = (i as isize - last_slash - 1) as usize;
            }
            last_slash = i as isize;
            dots = 0;
        } else if code == b'.' && dots != -1 {
            dots += 1;
        } else {
            dots = -1;
        }
        i += 1;
    }
    res
}

/// Node's `path.win32.resolve(...args)` (Node 24.22.3 `lib/path.js`). `drive_cwd(device)` is
/// `process.env['=' + device]`, the per-drive cwd Windows keeps; `process_cwd` is `process.cwd()`.
pub fn win32_resolve(
    args: &[&str],
    drive_cwd: &dyn Fn(&str) -> Option<String>,
    process_cwd: &str,
) -> String {
    let mut resolved_device = String::new();
    let mut resolved_tail = String::new();
    let mut resolved_absolute = false;
    let mut i = args.len() as isize - 1;
    while i >= -1 {
        let path: String = if i >= 0 {
            let path = args[i as usize];
            if path.is_empty() {
                i -= 1;
                continue;
            }
            path.to_string()
        } else if resolved_device.is_empty() {
            let path = process_cwd.to_string();
            let only_cwd = args.is_empty() || (args.len() == 1 && (args[0].is_empty() || args[0] == "."));
            if only_cwd && path.bytes().next().is_some_and(win32_separator) {
                return path.replace('/', "\\");
            }
            path
        } else {
            let path = drive_cwd(&resolved_device)
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| process_cwd.to_string());
            let head: String = path.chars().take(2).collect();
            if head.to_lowercase() != resolved_device.to_lowercase() && path.as_bytes().get(2) == Some(&b'\\') {
                format!("{resolved_device}\\")
            } else {
                path
            }
        };
        let bytes = path.as_bytes();
        let len = bytes.len();
        let mut root_end = 0;
        let mut device = String::new();
        let mut is_absolute = false;
        let code = bytes[0];
        if len == 1 {
            if win32_separator(code) {
                root_end = 1;
                is_absolute = true;
            }
        } else if win32_separator(code) {
            is_absolute = true;
            if win32_separator(bytes[1]) {
                let mut j = 2;
                let mut last = j;
                while j < len && !win32_separator(bytes[j]) {
                    j += 1;
                }
                if j < len && j != last {
                    let first_part = &path[last..j];
                    last = j;
                    while j < len && win32_separator(bytes[j]) {
                        j += 1;
                    }
                    if j < len && j != last {
                        last = j;
                        while j < len && !win32_separator(bytes[j]) {
                            j += 1;
                        }
                        if j == len || j != last {
                            if first_part != "." && first_part != "?" {
                                device = format!("\\\\{first_part}\\{}", &path[last..j]);
                                root_end = j;
                            } else {
                                device = format!("\\\\{first_part}");
                                root_end = 4;
                            }
                        }
                    }
                }
            } else {
                root_end = 1;
            }
        } else if code.is_ascii_alphabetic() && bytes[1] == b':' {
            device = path[..2].to_string();
            root_end = 2;
            if len > 2 && win32_separator(bytes[2]) {
                is_absolute = true;
                root_end = 3;
            }
        }
        if !device.is_empty() {
            if !resolved_device.is_empty() {
                if device.to_lowercase() != resolved_device.to_lowercase() {
                    i -= 1;
                    continue;
                }
            } else {
                resolved_device = device;
            }
        }
        if resolved_absolute {
            if !resolved_device.is_empty() {
                break;
            }
        } else {
            resolved_tail = format!("{}\\{resolved_tail}", &path[root_end..]);
            resolved_absolute = is_absolute;
            if is_absolute && !resolved_device.is_empty() {
                break;
            }
        }
        i -= 1;
    }
    let tail = win32_normalize(&resolved_tail, !resolved_absolute);
    if resolved_absolute {
        format!("{resolved_device}\\{tail}")
    } else {
        let joined = format!("{resolved_device}{tail}");
        if joined.is_empty() {
            ".".into()
        } else {
            joined
        }
    }
}

'''+s[b:]

a=s.index('/// A canonical path without Windows\' verbatim prefix where an ordinary spelling names the same file, as the')
b=s.index('fn realpath(path: &str)')
s=s[:a]+r'''/// libuv's `uv_fs_realpath` on Windows (`fs__realpath_handle`), whose result `fs.realpath` reports: the
/// `GetFinalPathNameByHandleW` name loses its `\\?\` prefix, `\\?\UNC\server\share` becomes `\\server\share`, with
/// no length limit (Rust's `canonicalize` keeps the prefix). Any other spelling is returned unchanged.
pub fn simplified(path: std::path::PathBuf) -> std::path::PathBuf {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let units: Vec<u16> = path.as_os_str().encode_wide().collect();
        match strip_verbatim(&units) {
            Some(stripped) => std::path::PathBuf::from(std::ffi::OsString::from_wide(&stripped)),
            None => path,
        }
    }
    #[cfg(not(windows))]
    {
        let units: Vec<u16> = path.to_string_lossy().encode_utf16().collect();
        match strip_verbatim(&units) {
            Some(stripped) => std::path::PathBuf::from(String::from_utf16_lossy(&stripped)),
            None => path,
        }
    }
}

fn strip_verbatim(units: &[u16]) -> Option<Vec<u16>> {
    let unc: Vec<u16> = r"\\?\UNC\".encode_utf16().collect();
    let long: Vec<u16> = r"\\?\".encode_utf16().collect();
    if units.starts_with(&unc) {
        // `w_realpath_ptr += 6; *w_realpath_ptr = L'\\'`: `\\?\UNC\x` -> `\\x`.
        let mut out = vec![u16::from(b'\\')];
        out.extend_from_slice(&units[7..]);
        return Some(out);
    }
    if units.starts_with(&long) {
        return Some(units[4..].to_vec());
    }
    None
}

'''+s[b:]
open(p,'w').write(s)
