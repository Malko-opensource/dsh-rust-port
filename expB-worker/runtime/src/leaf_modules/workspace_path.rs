//! Workspace path and display helpers (`packages/util/workspace-path/src/index.ts`), over
//! JavaScript UTF-16 strings. Both `/` and `\` spellings are accepted, as the Host accepts both.

use super::js_ops::{encode_uri_component, units};

const SLASH: u16 = b'/' as u16;
const BACK: u16 = b'\\' as u16;
const DOT: u16 = b'.' as u16;

fn is_sep(unit: u16) -> bool {
    unit == SLASH || unit == BACK
}

/// A Windows drive (`C:\`, `c:/`) or UNC (`\\`) prefix.
fn is_windows_style_path(value: &[u16]) -> bool {
    let drive = value.len() >= 3
        && u8::try_from(value[0]).is_ok_and(|b| b.is_ascii_alphabetic())
        && value[1] == u16::from(b':')
        && is_sep(value[2]);
    drive || value.starts_with(&[BACK, BACK])
}

/// Drops every trailing `/` and `\`.
fn trim_trailing_separators(path: &[u16]) -> &[u16] {
    let end = path.iter().rposition(|&u| !is_sep(u)).map_or(0, |i| i + 1);
    &path[..end]
}

/// Whether a path is absolute in either spelling: POSIX, a Windows drive or UNC.
pub fn is_absolute_workspace_path(path: &[u16]) -> bool {
    path.first() == Some(&SLASH) || is_windows_style_path(path)
}

/// Joins a Workspace-relative path to the Workspace root; absolute paths and a missing root
/// return the path unchanged, and leading `./` segments are dropped.
pub fn resolve_workspace_path(cwd: Option<&[u16]>, path: &[u16]) -> Vec<u16> {
    if is_absolute_workspace_path(path) {
        return path.to_vec();
    }
    let Some(cwd) = cwd.filter(|c| !c.is_empty()) else {
        return path.to_vec();
    };
    let separator = if is_windows_style_path(cwd) && cwd.contains(&BACK) {
        BACK
    } else {
        SLASH
    };
    let mut relative = path;
    loop {
        if relative.first().is_some_and(|&u| is_sep(u)) {
            relative = &relative[1..];
        } else if relative.first() == Some(&DOT) && relative.get(1).is_some_and(|&u| is_sep(u)) {
            relative = &relative[2..];
        } else {
            break;
        }
    }
    let mut out = trim_trailing_separators(cwd).to_vec();
    out.push(separator);
    out.extend_from_slice(relative);
    out
}

/// Abbreviates a POSIX home directory and its descendants to `~` for display.
pub fn abbreviate_home_path(path: &[u16], home: Option<&[u16]>) -> Vec<u16> {
    let Some(home) = home.filter(|h| !h.is_empty()) else {
        return path.to_vec();
    };
    if is_windows_style_path(path) || is_windows_style_path(home) {
        return path.to_vec();
    }
    let root_end = home.iter().rposition(|&u| u != SLASH).map_or(0, |i| i + 1);
    let root = &home[..root_end];
    if root.is_empty() {
        return path.to_vec();
    }
    let path_end = path.iter().rposition(|&u| u != SLASH).map_or(0, |i| i + 1);
    if &path[..path_end] == root {
        return units("~");
    }
    if path.len() > root.len() && path.starts_with(root) && path[root.len()] == SLASH {
        let mut out = units("~");
        out.extend_from_slice(&path[root.len()..]);
        return out;
    }
    path.to_vec()
}

/// The final non-empty segment of a Workspace path, or empty for a separator-only path.
pub fn workspace_title_of(path: &[u16]) -> Vec<u16> {
    let trimmed = trim_trailing_separators(path);
    let start = trimmed
        .iter()
        .rposition(|&u| is_sep(u))
        .map_or(0, |i| i + 1);
    trimmed[start..].to_vec()
}

/// The directories through the last separator, and the final segment after it.
pub fn path_parts_of(path: &[u16]) -> (Vec<u16>, Vec<u16>) {
    let trimmed = trim_trailing_separators(path);
    if trimmed.is_empty() {
        return (Vec::new(), path.to_vec());
    }
    let cut = trimmed
        .iter()
        .rposition(|&u| is_sep(u))
        .map_or(0, |i| i + 1);
    (trimmed[..cut].to_vec(), trimmed[cut..].to_vec())
}

/// Strips the Workspace root from a path rooted there (display only).
pub fn relativize_to_cwd(text: &[u16], cwd: Option<&[u16]>) -> Vec<u16> {
    let Some(cwd) = cwd.filter(|c| !c.is_empty()) else {
        return text.to_vec();
    };
    let root = trim_trailing_separators(cwd);
    if text.len() > root.len() && text.starts_with(root) && is_sep(text[root.len()]) {
        return text[root.len() + 1..].to_vec();
    }
    text.to_vec()
}

