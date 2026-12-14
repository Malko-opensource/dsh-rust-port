//! bundle-detail.ts with the `@deepseek-ai/dsh-plugin-detail` pieces it uses
//! (document.ts, files.ts, response.ts): a bundle's `meta.detail` document
//! or README, and the images beside it. An installed bundle is read from its
//! directory (an installation package from the packaged files); an offered
//! official bundle from the npm file CDNs through a [`Fetcher`].
use super::profile::{resolve_bundle_dir, BundleDir};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::remote_error::RemoteError;
use crate::plugin_host::BoxFuture;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// `DetailFailure`.
#[derive(Clone, Debug, PartialEq)]
pub struct DetailFailure {
    /// `too-large`, `network`, `denied`, `git-unavailable`, `invalid`.
    pub reason: &'static str,
    pub message: String,
}

fn failure(reason: &'static str, message: impl Into<String>) -> DetailFailure {
    DetailFailure { reason, message: message.into() }
}

fn too_large(label: &str, max: u64) -> DetailFailure {
    failure("too-large", format!("{label} exceeds {max} bytes"))
}

/// One HTTP answer (`FetchedBody`).
#[derive(Clone, Debug, PartialEq)]
pub enum FetchedBody {
    Ok(Vec<u8>),
    Status(u16),
}

/// `fetchBody(url, maxBytes, signal, options)`.
pub trait Fetcher: Send + Sync {
    fn get(&self, url: String, max: u64, timeout: Duration, signal: Option<Signal>) -> BoxFuture<'static, Result<FetchedBody, DetailFailure>>;
}

/// The network fetcher: GET following redirects within the origin (at most 3).
pub struct HttpFetcher;

impl Fetcher for HttpFetcher {
    fn get(&self, url: String, max: u64, timeout: Duration, signal: Option<Signal>) -> BoxFuture<'static, Result<FetchedBody, DetailFailure>> {
        Box::pin(async move {
            let client = reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(timeout)
                .build()
                .map_err(|e| failure("network", format!("Could not fetch {url}: {e}")))?;
            let origin = url::Url::parse(&url).map(|u| u.origin()).ok();
            let mut target = url.clone();
            let mut response = None;
            for _ in 0..=3 {
                let request = client.get(&target).send();
                let sent = match signal.clone() {
                    Some(mut signal) => tokio::select! {
                        sent = request => sent,
                        _ = signal.wait_for(|v| *v) => return Err(failure("network", "This operation was aborted")),
                    },
                    None => request.await,
                };
                let answer = sent.map_err(|e| failure("network", format!("Could not fetch {target}: {e}")))?;
                let location = answer
                    .status()
                    .is_redirection()
                    .then(|| answer.headers().get("location").and_then(|l| l.to_str().ok()).map(str::to_owned))
                    .flatten()
                    .and_then(|l| url::Url::parse(&target).ok()?.join(&l).ok());
                match location {
                    Some(next) if Some(next.origin()) == origin => target = next.to_string(),
                    _ => {
                        response = Some(answer);
                        break;
                    }
                }
            }
            let Some(answer) = response else { return Err(failure("network", format!("Could not fetch {url}: too many redirects"))) };
            if !answer.status().is_success() {
                return Ok(FetchedBody::Status(answer.status().as_u16()));
            }
            if answer.content_length().is_some_and(|len| len > max) {
                return Err(too_large(&url, max));
            }
            // The body is read chunk by chunk and stops at `max`, whatever the announced length.
            let mut answer = answer;
            let mut body = Vec::new();
            while let Some(chunk) = answer.chunk().await.map_err(|e| failure("network", format!("Could not read {url}: {e}")))? {
                body.extend_from_slice(&chunk);
                if body.len() as u64 > max {
                    return Err(too_large(&url, max));
                }
            }
            Ok(FetchedBody::Ok(body))
        })
    }
}

/// Every npm file CDN, in the default order (`NPM_FILE_SOURCES`).
pub const NPM_FILE_SOURCES: [&str; 3] = ["jsdelivr", "unpkg", "npmmirror"];

