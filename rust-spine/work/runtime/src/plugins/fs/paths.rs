//! Node `path` operations the fs packages use, in the host flavor (`path`
//! is `path.win32` on Windows and `path.posix` elsewhere), over Rust strings.
//! Paths with lone surrogates cannot be spelled here (known difference: Node
//! keeps them in a JavaScript string; Rust paths come in as UTF-8).
use crate::leaf_modules::js_ops::posix_normalize;
use crate::native_path_ops::{self, Flavor};
use crate::wire::WireText;

pub const WINDOWS: bool = cfg!(windows);

/// `path.sep`.
pub fn sep() -> &'static str {
    if WINDOWS {
        "\\"
    } else {
        "/"
    }
}

fn wire(text: &str) -> WireText {
    WireText(text.encode_utf16().collect())
}

fn string(text: WireText) -> String {
    String::from_utf16_lossy(&text.0)
}

/// `path.isAbsolute`.
pub fn is_absolute(path: &str) -> bool {
    native_path_ops::is_absolute(Flavor::host(), &wire(path))
}

/// `path.dirname`.
pub fn dirname(path: &str) -> String {
    string(native_path_ops::dirname(Flavor::host(), &wire(path)))
}

/// `path.basename`.
pub fn basename(path: &str) -> String {
    string(native_path_ops::basename(Flavor::host(), &wire(path), None))
}

/// `path.extname`.
pub fn extname(path: &str) -> String {
    string(native_path_ops::extname(Flavor::host(), &wire(path)))
}

/// `path.join`.
pub fn join(parts: &[&str]) -> String {
    let units: Vec<Vec<u16>> = parts.iter().map(|p| p.encode_utf16().collect()).collect();
    let slices: Vec<&[u16]> = units.iter().map(Vec::as_slice).collect();
    String::from_utf16_lossy(&Flavor::host().join(&slices))
}

/// `process.cwd()`.
pub fn process_cwd() -> String {
    std::env::current_dir()
        .map(|dir| dir.to_string_lossy().into_owned())
        .unwrap_or_else(|_| sep().to_owned())
}

/// `path.posix.resolve(...args)`.
pub fn posix_resolve(args: &[&str], cwd: &str) -> String {
    let mut resolved = String::new();
    let mut absolute = false;
    for arg in args.iter().rev().copied().chain(std::iter::once(cwd)) {
        if absolute {
            break;
        }
        if arg.is_empty() {
            continue;
        }
        resolved = if resolved.is_empty() {
            arg.to_owned()
        } else {
            format!("{arg}/{resolved}")
        };
        absolute = arg.starts_with('/');
    }
    let units: Vec<u16> = if absolute {
        resolved.encode_utf16().collect()
    } else {
        format!("/{resolved}").encode_utf16().collect()
    };
    let mut normalized = String::from_utf16_lossy(&posix_normalize(&units));
    if normalized.len() > 1 && normalized.ends_with('/') {
        normalized.pop();
    }
    normalized
}

/// `path.resolve(...args)` in the host flavor.
pub fn resolve(args: &[&str]) -> String {
    let cwd = process_cwd();
    if WINDOWS {
        crate::experimental::worktree::spec::win32_resolve(
            args,
            &|device| std::env::var(format!("={device}")).ok(),
            &cwd,
        )
    } else {
        posix_resolve(args, &cwd)
    }
}

/// `path.posix.relative(from, to)` over already-resolved inputs.
fn posix_relative(from: &str, to: &str) -> String {
    if from == to {
        return String::new();
    }
    let from: Vec<u16> = from.encode_utf16().collect();
    let to: Vec<u16> = to.encode_utf16().collect();
    let slash = b'/' as u16;
    let (from_start, from_end) = (1usize, from.len());
    let from_len = from_end - from_start;
    let to_start = 1usize;
    let to_len = to.len() - to_start;
    let length = from_len.min(to_len);
    let mut last_common_sep: isize = -1;
    let mut i = 0usize;
    while i < length {
        let code = from[from_start + i];
        if code != to[to_start + i] {
            break;
        } else if code == slash {
            last_common_sep = i as isize;
        }
        i += 1;
    }
    if i == length {
        if to_len > length {
            if to[to_start + i] == slash {
                return String::from_utf16_lossy(&to[to_start + i + 1..]);
            }
            if i == 0 {
                return String::from_utf16_lossy(&to[to_start + i..]);
            }
        } else if from_len > length {
            if from[from_start + i] == slash {
                last_common_sep = i as isize;
            } else if i == 0 {
                last_common_sep = 0;
            }
        }
    }
    let mut out = String::new();
    let mut j = (from_start as isize + last_common_sep + 1) as usize;
    while j <= from_end {
        if j == from_end || from[j] == slash {
            out.push_str(if out.is_empty() { ".." } else { "/.." });
        }
        j += 1;
    }
    let tail_start = (to_start as isize + last_common_sep) as usize;
    format!("{out}{}", String::from_utf16_lossy(&to[tail_start..]))
}

