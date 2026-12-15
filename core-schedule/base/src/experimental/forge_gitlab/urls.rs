//! GitLab project and merge request URL parsing (`packages/experimental/forge-gitlab/src/urls.ts`).

use super::super::forge_github::urls::{
    digits_safe, is_segment, js_number, js_trim, positive_safe, remote_parts, strip_remote_path,
    ANY,
};
use super::uri::encode_uri_component;
use regex::Regex;
use std::sync::OnceLock;

/// Host, namespace path (`owner`), and project name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub host: String,
    pub owner: String,
    pub name: String,
}

/// `location(host, parts)`: at least two permitted segments; the last is the name.
pub fn location(host: &str, parts: &[&str]) -> Option<Location> {
    if parts.len() < 2 || !parts.iter().all(|p| is_segment(p)) {
        return None;
    }
    Some(Location {
        host: host.to_lowercase(),
        owner: parts[..parts.len() - 1].join("/"),
        name: parts[parts.len() - 1].to_string(),
    })
}

/// `checkedProject`: `owner/name` after validating every segment and the number.
pub fn checked_project(owner: &str, name: &str, number: f64) -> Result<String, String> {
    if !owner.split('/').all(is_segment) || !is_segment(name) {
        return Err(format!(
            "forge-gitlab: invalid project {}",
            serde_json::to_string(&format!("{owner}/{name}")).expect("string")
        ));
    }
    if !positive_safe(number) {
        return Err(format!(
            "forge-gitlab: invalid merge request number {}",
            js_number(number)
        ));
    }
    Ok(format!("{owner}/{name}"))
}

/// `mergeRequestPath`: `projects/<encoded project>/merge_requests/<n>`.
pub fn merge_request_path(owner: &str, name: &str, number: f64) -> Result<String, String> {
    let project = checked_project(owner, name, number)?;
    Ok(format!(
        "projects/{}/merge_requests/{}",
        encode_uri_component(&project),
        js_number(number)
    ))
}

/// `parseRemoteUrl`.
pub fn parse_remote_url(url: &str) -> Option<Location> {
    let (host, path) = remote_parts(url)?;
    let parts: Vec<&str> = strip_remote_path(&path).split('/').collect();
    location(&host, &parts)
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("static pattern"))
}

fn numbered(url: &str, kinds: &str, cell: &'static OnceLock<Regex>) -> Option<(Location, String)> {
    let pattern = re(
        cell,
        &format!(r"^(?i-u:https?)://([^/]+)/({ANY}+?)/-/(?i-u:{kinds})/([0-9]+)(?:[/?#]{ANY}*)?$"),
    );
    let c = pattern.captures(js_trim(url))?;
    let parts: Vec<&str> = c[2].split('/').collect();
    Some((location(&c[1], &parts)?, c[3].to_string()))
}

/// `parseMergeRequestUrl`.
pub fn parse_merge_request_url(url: &str) -> Option<(Location, u64)> {
    static MR: OnceLock<Regex> = OnceLock::new();
    let (location, digits) = numbered(url, "merge_requests", &MR)?;
    let number = digits_safe(&digits)?;
    (number > 0).then_some((location, number))
}

/// `parseIssueUrl`; the number is `Number(digits)` unchecked, as in the original.
pub fn parse_issue_url(url: &str) -> Option<(Location, f64)> {
    static ISSUE: OnceLock<Regex> = OnceLock::new();
    let (location, digits) = numbered(url, "issues|work_items", &ISSUE)?;
    Some((location, digits.parse::<f64>().unwrap_or(f64::NAN)))
}

/// `encodedPath`: each segment `encodeURIComponent`-encoded.
pub fn encoded_path(path: &str) -> String {
    path.split('/')
        .map(encode_uri_component)
        .collect::<Vec<_>>()
        .join("/")
}

/// `avatarUrlOf`: a host-relative avatar path made absolute.
pub fn avatar_url_of(host: &str, url: Option<&str>) -> Option<String> {
    match url {
        Some(url) if url.starts_with('/') => Some(format!("https://{host}{url}")),
        other => other.map(str::to_string),
    }
}
