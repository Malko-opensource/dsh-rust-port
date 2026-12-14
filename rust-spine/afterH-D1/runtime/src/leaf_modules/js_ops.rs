//! JavaScript string and `node:path` operations over UTF-16 code units, shared by the leaf
//! modules. Every module under `leaf_modules` reaches these through `super::js_ops`, so the
//! rust-anything comparison crates can include the same files unchanged.

/// `String.prototype.trim` whitespace: WhiteSpace and LineTerminator code points.
pub fn is_space(unit: u16) -> bool {
    matches!(
        unit,
        0x09..=0x0d
            | 0x20
            | 0xa0
            | 0x1680
            | 0x2000..=0x200a
            | 0x2028
            | 0x2029
            | 0x202f
            | 0x205f
            | 0x3000
            | 0xfeff
    )
}

/// `String.prototype.trim`.
pub fn trim(units: &[u16]) -> &[u16] {
    trim_end(trim_start(units))
}

/// `String.prototype.trimStart`.
pub fn trim_start(units: &[u16]) -> &[u16] {
    let start = units
        .iter()
        .position(|&u| !is_space(u))
        .unwrap_or(units.len());
    &units[start..]
}

/// `String.prototype.trimEnd`.
pub fn trim_end(units: &[u16]) -> &[u16] {
    let end = units
        .iter()
        .rposition(|&u| !is_space(u))
        .map_or(0, |i| i + 1);
    &units[..end]
}

/// UTF-16 code units of a Rust string.
pub fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// `String.prototype.indexOf` from `from`.
pub fn index_of(haystack: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return Some(from.min(haystack.len()));
    }
    if needle.len() > haystack.len() {
        return None;
    }
    (from..=haystack.len() - needle.len()).find(|&i| &haystack[i..i + needle.len()] == needle)
}

/// `String.prototype.lastIndexOf`.
pub fn last_index_of(haystack: &[u16], needle: &[u16]) -> Option<usize> {
    if needle.len() > haystack.len() {
        return None;
    }
    (0..=haystack.len() - needle.len())
        .rev()
        .find(|&i| &haystack[i..i + needle.len()] == needle)
}

/// `String.prototype.split` on a literal separator. An empty separator splits into single
/// UTF-16 code units (none for empty text), as JavaScript does.
pub fn split<'a>(text: &'a [u16], separator: &[u16]) -> Vec<&'a [u16]> {
    if separator.is_empty() {
        return text.chunks(1).collect();
    }
    let mut parts = Vec::new();
    let mut start = 0;
    while let Some(at) = index_of(text, separator, start) {
        parts.push(&text[start..at]);
        start = at + separator.len();
    }
    parts.push(&text[start..]);
    parts
}

/// `text.split(/\r?\n/)`.
pub fn split_lines(text: &[u16]) -> Vec<&[u16]> {
    let mut parts = split(text, &[0x0a]);
    let last = parts.len() - 1;
    for part in &mut parts[..last] {
        if part.last() == Some(&0x0d) {
            *part = &part[..part.len() - 1];
        }
    }
    parts
}

/// `Object.prototype` members by property name (what a plain object's property lookup finds
/// for a key it does not own), with the `name` each one has: the functions
/// carry their function name (`constructor` is `Object`), `__proto__` is `Object.prototype`
/// itself, which has no `name`.
pub const OBJECT_PROTOTYPE_MEMBERS: [(&str, Option<&str>); 12] = [
    ("constructor", Some("Object")),
    ("__proto__", None),
    ("toString", Some("toString")),
    ("toLocaleString", Some("toLocaleString")),
    ("valueOf", Some("valueOf")),
    ("hasOwnProperty", Some("hasOwnProperty")),
    ("isPrototypeOf", Some("isPrototypeOf")),
    ("propertyIsEnumerable", Some("propertyIsEnumerable")),
    ("__defineGetter__", Some("__defineGetter__")),
    ("__defineSetter__", Some("__defineSetter__")),
    ("__lookupGetter__", Some("__lookupGetter__")),
    ("__lookupSetter__", Some("__lookupSetter__")),
];

/// Whether a property key is an array index, which JavaScript objects enumerate first in
/// ascending numeric order.
pub fn is_array_index(key: &[u16]) -> bool {
    if key.is_empty() || key.len() > 10 || !key.iter().all(|u| (0x30..=0x39).contains(u)) {
        return false;
    }
    if key.len() > 1 && key[0] == 0x30 {
        return false;
    }
    let value = key.iter().fold(0u64, |n, &u| n * 10 + u64::from(u - 0x30));
    value < 4_294_967_295
}