/// Why [`file_media_url`] could not build an address the original would build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaUrlError {
    /// `encodeURIComponent` met a lone surrogate (`URIError`).
    Malformed,
    /// `new URL` rejected the base (`TypeError`).
    InvalidBase,
}

/// The authenticated file route for an absolute native path under an HTTP(S) application base or
/// `dsh-app://app/`; `Ok(None)` for other transports, relative, UNC-like or control-bearing paths.
pub fn file_media_url(base: &[u16], path: &[u16]) -> Result<Option<String>, MediaUrlError> {
    let http = base.starts_with(&units("http:")) || base.starts_with(&units("https:"));
    if (!http && !base.starts_with(&units("dsh-app://app/")))
        || !is_absolute_workspace_path(path)
        || (path.len() >= 2 && is_sep(path[0]) && is_sep(path[1]))
        || path.iter().any(|&u| u <= 0x1f || u == 0x7f)
    {
        return Ok(None);
    }
    let encoded = encode_uri_component(path).ok_or(MediaUrlError::Malformed)?;
    let base = String::from_utf16_lossy(base);
    let relative = format!("api/file?path={encoded}");
    match url::Url::parse(&base).and_then(|base| base.join(&relative)) {
        Ok(href) => Ok(Some(href.into())),
        Err(url::ParseError::IdnaError) => ascii_punycode_href(&base, &relative)
            .map(Some)
            .ok_or(MediaUrlError::InvalidBase),
        Err(_) => Err(MediaUrlError::InvalidBase),
    }
}

/// Node's URL parser takes an all-ASCII host as it is (lower-cased), `xn--` labels included,
/// without decoding their Punycode; the `url` crate validates those labels. For such a base, the
/// `xn--` prefixes are parsed under a placeholder and restored in the result's host.
fn ascii_punycode_href(base: &str, relative: &str) -> Option<String> {
    let scheme_end = base.find(':')? + 1;
    let rest = &base[scheme_end..];
    let authority_start = scheme_end + (rest.len() - rest.trim_start_matches(['/', '\\']).len());
    let authority_end = base[authority_start..]
        .find(['/', '\\', '?', '#'])
        .map_or(base.len(), |end| authority_start + end);
    let raw_authority = &base[authority_start..authority_end];
    // The host (after any userinfo) is percent-decoded before Node reads it; escapes of plain
    // host characters are decoded here so the `xn--` prefix is seen the same way.
    let host_start = raw_authority.rfind('@').map_or(0, |at| at + 1);
    let authority = format!(
        "{}{}",
        &raw_authority[..host_start],
        decode_host_escapes(&raw_authority[host_start..])
    );
    let authority = authority.as_str();
    if !authority.is_ascii() || !authority.to_ascii_lowercase().contains("xn--") {
        return None;
    }
    let mut marker = String::from("zqxnmarker");
    while base.to_ascii_lowercase().contains(&marker) {
        marker.push('q');
    }
    let mut masked = String::with_capacity(authority.len());
    let mut at = 0;
    while at < authority.len() {
        if authority[at..].len() >= 4 && authority[at..at + 4].eq_ignore_ascii_case("xn--") {
            masked.push_str(&marker);
            at += 4;
        } else {
            masked.push_str(&authority[at..at + 1]);
            at += 1;
        }
    }
    let masked_base = format!(
        "{}{masked}{}",
        &base[..authority_start],
        &base[authority_end..]
    );
    let href: String = url::Url::parse(&masked_base)
        .ok()?
        .join(relative)
        .ok()?
        .into();
    let host_start = href.find("://")? + 3;
    let host_end = href[host_start..]
        .find('/')
        .map_or(href.len(), |end| host_start + end);
    Some(format!(
        "{}{}{}",
        &href[..host_start],
        href[host_start..host_end].replace(&marker, "xn--"),
        &href[host_end..]
    ))
}

/// `fileAddressFor`: the `dsh-resource://file/session/…` address of a path as a caller holds it,
/// absolute whenever the Workspace root is known.
pub fn file_address_for(
    session_id: &[u16],
    cwd: Option<&[u16]>,
    path: &[u16],
) -> Result<String, &'static str> {
    crate::file_address::session_file_address(session_id, &resolve_workspace_path(cwd, path))
}

/// Decodes `%HH` escapes of ASCII letters, digits, `-` and `.` in a URL host; other escapes stay.
fn decode_host_escapes(host: &str) -> String {
    let bytes = host.as_bytes();
    let mut out = String::with_capacity(host.len());
    let mut at = 0;
    while at < bytes.len() {
        let decoded = (bytes[at] == b'%')
            .then(|| host.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok())
            .filter(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.'));
        match decoded {
            Some(b) => {
                out.push(char::from(b));
                at += 3;
            }
            None => {
                let ch = host[at..].chars().next().unwrap_or_default();
                out.push(ch);
                at += ch.len_utf8().max(1);
            }
        }
    }
    out
}