/// `npmFileSourceOrder(configured, preferred)`.
pub fn npm_file_source_order(configured: &[String], preferred: &[String]) -> Vec<String> {
    let mut first: Vec<String> = configured.iter().filter(|s| preferred.contains(s)).cloned().collect();
    first.sort_by_key(|s| preferred.iter().position(|p| p == s));
    let rest: Vec<String> = configured.iter().filter(|s| !first.contains(s)).cloned().collect();
    first.into_iter().chain(rest).collect()
}

/// `encodeURIComponent` of one path segment.
fn encode_component(segment: &str) -> String {
    let mut out = String::new();
    for byte in segment.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => out.push(byte as char),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

fn encode_path(path: &str) -> String {
    path.split('/').map(encode_component).collect::<Vec<_>>().join("/")
}

fn npm_file_url(source: &str, name: &str, version: &str, path: &str) -> String {
    match source {
        "jsdelivr" => format!("https://cdn.jsdelivr.net/npm/{name}@{version}/{}", encode_path(path)),
        "unpkg" => format!("https://unpkg.com/{name}@{version}/{}", encode_path(path)),
        _ => format!("https://registry.npmmirror.com/{name}/{version}/files/{}", encode_path(path)),
    }
}

/// README names tried where a source cannot list a directory (`README_NAMES`).
const README_NAMES: [&str; 5] = ["README.md", "readme.md", "Readme.md", "README.markdown", "README"];

fn join_path(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    }
}

/// `readmeName(names)`.
fn readme_name(names: &[String]) -> Option<String> {
    let rank = |name: &str| README_NAMES.iter().position(|n| *n == name).unwrap_or(README_NAMES.len());
    let mut found: Vec<&String> = names
        .iter()
        .filter(|name| {
            let lower = name.to_lowercase();
            lower == "readme" || lower == "readme.md" || lower == "readme.markdown"
        })
        .collect();
    found.sort_by(|a, b| rank(a).cmp(&rank(b)).then(a.cmp(b)));
    found.first().map(|s| s.to_string())
}

/// The files of one bundle (`DetailFiles`).
pub enum DetailFiles {
    Local { root: PathBuf },
    Embedded { dir: String },
    Npm { name: String, version: String, sources: Vec<String>, fetcher: Arc<dyn Fetcher>, timeout: Duration },
}

impl DetailFiles {
    /// `files.read(path, maxBytes, signal)`.
    pub async fn read(&self, path: &str, max: u64, signal: &Option<Signal>) -> Result<Option<Vec<u8>>, DetailFailure> {
        match self {
            DetailFiles::Local { root } => {
                let Ok(base) = std::fs::canonicalize(root) else { return Ok(None) };
                let Ok(file) = std::fs::canonicalize(path.split('/').fold(base.clone(), |p, s| p.join(s))) else { return Ok(None) };
                if file == base || !file.starts_with(&base) {
                    return Ok(None);
                }
                let Ok(info) = std::fs::symlink_metadata(&file) else { return Ok(None) };
                if !info.is_file() {
                    return Ok(None);
                }
                if info.len() > max {
                    return Err(too_large(path, max));
                }
                let Ok(bytes) = std::fs::read(&file) else { return Ok(None) };
                // The file can grow between its size check and its read.
                if bytes.len() as u64 > max {
                    return Err(too_large(path, max));
                }
                Ok(Some(bytes))
            }
            DetailFiles::Embedded { dir } => {
                let Ok(bytes) = crate::package_resources::bytes(&format!("{dir}/{path}")) else { return Ok(None) };
                if bytes.len() as u64 > max {
                    return Err(too_large(path, max));
                }
                Ok(Some(bytes.to_vec()))
            }
            DetailFiles::Npm { name, version, sources, fetcher, timeout } => {
                let mut failures = Vec::new();
                for source in sources {
                    let url = npm_file_url(source, name, version, path);
                    match fetcher.get(url.clone(), max, *timeout, signal.clone()).await {
                        Ok(FetchedBody::Ok(bytes)) => return Ok(Some(bytes)),
                        Ok(FetchedBody::Status(404)) => return Ok(None),
                        Ok(FetchedBody::Status(status)) => failures.push(format!("{url}: HTTP {status}")),
                        Err(error) if error.reason == "network" => failures.push(error.message),
                        Err(error) => return Err(error),
                    }
                }
                Err(failure("network", failures.join("; ")))
            }
        }
    }

