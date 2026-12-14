//! Pure helpers of the plugin detail file sources (`packages/util/plugin-detail/src/files.ts`):
//! root-relative path joining, README selection, npm CDN ordering and URL path encoding. The
//! local and CDN readers themselves stay with the I/O layer.

use super::js_ops::{encode_uri_component, units};

/// Why a detail read failed (`DetailFailureReason`, `types.ts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetailFailureReason {
    TooLarge,
    Network,
    Denied,
    GitUnavailable,
    Invalid,
}

impl DetailFailureReason {
    /// The reason's wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TooLarge => "too-large",
            Self::Network => "network",
            Self::Denied => "denied",
            Self::GitUnavailable => "git-unavailable",
            Self::Invalid => "invalid",
        }
    }
}

/// `DetailFailure`: a read that must not fall back, with its reason and diagnostic (UTF-16, as
/// the diagnostic quotes caller text such as a locale file path).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailFailure {
    pub reason: DetailFailureReason,
    pub message: Vec<u16>,
}

/// README file names in preference order.
pub const README_NAMES: [&str; 5] = [
    "README.md",
    "readme.md",
    "Readme.md",
    "README.markdown",
    "README",
];

/// `joinPath`: `name` under the root-relative `dir` (`''` for the root).
pub fn join_path(dir: &[u16], name: &[u16]) -> Vec<u16> {
    if dir.is_empty() {
        return name.to_vec();
    }
    let mut out = dir.to_vec();
    out.push(u16::from(b'/'));
    out.extend_from_slice(name);
    out
}

/// One unit of `/^readme(?:\.md|\.markdown)?$/iu`: ASCII case-insensitive, plus the Kelvin sign,
/// which simple case folding maps to `k`.
fn folds_to(unit: u16, letter: u8) -> bool {
    let lower = if (0x41..=0x5a).contains(&unit) {
        unit + 32
    } else {
        unit
    };
    lower == u16::from(letter) || (letter == b'k' && unit == 0x212a)
}

fn matches_folded(text: &[u16], pattern: &str) -> bool {
    text.len() == pattern.len()
        && text
            .iter()
            .zip(pattern.bytes())
            .all(|(&u, b)| folds_to(u, b))
}

fn is_readme(name: &[u16]) -> bool {
    ["readme", "readme.md", "readme.markdown"]
        .iter()
        .any(|p| matches_folded(name, p))
}

/// `readmeName`: the README entry of a directory listing by the order of [`README_NAMES`], then by
/// name (UTF-16 order).
pub fn readme_name(names: &[Vec<u16>]) -> Option<Vec<u16>> {
    let rank = |name: &[u16]| {
        README_NAMES
            .iter()
            .position(|known| units(known) == name)
            .unwrap_or(README_NAMES.len())
    };
    names
        .iter()
        .filter(|name| is_readme(name))
        .min_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.cmp(b)))
        .cloned()
}

/// Every npm file CDN, in the default order.
pub const NPM_FILE_SOURCES: [&str; 3] = ["jsdelivr", "unpkg", "npmmirror"];

/// `npmFileSourceOrder`: the configured CDNs a caller prefers, in preferred order, then the other
/// configured ones in configured order.
pub fn npm_file_source_order<'a>(configured: &[&'a str], preferred: &[&str]) -> Vec<&'a str> {
    let index = |s: &str| preferred.iter().position(|p| *p == s);
    let mut first: Vec<&'a str> = configured
        .iter()
        .copied()
        .filter(|s| index(s).is_some())
        .collect();
    first.sort_by_key(|s| index(s));
    let rest: Vec<&'a str> = configured
        .iter()
        .copied()
        .filter(|s| !first.contains(s))
        .collect();
    first.extend(rest);
    first
}

/// `encodePath`: each `/`-separated segment percent-encoded; `None` for a lone surrogate
/// (`URIError`).
pub fn encode_path(path: &[u16]) -> Option<String> {
    let segments: Option<Vec<String>> = path
        .split(|&u| u == u16::from(b'/'))
        .map(encode_uri_component)
        .collect();
    segments.map(|s| s.join("/"))
}
