//! GitHub remote URL and pull request URL parsing (`packages/experimental/forge-github/src/urls.ts`).

use regex::Regex;
use std::sync::OnceLock;

/// Host, owner, and repository name addressed by a URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub host: String,
    pub owner: String,
    pub name: String,
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("static pattern"))
}

/// `[^\s]` of ECMAScript for the patterns below.
pub(crate) const NOT_SPACE: &str = r"[^\t\n\x0B\x0C\r \u{a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}]";
/// ECMAScript `.`.
pub(crate) const ANY: &str = r"[^\n\r\u{2028}\u{2029}]";

pub(crate) fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| {
        matches!(
            c,
            '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                ..='\u{200a}'
                    | '\u{2028}'
                    | '\u{2029}'
                    | '\u{202f}'
                    | '\u{205f}'
                    | '\u{3000}'
                    | '\u{feff}'
        )
    })
}

/// Whether GitHub permits the owner or repository segment and it is not a dot path.
pub fn is_segment(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
        && value != "."
        && value != ".."
}

/// Whether a value is a full 40- or 64-digit hexadecimal commit name.
pub fn is_commit(value: &str) -> bool {
    (value.len() == 40 || value.len() == 64) && value.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Whether a decimal number is a positive safe integer (`Number.isSafeInteger(n) && n > 0`).
pub fn positive_safe(number: f64) -> bool {
    number.is_finite()
        && number.trunc() == number
        && number > 0.0
        && number <= 9_007_199_254_740_991.0
}

/// `Number(digits)` is a safe integer, for a string of ASCII digits.
pub(crate) fn digits_safe(digits: &str) -> Option<u64> {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.len() > 16 {
        return None;
    }
    let value: u64 = if trimmed.is_empty() {
        0
    } else {
        trimmed.parse().ok()?
    };
    (value <= 9_007_199_254_740_991).then_some(value)
}

/// `checkedRepository`: validate the owner, name, and number inlined into requests.
pub fn checked_repository(owner: &str, name: &str, number: f64) -> Result<(), String> {
    if !is_segment(owner) || !is_segment(name) {
        return Err(format!(
            "forge-github: invalid repository {}",
            serde_json::to_string(&format!("{owner}/{name}")).expect("string")
        ));
    }
    if !positive_safe(number) {
        return Err(format!(
            "forge-github: invalid pull request number {}",
            js_number(number)
        ));
    }
    Ok(())
}

pub(crate) fn js_number(value: f64) -> String {
    if value.is_nan() {
        "NaN".into()
    } else if value.is_infinite() {
        if value > 0.0 { "Infinity" } else { "-Infinity" }.into()
    } else if value.trunc() == value && value.abs() < 1e21 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// The `(host, path)` of a remote URL in one of the shapes Git reports.
pub(crate) fn remote_parts(url: &str) -> Option<(String, String)> {
    static HTTP: OnceLock<Regex> = OnceLock::new();
    static SSH: OnceLock<Regex> = OnceLock::new();
    static SCP: OnceLock<Regex> = OnceLock::new();
    let trimmed = js_trim(url);
    let http = re(
        &HTTP,
        &format!(r"^(?i-u:https?)://(?:[^@/]+@)?([^/:]+(?::[0-9]+)?)/({ANY}+)$"),
    );
    let ssh = re(
        &SSH,
        &format!(r"^(?i-u:ssh|git)://(?:[^@/]+@)?([^/:]+)(?::[0-9]+)?/({ANY}+)$"),
    );
    if let Some(c) = http.captures(trimmed).or_else(|| ssh.captures(trimmed)) {
        return Some((c[1].to_string(), c[2].to_string()));
    }
    // `(?!\/\/)` after the colon: the colon is fixed, so the lookahead is checked afterwards.
    let scp = re(&SCP, &format!(r"^(?:[^@/:]+@)?([^/:]+):({ANY}+)$"));
    let c = scp.captures(trimmed)?;
    if c[2].starts_with("//") {
        return None;
    }
    Some((c[1].to_string(), c[2].to_string()))
}

/// `path.replace(/\/+$/, '').replace(/\.git$/i, '')`.
pub(crate) fn strip_remote_path(path: &str) -> &str {
    let path = path.trim_end_matches('/');
    let n = path.len();
    if n >= 4 && path.is_char_boundary(n - 4) && path[n - 4..].eq_ignore_ascii_case(".git") {
        &path[..n - 4]
    } else {
        path
    }
}

/// `parseRemoteUrl`.
pub fn parse_remote_url(url: &str) -> Option<Location> {
    let (host, path) = remote_parts(url)?;
    let parts: Vec<&str> = strip_remote_path(&path).split('/').collect();
    let [owner, name] = parts.as_slice() else {
        return None;
    };
    if !is_segment(owner) || !is_segment(name) {
        return None;
    }
    Some(Location {
        host: host.to_lowercase(),
        owner: owner.to_string(),
        name: name.to_string(),
    })
}

/// `parsePullRequestUrl`.
pub fn parse_pull_request_url(url: &str) -> Option<(Location, u64)> {
    static PULL: OnceLock<Regex> = OnceLock::new();
    let pull = re(
        &PULL,
        &format!(r"^(?i-u:https?)://([^/]+)/([^/]+)/([^/]+)/(?i-u:pull)/([0-9]+)(?:[/?#]{ANY}*)?$"),
    );
    let c = pull.captures(js_trim(url))?;
    let number = digits_safe(&c[4])?;
    if !is_segment(&c[2]) || !is_segment(&c[3]) || number == 0 {
        return None;
    }
    Some((
        Location {
            host: c[1].to_lowercase(),
            owner: c[2].to_string(),
            name: c[3].to_string(),
        },
        number,
    ))
}