    /// `files.readme(dir, maxBytes, signal)`: `(path, bytes)`.
    pub async fn readme(&self, dir: &str, max: u64, signal: &Option<Signal>) -> Result<Option<(String, Vec<u8>)>, DetailFailure> {
        if let DetailFiles::Local { root } = self {
            let base = dir.split('/').filter(|s| !s.is_empty()).fold(root.clone(), |p, s| p.join(s));
            let Ok(entries) = std::fs::read_dir(&base) else { return Ok(None) };
            let names: Vec<String> = entries
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_ok_and(|t| t.is_file() || t.is_symlink()))
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            let Some(name) = readme_name(&names) else { return Ok(None) };
            let path = join_path(dir, &name);
            return Ok(self.read(&path, max, signal).await?.map(|bytes| (path, bytes)));
        }
        for name in README_NAMES {
            let path = join_path(dir, name);
            if let Some(bytes) = self.read(&path, max, signal).await? {
                return Ok(Some((path, bytes)));
            }
        }
        Ok(None)
    }
}

/// `languageChain(language)`.
pub fn language_chain(language: &str) -> Result<Vec<String>, String> {
    let id = language.to_lowercase();
    let valid = {
        let mut parts = id.split('-');
        let first = parts.next().unwrap_or_default();
        (2..=8).contains(&first.len())
            && first.bytes().all(|b| b.is_ascii_lowercase())
            && parts.all(|p| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
    };
    if !valid {
        return Err(format!("Not a language id: {language}"));
    }
    let parts: Vec<&str> = id.split('-').collect();
    let mut chain: Vec<String> = (0..parts.len()).map(|i| parts[..parts.len() - i].join("-")).collect();
    if !chain.iter().any(|c| c == "en") {
        chain.push("en".into());
    }
    Ok(chain)
}

/// `detailPath(value, label)`.
fn detail_path(value: Option<&Value>, label: &str) -> Result<Option<String>, DetailFailure> {
    let Some(value) = value else { return Ok(None) };
    let invalid = |rule: &str| failure("invalid", format!("{label} {rule}"));
    let Some(text) = value.as_str().filter(|t| !t.trim().is_empty()) else { return Err(invalid("must be a non-empty string")) };
    let scheme = regex::Regex::new(r"^[A-Za-z][A-Za-z0-9+.-]*:").expect("pattern");
    if text.contains('\\') || scheme.is_match(text) || text.split('/').any(|s| matches!(s, "" | "." | "..")) {
        return Err(invalid("must be a relative path inside the package"));
    }
    let lower = text.to_lowercase();
    if !(lower.ends_with(".md") || lower.ends_with(".markdown")) {
        return Err(invalid("must name a Markdown file"));
    }
    Ok(Some(text.to_owned()))
}

async fn locale_detail(files: &DetailFiles, dir: &str, languages: &[String], max: u64, signal: &Option<Signal>) -> Result<Option<String>, DetailFailure> {
    for language in languages {
        let mut names = vec![language.clone()];
        let parts: Vec<&str> = language.split('-').collect();
        if parts.len() == 2 && (2..=3).contains(&parts[0].len()) && parts[1].len() == 2 && parts[1].bytes().all(|b| b.is_ascii_lowercase()) {
            let upper = format!("{}-{}", parts[0], parts[1].to_uppercase());
            if upper != *language {
                names.push(upper);
            }
        }
        for name in names {
            let path = join_path(dir, &format!("locale/{name}.json"));
            let Some(bytes) = files.read(&path, max, signal).await? else { continue };
            let parsed: Value = serde_json::from_str(&String::from_utf8_lossy(&bytes)).map_err(|e| failure("invalid", format!("{path}: {e}")))?;
            let detail = parsed.get("meta").filter(|m| m.is_object()).and_then(|m| m.get("detail"));
            if let Some(detail) = detail_path(detail, &format!("{path}: meta.detail"))? {
                return Ok(Some(detail));
            }
            break;
        }
    }
    Ok(None)
}

/// `markdownOf(bytes)`.
pub fn markdown_of(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(&text);
    let front = regex::Regex::new(r"^---\r?\n[\s\S]*?\r?\n---[ \t]*(?:\r?\n|$)").expect("pattern");
    front.replace(text, "").into_owned()
}

/// `readPackageDocument(files, dir, languages, maxBytes, signal)`.
pub async fn read_package_document(files: &DetailFiles, dir: &str, languages: &[String], max: u64, signal: &Option<Signal>) -> Result<Option<Value>, DetailFailure> {
    if let Some(detail) = locale_detail(files, dir, languages, max, signal).await? {
        let path = join_path(dir, &detail);
        let Some(bytes) = files.read(&path, max, signal).await? else {
            return Err(failure("invalid", format!("{path}, named by meta.detail, does not exist")));
        };
        return Ok(Some(json!({"origin": "locale", "path": path, "markdown": markdown_of(&bytes)})));
    }
    Ok(files.readme(dir, max, signal).await?.map(|(path, bytes)| json!({"origin": "readme", "path": path, "markdown": markdown_of(&bytes)})))
}

/// `decodeURIComponent`; `None` for a malformed escape.
fn decode_component(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = text.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// posix.normalize of a relative path.
fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") {
                    parts.pop();
                } else {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        ".".into()
    } else {
        parts.join("/")
    }
}

