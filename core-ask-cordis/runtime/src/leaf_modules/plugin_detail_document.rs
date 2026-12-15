//! Plugin detail document selection (`packages/util/plugin-detail/src/document.ts`): the
//! language chain a document is chosen in, `meta.detail` validation, Markdown decoding and the
//! images beside a document. Paths are `/`-separated (`node:path` POSIX rules), UTF-16.

use super::js_ops::{posix_join, posix_normalize, units};
use super::plugin_detail_files::{DetailFailure, DetailFailureReason};
use crate::native_path_ops::{self as path_ops, Flavor};
use crate::wire::WireText;

/// `languageChain`: the lower-cased language, each shorter prefix, then `en`, without repeats.
/// `Err` (`Not a language id: <language>`) for anything but a BCP 47-like id.
pub fn language_chain(language: &str) -> Result<Vec<String>, String> {
    let id = language.to_lowercase();
    let mut parts = id.split('-');
    let first_ok = parts
        .next()
        .is_some_and(|p| (2..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_lowercase()));
    let rest_ok = parts.all(|p| {
        (1..=8).contains(&p.len())
            && p.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    });
    if !first_ok || !rest_ok {
        return Err(format!("Not a language id: {language}"));
    }
    let parts: Vec<&str> = id.split('-').collect();
    let mut chain: Vec<String> = Vec::new();
    for end in (1..=parts.len()).rev() {
        let candidate = parts[..end].join("-");
        if !chain.contains(&candidate) {
            chain.push(candidate);
        }
    }
    if !chain.iter().any(|c| c == "en") {
        chain.push("en".into());
    }
    Ok(chain)
}

/// A `meta.detail` value as the locale file holds it.
#[derive(Clone, Debug, PartialEq)]
pub enum DetailValue<'a> {
    Absent,
    Text(&'a [u16]),
    /// Any value that is not a string.
    Other,
}

/// `detailPath`: a `/`-separated relative Markdown path inside the package, `Ok(None)` when
/// absent, otherwise a [`DetailFailure`] with reason `invalid` and the diagnostic `<label> <rule>`.
pub fn detail_path(
    value: DetailValue<'_>,
    label: &[u16],
) -> Result<Option<Vec<u16>>, DetailFailure> {
    let invalid = |rule: &str| {
        let mut message = label.to_vec();
        message.push(u16::from(b' '));
        message.extend(rule.encode_utf16());
        DetailFailure {
            reason: DetailFailureReason::Invalid,
            message,
        }
    };
    let text = match value {
        DetailValue::Absent => return Ok(None),
        DetailValue::Text(text) if !super::js_ops::trim(text).is_empty() => text,
        _ => return Err(invalid("must be a non-empty string")),
    };
    let has_scheme = {
        let colon = text.iter().position(|&u| u == u16::from(b':'));
        colon.is_some_and(|at| {
            at > 0
                && u8::try_from(text[0]).is_ok_and(|b| b.is_ascii_alphabetic())
                && text[1..at].iter().all(|&u| {
                    u8::try_from(u)
                        .is_ok_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'))
                })
        })
    };
    let bad_segment = text
        .split(|&u| u == u16::from(b'/'))
        .any(|s| s.is_empty() || s == units(".").as_slice() || s == units("..").as_slice());
    if text.contains(&u16::from(b'\\')) || has_scheme || bad_segment {
        return Err(invalid("must be a relative path inside the package"));
    }
    // `/\.(?:md|markdown)$/iu`: ASCII letters fold, and so does the Kelvin sign (to `k`).
    let lower: Vec<u16> = text
        .iter()
        .map(|&u| match u {
            0x41..=0x5a => u + 32,
            0x212a => u16::from(b'k'),
            _ => u,
        })
        .collect();
    if !lower.ends_with(&units(".md")) && !lower.ends_with(&units(".markdown")) {
        return Err(invalid("must name a Markdown file"));
    }
    Ok(Some(text.to_vec()))
}

/// `markdownOf`: UTF-8 (non-fatal) without a byte order mark or a leading YAML front matter
/// block.
pub fn markdown_of(bytes: &[u8]) -> Vec<u16> {
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    let mut text: Vec<u16> = String::from_utf8_lossy(bytes).encode_utf16().collect();
    if text.first() == Some(&0xfeff) {
        text.remove(0);
    }
    strip_front_matter(&text).to_vec()
}