/// `path.win32.relative(from, to)` over already-resolved inputs.
fn win32_relative(from_orig: &str, to_orig: &str) -> String {
    if from_orig == to_orig {
        return String::new();
    }
    let from_lower = from_orig.to_lowercase();
    let to_lower = to_orig.to_lowercase();
    if from_lower == to_lower {
        return String::new();
    }
    let from_orig_u: Vec<u16> = from_orig.encode_utf16().collect();
    let to_orig_u: Vec<u16> = to_orig.encode_utf16().collect();
    let from: Vec<u16> = from_lower.encode_utf16().collect();
    let to: Vec<u16> = to_lower.encode_utf16().collect();
    if from_orig_u.len() != from.len() || to_orig_u.len() != to.len() {
        let mut from_split: Vec<&str> = from_orig.split('\\').collect();
        let mut to_split: Vec<&str> = to_orig.split('\\').collect();
        if from_split.last() == Some(&"") {
            from_split.pop();
        }
        if to_split.last() == Some(&"") {
            to_split.pop();
        }
        let length = from_split.len().min(to_split.len());
        let mut i = 0;
        while i < length {
            if from_split[i].to_lowercase() != to_split[i].to_lowercase() {
                break;
            }
            i += 1;
        }
        if i == 0 {
            return to_orig.to_owned();
        } else if i == length {
            if to_split.len() > length {
                return to_split[i..].join("\\");
            }
            if from_split.len() > length {
                return format!("{}..", "..\\".repeat(from_split.len() - 1 - i));
            }
            return String::new();
        }
        return format!(
            "{}{}",
            "..\\".repeat(from_split.len() - i),
            to_split[i..].join("\\")
        );
    }
    let back = b'\\' as u16;
    let mut from_start = 0usize;
    while from_start < from.len() && from[from_start] == back {
        from_start += 1;
    }
    let mut from_end = from.len();
    while from_end > from_start + 1 && from[from_end - 1] == back {
        from_end -= 1;
    }
    let from_len = from_end - from_start;
    let mut to_start = 0usize;
    while to_start < to.len() && to[to_start] == back {
        to_start += 1;
    }
    let mut to_end = to.len();
    while to_end > to_start + 1 && to[to_end - 1] == back {
        to_end -= 1;
    }
    let to_len = to_end - to_start;
    let length = from_len.min(to_len);
    let mut last_common_sep: isize = -1;
    let mut i = 0usize;
    while i < length {
        let code = from[from_start + i];
        if code != to[to_start + i] {
            break;
        } else if code == back {
            last_common_sep = i as isize;
        }
        i += 1;
    }
    if i != length {
        if last_common_sep == -1 {
            return to_orig.to_owned();
        }
    } else {
        if to_len > length {
            if to[to_start + i] == back {
                return String::from_utf16_lossy(&to_orig_u[to_start + i + 1..]);
            }
            if i == 2 {
                return String::from_utf16_lossy(&to_orig_u[to_start + i..]);
            }
        }
        if from_len > length {
            if from[from_start + i] == back {
                last_common_sep = i as isize;
            } else if i == 2 {
                last_common_sep = 3;
            }
        }
        if last_common_sep == -1 {
            last_common_sep = 0;
        }
    }
    let mut out = String::new();
    let mut j = (from_start as isize + last_common_sep + 1) as usize;
    while j <= from_end {
        if j == from_end || from[j] == back {
            out.push_str(if out.is_empty() { ".." } else { "\\.." });
        }
        j += 1;
    }
    let mut start = (to_start as isize + last_common_sep) as usize;
    if !out.is_empty() {
        return format!(
            "{out}{}",
            String::from_utf16_lossy(&to_orig_u[start..to_end])
        );
    }
    if to_orig_u.get(start) == Some(&back) {
        start += 1;
    }
    String::from_utf16_lossy(&to_orig_u[start.min(to_end)..to_end])
}

/// `path.relative(from, to)` in the host flavor.
pub fn relative(from: &str, to: &str) -> String {
    if from == to {
        return String::new();
    }
    let from = resolve(&[from]);
    let to = resolve(&[to]);
    if WINDOWS {
        win32_relative(&from, &to)
    } else {
        posix_relative(&from, &to)
    }
}