/// `detailImage(document, authored)`: `(path, mediaType)`.
pub fn detail_image(document: &str, authored: &str) -> Option<(String, &'static str)> {
    let cut = authored.find(['?', '#']).map_or(authored, |at| &authored[..at]);
    let decoded = decode_component(cut)?;
    if decoded.contains('\\') || decoded.contains('\0') {
        return None;
    }
    let path = match decoded.strip_prefix('/') {
        Some(rooted) => normalize(rooted),
        None => {
            let parent = document.rsplit_once('/').map_or("", |(dir, _)| dir);
            normalize(&join_path(parent, &decoded))
        }
    };
    if path == "." || path == ".." || path.starts_with("../") || path.starts_with('/') {
        return None;
    }
    let file = path.rsplit('/').next().unwrap_or(&path);
    let extension = file.rfind('.').filter(|at| *at > 0).map(|at| file[at..].to_lowercase())?;
    let media = match extension.as_str() {
        ".png" => "image/png",
        ".jpg" | ".jpeg" => "image/jpeg",
        ".gif" => "image/gif",
        ".webp" => "image/webp",
        ".avif" => "image/avif",
        ".svg" => "image/svg+xml",
        _ => return None,
    };
    Some((path, media))
}

/// Limits and sources of detail reads (`BundleDetailOptions`).
pub struct DetailOptions {
    pub profile_dir: PathBuf,
    pub max_document_bytes: u64,
    pub max_image_bytes: u64,
    pub npm_file_sources: Vec<String>,
    pub timeout: Duration,
    pub fetcher: Arc<dyn Fetcher>,
    pub lifetime: Option<Signal>,
}

fn unknown_bundle(name: &str, message: String) -> RemoteError {
    RemoteError::new("plugin-manager/unknown-bundle", message, json!({"name": name}))
}

fn remote_failure(error: DetailFailure) -> RemoteError {
    RemoteError::new("plugin-manager/detail-unavailable", error.message, json!({"reason": error.reason}))
}