/// `/^---\r?\n[\s\S]*?\r?\n---[ \t]*(?:\r?\n|$)/`: the shortest leading front matter block.
fn strip_front_matter(text: &[u16]) -> &[u16] {
    let lf = u16::from(b'\n');
    let cr = u16::from(b'\r');
    let dash = u16::from(b'-');
    let Some(body_start) = (if text.starts_with(&[dash, dash, dash, lf]) {
        Some(4)
    } else if text.starts_with(&[dash, dash, dash, cr, lf]) {
        Some(5)
    } else {
        None
    }) else {
        return text;
    };
    // The lazy body ends at the first `\r?\n---[ \t]*(\r?\n|$)` that completes.
    let mut at = body_start;
    while at < text.len() {
        let newline = if text[at] == lf {
            Some(at + 1)
        } else if text[at] == cr && text.get(at + 1) == Some(&lf) {
            Some(at + 2)
        } else {
            None
        };
        let closing = newline.filter(|&after| text[after..].starts_with(&[dash, dash, dash]));
        if let Some(after) = closing {
            let mut end = after + 3;
            while text
                .get(end)
                .is_some_and(|&u| u == u16::from(b' ') || u == u16::from(b'\t'))
            {
                end += 1;
            }
            if end == text.len() {
                return &text[end..];
            }
            if text[end] == lf {
                return &text[end + 1..];
            }
            if text[end] == cr && text.get(end + 1) == Some(&lf) {
                return &text[end + 2..];
            }
        }
        at += 1;
    }
    text
}

/// Image file types served beside a document, by lower-case extension.
const IMAGE_TYPES: [(&str, &str); 7] = [
    (".png", "image/png"),
    (".jpg", "image/jpeg"),
    (".jpeg", "image/jpeg"),
    (".gif", "image/gif"),
    (".webp", "image/webp"),
    (".avif", "image/avif"),
    (".svg", "image/svg+xml"),
];

/// `decodeURIComponent`; `None` for a malformed escape or encoded UTF-8 (`URIError`).
pub fn decode_uri_component(text: &[u16]) -> Option<Vec<u16>> {
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;
    let hex = |u: u16| {
        u8::try_from(u)
            .ok()
            .and_then(|b| char::from(b).to_digit(16))
            .map(|d| d as u8)
    };
    while i < text.len() {
        if text[i] != u16::from(b'%') {
            out.push(text[i]);
            i += 1;
            continue;
        }
        let byte_at = |j: usize| -> Option<u8> {
            if text.get(j) != Some(&u16::from(b'%')) {
                return None;
            }
            Some(hex(*text.get(j + 1)?)? << 4 | hex(*text.get(j + 2)?)?)
        };
        let first = byte_at(i)?;
        let length = match first {
            0x00..=0x7f => 1,
            0xc2..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf4 => 4,
            _ => return None,
        };
        let mut bytes = vec![first];
        for k in 1..length {
            let b = byte_at(i + 3 * k)?;
            if b & 0xc0 != 0x80 {
                return None;
            }
            bytes.push(b);
        }
        let decoded = std::str::from_utf8(&bytes).ok()?;
        out.extend(decoded.encode_utf16());
        i += 3 * length;
    }
    Some(out)
}

/// `detailImage`: the image path inside the files and its media type for a destination a document
/// writes (relative to the document, or to the root with a leading `/`; query and fragment
/// ignored); `None` for a malformed destination, one that leaves the root, or another type.
pub fn detail_image(document: &[u16], authored: &[u16]) -> Option<(Vec<u16>, &'static str)> {
    let cut = authored
        .iter()
        .position(|&u| u == u16::from(b'?') || u == u16::from(b'#'))
        .unwrap_or(authored.len());
    let decoded = decode_uri_component(&authored[..cut])?;
    if decoded.contains(&u16::from(b'\\')) || decoded.contains(&0) {
        return None;
    }
    let path = if decoded.first() == Some(&u16::from(b'/')) {
        posix_normalize(&decoded[1..])
    } else {
        let dir = path_ops::dirname(Flavor::Posix, &WireText(document.to_vec()));
        posix_normalize(&posix_join(&[&dir.0, &decoded]))
    };
    if path == units(".")
        || path.starts_with(&units("../"))
        || path == units("..")
        || path_ops::is_absolute(Flavor::Posix, &WireText(path.clone()))
    {
        return None;
    }
    let extension = path_ops::extname(Flavor::Posix, &WireText(path.clone())).0;
    let extension = String::from_utf16_lossy(&extension).to_lowercase();
    IMAGE_TYPES
        .iter()
        .find(|(ext, _)| *ext == extension)
        .map(|(_, media)| (path, *media))
}