/// `os.homedir()` (libuv `uv_os_homedir`): `HOME` (`USERPROFILE` on
/// Windows) when set, else the account's profile directory from the system
/// user database (`getpwuid_r` / `GetUserProfileDirectoryW`).
pub fn homedir() -> String {
    let var = if WINDOWS { "USERPROFILE" } else { "HOME" };
    if let Some(value) = std::env::var_os(var) {
        return value.to_string_lossy().into_owned();
    }
    #[allow(deprecated)]
    std::env::home_dir()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// `path.toNamespacedPath(path)` (Windows long-path form; identity elsewhere).
pub fn to_namespaced_path(path: &str) -> String {
    if !WINDOWS || path.is_empty() {
        return path.to_owned();
    }
    let resolved = resolve(&[path]);
    let bytes = resolved.as_bytes();
    if resolved.len() <= 2 {
        return path.to_owned();
    }
    if bytes[0] == b'\\' {
        if bytes[1] == b'\\' && bytes[2] != b'?' && bytes[2] != b'.' {
            return format!("\\\\?\\UNC\\{}", &resolved[2..]);
        }
    } else if bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\' {
        return format!("\\\\?\\{resolved}");
    }
    resolved
}

/// `pathToFileURL(path).href`.
pub fn path_to_file_url(path: &str) -> String {
    let resolved = resolve(&[path]);
    let mut keep_trailing = path.ends_with('/') || (WINDOWS && path.ends_with('\\'));
    if resolved.ends_with(sep()) {
        keep_trailing = false;
    }
    let mut spelled = if WINDOWS {
        resolved.replace('\\', "/")
    } else {
        resolved
    };
    if keep_trailing {
        spelled.push('/');
    }
    let (host, rest) = if WINDOWS && spelled.starts_with("//") {
        let tail = &spelled[2..];
        match tail.find('/') {
            Some(at) => (tail[..at].to_owned(), tail[at..].to_owned()),
            None => (tail.to_owned(), String::new()),
        }
    } else {
        (String::new(), spelled)
    };
    let mut encoded = String::new();
    for ch in rest.chars() {
        match ch {
            '%' => encoded.push_str("%25"),
            '\\' if !WINDOWS => encoded.push_str("%5C"),
            '\n' => encoded.push_str("%0A"),
            '\r' => encoded.push_str("%0D"),
            '\t' => encoded.push_str("%09"),
            '#' => encoded.push_str("%23"),
            '?' => encoded.push_str("%3F"),
            ' ' => encoded.push_str("%20"),
            '"' => encoded.push_str("%22"),
            '<' => encoded.push_str("%3C"),
            '>' => encoded.push_str("%3E"),
            '`' => encoded.push_str("%60"),
            '{' => encoded.push_str("%7B"),
            '}' => encoded.push_str("%7D"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                encoded.push_str(&format!("%{:02X}", c as u32));
            }
            c if !c.is_ascii() => {
                let mut buf = [0u8; 4];
                for byte in c.encode_utf8(&mut buf).bytes() {
                    encoded.push_str(&format!("%{byte:02X}"));
                }
            }
            c => encoded.push(c),
        }
    }
    if WINDOWS && host.is_empty() {
        format!("file:///{}", encoded.trim_start_matches('/'))
    } else {
        format!("file://{host}{encoded}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected values recorded from Node 24 `path.posix`.
    #[test]
    fn posix_resolve_and_relative_match_node() {
        assert_eq!(posix_resolve(&["/a/b", "c/../d/"], "/x"), "/a/b/d");
        assert_eq!(posix_resolve(&["rel"], "/x/y"), "/x/y/rel");
        assert_eq!(posix_resolve(&["/"], "/x"), "/");
        assert_eq!(posix_relative("/a/b", "/a/b/c/d"), "c/d");
        assert_eq!(posix_relative("/a/b/c", "/a/b"), "..");
        assert_eq!(posix_relative("/a/b", "/a/c"), "../c");
        assert_eq!(posix_relative("/", "/a"), "a");
        assert_eq!(posix_relative("/a", "/"), "..");
        assert_eq!(posix_relative("/a/bc", "/a/b"), "../b");
    }

    #[test]
    fn win32_relative_matches_node() {
        assert_eq!(win32_relative("C:\\a\\b", "C:\\a\\b\\c"), "c");
        assert_eq!(win32_relative("C:\\a\\b", "c:\\A\\B"), "");
        assert_eq!(win32_relative("C:\\a\\b", "C:\\a\\x"), "..\\x");
        assert_eq!(win32_relative("C:\\a", "D:\\a"), "D:\\a");
        assert_eq!(win32_relative("C:\\", "C:\\a"), "a");
    }
}