/// `filesOf(bundle, preferred, options)`.
fn files_of(bundle: &Value, preferred: &[String], options: &DetailOptions) -> Result<Option<DetailFiles>, RemoteError> {
    let name = bundle["name"].as_str().unwrap_or_default();
    if bundle["availability"] != "missing" {
        return match resolve_bundle_dir(name, &options.profile_dir) {
            Ok(BundleDir::Local(root)) => Ok(Some(DetailFiles::Local { root })),
            Ok(BundleDir::Embedded(package)) => Ok(Some(DetailFiles::Embedded {
                dir: Path::new(&package.manifest).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
            })),
            Err(message) => Err(unknown_bundle(name, message)),
        };
    }
    let Some(version) = bundle.pointer("/installTarget/version").and_then(Value::as_str) else { return Ok(None) };
    if super::versions::valid(version).as_deref() != Some(version) {
        return Ok(None);
    }
    Ok(Some(DetailFiles::Npm {
        name: name.to_owned(),
        version: version.to_owned(),
        sources: npm_file_source_order(&options.npm_file_sources, preferred),
        fetcher: options.fetcher.clone(),
        timeout: options.timeout,
    }))
}

/// `readBundleDocument(bundle, language, preferred, options)`.
pub async fn read_bundle_document(bundle: &Value, language: &str, preferred: &[String], options: &DetailOptions) -> Result<Value, RemoteError> {
    let languages = language_chain(language)
        .map_err(|message| RemoteError::new("plugin-manager/invalid-language", message, json!({"language": language})))?;
    let Some(files) = files_of(bundle, preferred, options)? else { return Ok(json!({"status": "none"})) };
    let document = read_package_document(&files, "", &languages, options.max_document_bytes, &options.lifetime).await.map_err(remote_failure)?;
    Ok(match document {
        None => json!({"status": "none"}),
        Some(Value::Object(mut found)) => {
            let mut out = serde_json::Map::new();
            out.insert("status".into(), json!("found"));
            out.append(&mut found);
            Value::Object(out)
        }
        Some(other) => other,
    })
}

/// `readBundleImage(bundle, document, destination, preferred, options)`.
pub async fn read_bundle_image(bundle: &Value, document: &str, destination: &str, preferred: &[String], options: &DetailOptions) -> Result<Option<(Vec<u8>, &'static str)>, RemoteError> {
    let Some((path, media)) = detail_image(document, destination) else { return Ok(None) };
    let Some(files) = files_of(bundle, preferred, options)? else { return Ok(None) };
    Ok(files.read(&path, options.max_image_bytes, &options.lifetime).await.map_err(remote_failure)?.map(|bytes| (bytes, media)))
}

/// One HTTP response of the image route (`detailImageResponse`).
#[derive(Clone, Debug, PartialEq)]
pub struct DetailResponse {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

/// `detailImageResponse(outcome, cacheControl)`; `Err(reason)` is a failure.
pub fn detail_image_response(outcome: Result<Option<(Vec<u8>, &'static str)>, &str>, cache_control: &str) -> DetailResponse {
    let (status, body, media) = match outcome {
        Ok(Some((bytes, media))) => (200, bytes, Some(media)),
        Ok(None) => (404, b"not found".to_vec(), None),
        Err(reason) => (
            match reason {
                "too-large" => 413,
                "network" => 502,
                "denied" => 403,
                "git-unavailable" => 503,
                _ => 400,
            },
            reason.as_bytes().to_vec(),
            None,
        ),
    };
    DetailResponse {
        status,
        headers: vec![
            ("Content-Type", media.unwrap_or("text/plain; charset=utf-8").to_owned()),
            ("Cache-Control", if status == 200 { cache_control.to_owned() } else { "no-store".to_owned() }),
            ("X-Content-Type-Options", "nosniff".to_owned()),
            ("Content-Security-Policy", "sandbox; default-src 'none'; style-src 'unsafe-inline'".to_owned()),
        ],
        body,
    }
}

/// The Fetch route path (`DETAIL_FILE_PATH`).
pub const DETAIL_FILE_PATH: &str = "/api/plugin-manager/detail-file";

#[cfg(all(test, unix))]
mod tests;