/// Orders `(key, value)` entries the way a JavaScript object built from them in this order
/// enumerates its own properties: array indexes first, ascending, then the rest as inserted.
pub fn object_order<V>(entries: Vec<(Vec<u16>, V)>) -> Vec<(Vec<u16>, V)> {
    let (mut indexes, rest): (Vec<_>, Vec<_>) =
        entries.into_iter().partition(|(k, _)| is_array_index(k));
    indexes.sort_by(|(a, _), (b, _)| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    indexes.extend(rest);
    indexes
}

const SLASH: u16 = b'/' as u16;
const DOT: u16 = b'.' as u16;

/// Node's `normalizeString` for POSIX separators.
fn normalize_string(path: &[u16], allow_above_root: bool) -> Vec<u16> {
    let mut res: Vec<u16> = Vec::new();
    let mut last_segment_length = 0usize;
    let mut last_slash: isize = -1;
    let mut dots: isize = 0;
    for i in 0..=path.len() {
        let code = if i < path.len() { path[i] } else { SLASH };
        if code == SLASH {
            let index = i as isize;
            if last_slash == index - 1 || dots == 1 {
                // Repeated separator or a `.` segment.
            } else if dots == 2 {
                let ends_with_dot_dot = res.len() >= 2
                    && last_segment_length == 2
                    && res[res.len() - 1] == DOT
                    && res[res.len() - 2] == DOT;
                if !ends_with_dot_dot {
                    if res.len() > 2 {
                        match res.iter().rposition(|&u| u == SLASH) {
                            None => {
                                res.clear();
                                last_segment_length = 0;
                            }
                            Some(at) => {
                                res.truncate(at);
                                let previous = res
                                    .iter()
                                    .rposition(|&u| u == SLASH)
                                    .map_or(-1, |p| p as isize);
                                last_segment_length = (res.len() as isize - 1 - previous) as usize;
                            }
                        }
                        last_slash = index;
                        dots = 0;
                        continue;
                    } else if !res.is_empty() {
                        res.clear();
                        last_segment_length = 0;
                        last_slash = index;
                        dots = 0;
                        continue;
                    }
                }
                if allow_above_root {
                    if !res.is_empty() {
                        res.push(SLASH);
                    }
                    res.extend_from_slice(&[DOT, DOT]);
                    last_segment_length = 2;
                }
            } else {
                if !res.is_empty() {
                    res.push(SLASH);
                }
                res.extend_from_slice(&path[(last_slash + 1) as usize..i]);
                last_segment_length = (index - last_slash - 1) as usize;
            }
            last_slash = index;
            dots = 0;
        } else if code == DOT && dots != -1 {
            dots += 1;
        } else {
            dots = -1;
        }
    }
    res
}

/// `path.posix.isAbsolute`.
pub fn posix_is_absolute(path: &[u16]) -> bool {
    path.first() == Some(&SLASH)
}

/// `path.posix.normalize`.
pub fn posix_normalize(path: &[u16]) -> Vec<u16> {
    if path.is_empty() {
        return vec![DOT];
    }
    let absolute = posix_is_absolute(path);
    let trailing = path.last() == Some(&SLASH);
    let mut out = normalize_string(path, !absolute);
    if out.is_empty() {
        if absolute {
            return vec![SLASH];
        }
        return if trailing {
            vec![DOT, SLASH]
        } else {
            vec![DOT]
        };
    }
    if trailing {
        out.push(SLASH);
    }
    if absolute {
        out.insert(0, SLASH);
    }
    out
}

/// `path.posix.join`.
pub fn posix_join(parts: &[&[u16]]) -> Vec<u16> {
    let mut joined: Vec<u16> = Vec::new();
    let mut any = false;
    for part in parts.iter().filter(|p| !p.is_empty()) {
        if any {
            joined.push(SLASH);
        }
        joined.extend_from_slice(part);
        any = true;
    }
    if !any {
        return vec![DOT];
    }
    posix_normalize(&joined)
}

/// The file-system path Node opens for a JavaScript string: lone surrogates become U+FFFD.
pub fn fs_path(path: &[u16]) -> std::path::PathBuf {
    std::path::PathBuf::from(String::from_utf16_lossy(path))
}

/// `encodeURIComponent`; `None` for a lone surrogate (`URIError`).
pub fn encode_uri_component(text: &[u16]) -> Option<String> {
    let text = String::from_utf16(text).ok()?;
    let mut out = String::with_capacity(text.len());
    for &b in text.as_bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn split_matches_js_for_empty_separators() {
        let u = |t: &str| t.encode_utf16().collect::<Vec<u16>>();
        assert!(super::split(&[], &[] as &[u16]).is_empty());
        let text = u("a😀");
        assert_eq!(super::split(&text, &[] as &[u16]).len(), 3);
        assert_eq!(super::split(&[] as &[u16], &u(",")), vec![&[] as &[u16]]);
        assert_eq!(super::split(&u(",a,"), &u(",")).len(), 3);
    }

    use super::*;

    fn join(parts: &[&str]) -> String {
        let owned: Vec<Vec<u16>> = parts.iter().map(|p| units(p)).collect();
        let refs: Vec<&[u16]> = owned.iter().map(Vec::as_slice).collect();
        String::from_utf16_lossy(&posix_join(&refs))
    }

    #[test]
    fn posix_join_matches_node() {
        assert_eq!(join(&["a", ".local", "share"]), "a/.local/share");
        assert_eq!(join(&["", ".local", "share"]), ".local/share");
        assert_eq!(join(&["/a/../..", "b"]), "/b");
        assert_eq!(join(&["a/../..", "b"]), "../b");
        assert_eq!(join(&["", ""]), ".");
        assert_eq!(join(&["a/b/", "../"]), "a/");
    }

    #[test]
    fn split_lines_keeps_lone_carriage_returns() {
        let text = units("a\r\r\nb\rc\n\r");
        let lines: Vec<String> = split_lines(&text)
            .iter()
            .map(|l| String::from_utf16_lossy(l))
            .collect();
        assert_eq!(lines, ["a\r", "b\rc", "\r"]);
    }
}
