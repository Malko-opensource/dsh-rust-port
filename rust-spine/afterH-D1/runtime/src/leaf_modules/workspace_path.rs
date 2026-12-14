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

/// Node's URL parser (ada) takes a host that is ASCII after percent-decoding as it is,
/// lower-cased, `xn--` labels included, without decoding their Punycode; the `url` crate
/// validates those labels and fails. For such a base, only the hostname is swapped for a
/// placeholder label the `url` crate accepts; userinfo, port, path, query and fragment keep their
/// WHATWG parsing in the `url` crate, and the decoded, lower-cased hostname replaces the
/// placeholder in the result. `None` when Node would also fail.
fn ascii_punycode_href(base: &str, relative: &str) -> Option<String> {
    // WHATWG input preprocessing, as the URL parser applies it before anything else: strip
    // leading and trailing C0 controls and spaces, then remove every tab, LF and CR.
    let base: String = base
        .trim_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    let (host_start, host_end) = hostname_span(&base)?;
    let host = percent_decode_ascii(&base[host_start..host_end])?.to_ascii_lowercase();
    if host.is_empty()
        || !host.contains("xn--")
        || host.chars().any(is_forbidden_domain_code_point)
        || ends_in_a_number(&host)
    {
        return None;
    }
    const PLACEHOLDER: &str = "zqhostmarker";
    let masked = format!("{}{PLACEHOLDER}{}", &base[..host_start], &base[host_end..]);
    let joined = url::Url::parse(&masked).ok()?.join(relative).ok()?;
    if joined.host_str() != Some(PLACEHOLDER) {
        // `relative` named its own host.
        return Some(joined.into());
    }
    // Put the host back between the parsed host boundaries.
    Some(format!(
        "{}{host}{}",
        &joined[..url::Position::BeforeHost],
        &joined[url::Position::AfterHost..]
    ))
}

/// The byte span of the hostname in a special-scheme URL: after `scheme://` (slashes or
/// backslashes) and any userinfo (up to the last `@` of the authority), up to the port's `:`
/// (outside brackets) or the end of the authority (`/`, `\`, `?`, `#`).
fn hostname_span(base: &str) -> Option<(usize, usize)> {
    let scheme_end = base.find(':')? + 1;
    let rest = &base[scheme_end..];
    let authority_start = scheme_end + (rest.len() - rest.trim_start_matches(['/', '\\']).len());
    let authority_end = base[authority_start..]
        .find(['/', '\\', '?', '#'])
        .map_or(base.len(), |end| authority_start + end);
    let authority = &base[authority_start..authority_end];
    let host_start = authority.rfind('@').map_or(0, |at| at + 1);
    let mut in_brackets = false;
    let mut host_end = authority.len();
    for (index, ch) in authority[host_start..].char_indices() {
        match ch {
            '[' => in_brackets = true,
            ']' => in_brackets = false,
            ':' if !in_brackets => {
                host_end = host_start + index;
                break;
            }
            _ => {}
        }
    }
    Some((authority_start + host_start, authority_start + host_end))
}

/// Percent-decodes a hostname; `None` unless the decoded bytes are ASCII.
fn percent_decode_ascii(host: &str) -> Option<String> {
    let bytes = host.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = |b: u8| char::from(b).to_digit(16);
        let escape = (bytes[at] == b'%')
            .then(|| Some(hex(*bytes.get(at + 1)?)? * 16 + hex(*bytes.get(at + 2)?)?))
            .flatten();
        match escape {
            Some(byte) => {
                out.push(u8::try_from(byte).ok()?);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    let text = String::from_utf8(out).ok()?;
    text.is_ascii().then_some(text)
}

/// WHATWG forbidden domain code points among ASCII characters.
fn is_forbidden_domain_code_point(ch: char) -> bool {
    ch <= '\u{1f}' || ch == '\u{7f}' || " #%/:<>?@[\\]^|".contains(ch)
}

/// WHATWG "ends in a number": such a host is parsed as IPv4, which a host with an `xn--` label
/// never is.
fn ends_in_a_number(host: &str) -> bool {
    let mut labels: Vec<&str> = host.split('.').collect();
    if labels.last() == Some(&"") && labels.len() > 1 {
        labels.pop();
    }
    let last = labels.last().copied().unwrap_or_default();
    (!last.is_empty() && last.bytes().all(|b| b.is_ascii_digit()))
        || last
            .strip_prefix("0x")
            .is_some_and(|hex| hex.bytes().all(|b| b.is_ascii_hexdigit()))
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
