//! The ordinary update check against the packaged feed (original
//! update-coordinator.ts over electron-updater's generic provider; feed URL,
//! headers, candidate and limits as desktop/src/update_feed.rs has them).
//! The check only: download and installation are a later step.
use super::eligibility;
use reqwest::{Client, Url};
use std::{io::Write, path::Path, time::Duration};
use yaml_rust2::{Yaml, YamlLoader};

const MAX_METADATA: usize = 1024 * 1024;
/// Idle timeout override (`DSH_DESKTOP_UPDATE_HTTP_IDLE_TIMEOUT_MS`).
pub const IDLE_TIMEOUT: &str = "DSH_DESKTOP_UPDATE_HTTP_IDLE_TIMEOUT_MS";
const DEFAULT_TIMEOUT_MS: u64 = 60_000;

/// The feed configuration file beside the app (`app-update.yml`).
pub const CONFIG_FILE: &str = "app-update.yml";

pub fn yaml(text: &str) -> Result<Yaml, &'static str> {
    let docs = YamlLoader::load_from_str(text).map_err(|_| "Invalid update metadata YAML")?;
    match docs.as_slice() {
        [doc] if doc.as_hash().is_some() => Ok(doc.clone()),
        _ => Err("Expected one update metadata mapping"),
    }
}

/// HTTPS, or HTTP to a loopback host; no credentials.
pub fn permitted_url(url: &Url) -> bool {
    let local = url
        .host_str()
        .is_some_and(|host| host == "localhost" || host.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback()));
    (url.scheme() == "https" || (url.scheme() == "http" && local)) && url.host().is_some() && url.username().is_empty() && url.password().is_none()
}

/// `<url>/<channel>[-mac].yml` for a generic provider.
pub fn feed_url(config: &Yaml, channel: &str, os: &str) -> Result<Url, String> {
    if config["provider"].as_str() != Some("generic") || !matches!(channel, "stable" | "nightly") {
        return Err("Unsupported desktop feed configuration".into());
    }
    let url = config["url"].as_str().ok_or("Missing desktop feed URL")?;
    let mut base = Url::parse(url).map_err(|_| "Invalid desktop feed URL")?;
    if !permitted_url(&base) {
        return Err("Desktop feed requires HTTPS or local HTTP".into());
    }
    let query = base.query().map(str::to_owned);
    {
        let mut path = base.path_segments_mut().map_err(|_| "Invalid desktop feed path")?;
        path.pop_if_empty();
        let suffix = if os == "macos" { "-mac" } else { "" };
        path.push(&format!("{channel}{suffix}.yml"));
    }
    base.set_fragment(None);
    base.set_query(query.as_deref());
    Ok(base)
}

/// The offered version, when it is newer than `installed` and admitted.
pub fn candidate(metadata: &str, installed: &str, release: Option<&semver::Version>, device: uuid::Uuid) -> Result<Option<String>, String> {
    let doc = yaml(metadata)?;
    let text = doc["version"].as_str().ok_or("Missing desktop update version")?;
    let invalid = || "Invalid desktop update version".to_owned();
    if eligibility::version(text)
        .ok_or_else(invalid)?
        .cmp_precedence(&eligibility::version(installed).ok_or_else(invalid)?)
        .is_le()
        || !eligibility::allows(&doc, release, device)
    {
        return Ok(None);
    }
    if doc["files"].as_vec().is_none_or(|files| files.is_empty()) && doc["path"].as_str().is_none() {
        return Err("No desktop update file metadata".into());
    }
    Ok(Some(text.to_owned()))
}

/// The staging id kept beside the shell's data (`.updaterId`).
pub fn device_id(dir: &Path) -> Result<uuid::Uuid, String> {
    let path = dir.join(".updaterId");
    let read = || {
        let uuid = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
        uuid::Uuid::parse_str(uuid.trim()).map_err(|error| error.to_string())
    };
    if path.exists() {
        return read();
    }
    std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let mut staged = tempfile::NamedTempFile::new_in(dir).map_err(|error| error.to_string())?;
    staged.write_all(uuid::Uuid::new_v4().to_string().as_bytes()).map_err(|error| error.to_string())?;
    match staged.persist_noclobber(&path) {
        Ok(_) => read(),
        Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => read(),
        Err(error) => Err(error.to_string()),
    }
}

/// Transport failures in the words the failure classifier knows.
fn transport_error(error: reqwest::Error) -> String {
    if error.is_timeout() {
        "ETIMEDOUT".into()
    } else if error.is_connect() {
        "ERR_CONNECTION_CLOSED".into()
    } else {
        "Desktop feed request failed".into()
    }
}

fn metadata_limit(bytes: &[u8]) -> Result<&str, String> {
    if bytes.len() > MAX_METADATA {
        return Err("Desktop metadata exceeds size limit".into());
    }
    std::str::from_utf8(bytes).map_err(|_| "Desktop metadata must be UTF-8".into())
}

/// What a check needs to know about this install.
#[derive(Debug, Clone)]
pub struct Install {
    /// `app-update.yml`.
    pub config: std::path::PathBuf,
    /// Where `.updaterId` lives.
    pub data: std::path::PathBuf,
    pub client_version: String,
    pub bundled_version: String,
    /// `stable` / `nightly`, whether the user chose it, and the settings version.
    pub channel: String,
    pub channel_source: &'static str,
    pub config_version: String,
}

fn platform_header(os: &str) -> &'static str {
    match os {
        "macos" => "desktop-mac",
        "windows" => "desktop-win",
        _ => "desktop-linux",
    }
}

/// One check: `Some(version)` when a newer admitted release is offered.
pub async fn check(install: &Install) -> Result<Option<String>, String> {
    let os = std::env::consts::OS;
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        _ => return Err("Unsupported desktop feed architecture".into()),
    };
    let raw_config = std::fs::read(&install.config).map_err(|error| error.to_string())?;
    let config = yaml(metadata_limit(&raw_config)?)?;
    let url = feed_url(&config, &install.channel, os)?;
    let device = device_id(&install.data)?;
    let timeout = std::env::var(IDLE_TIMEOUT).ok().and_then(|text| text.parse::<u64>().ok()).filter(|v| *v > 0).unwrap_or(DEFAULT_TIMEOUT_MS);
    let origin = url.origin();
    let client = Client::builder()
        .read_timeout(Duration::from_millis(timeout))
        .connect_timeout(Duration::from_millis(timeout))
        .redirect(reqwest::redirect::Policy::custom(move |attempt| {
            if attempt.previous().len() < 10 && attempt.url().origin() == origin { attempt.follow() } else { attempt.stop() }
        }))
        .build()
        .map_err(transport_error)?;
    let staging_id = device.to_string();
    let request = client
        .get(url)
        .header("cache-control", "no-cache")
        .header(eligibility::STAGING_HEADER, staging_id.as_str())
        .header("x-dsh-config-version", install.config_version.as_str())
        .header("x-client-update-channel", install.channel.as_str())
        .header("x-client-channel-source", install.channel_source)
        .header("x-client-version", install.client_version.as_str())
        .header("x-client-bundled-dsh-version", install.bundled_version.as_str())
        .header("x-client-platform", platform_header(os))
        .header("x-client-arch", arch)
        .header("x-client-device-id", staging_id.as_str());
    let mut response = request.send().await.map_err(transport_error)?;
    if !response.status().is_success() {
        return Err("Desktop feed request failed".into());
    }
    let mut bytes = Vec::new();
    while let Some(part) = response.chunk().await.map_err(transport_error)? {
        if bytes.len().saturating_add(part.len()) > MAX_METADATA {
            return Err("Desktop metadata exceeds size limit".into());
        }
        bytes.extend_from_slice(&part);
    }
    let release = eligibility::windows_release()?;
    candidate(metadata_limit(&bytes)?, &install.client_version, release.as_ref(), device)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::fixture::{Reply, Responder};

    #[test]
    fn the_feed_url_names_the_channel_and_platform() {
        let config = yaml("provider: generic\nurl: https://dl.example/desktop/?k=1#x\n").unwrap();
        assert_eq!(feed_url(&config, "nightly", "macos").unwrap().as_str(), "https://dl.example/desktop/nightly-mac.yml?k=1");
        assert_eq!(feed_url(&config, "stable", "windows").unwrap().as_str(), "https://dl.example/desktop/stable.yml?k=1");
        assert!(feed_url(&config, "beta", "macos").is_err());
        assert!(feed_url(&yaml("provider: github\nurl: https://x/").unwrap(), "stable", "macos").is_err());
        for url in ["http://dl.example/", "https://u:p@dl.example/"] {
            assert!(feed_url(&yaml(&format!("provider: generic\nurl: {url}")).unwrap(), "stable", "macos").is_err(), "{url}");
        }
        for url in ["http://127.0.0.1:9/", "http://localhost/", "http://[::1]/"] {
            assert!(feed_url(&yaml(&format!("provider: generic\nurl: \"{url}\"")).unwrap(), "stable", "macos").is_ok(), "{url}");
        }
    }

    #[test]
    fn only_a_newer_admitted_release_is_a_candidate() {
        let device = uuid::Uuid::nil();
        let newer = "version: 1.3.0\nfiles:\n  - url: a.zip\n";
        assert_eq!(candidate(newer, "1.2.0", None, device).unwrap(), Some("1.3.0".into()));
        assert_eq!(candidate(newer, "1.3.0", None, device).unwrap(), None);
        assert_eq!(candidate(newer, "1.3.0+build", None, device).unwrap(), None);
        assert_eq!(candidate("version: 1.3.0-nightly.2\npath: a.zip\n", "1.3.0-nightly.1", None, device).unwrap(), Some("1.3.0-nightly.2".into()));
        assert!(candidate("version: 2.0.0\n", "1.0.0", None, device).is_err());
        assert!(candidate("version: nope\npath: a\n", "1.0.0", None, device).is_err());
        // A staged rollout at 0 % admits nobody.
        assert_eq!(candidate("version: 2.0.0\npath: a\nstagingPercentage: 0\n", "1.0.0", None, device).unwrap(), None);
    }

    #[test]
    fn the_check_reads_the_fixture_feed() {
        let dir = tempfile::tempdir().unwrap();
        let fixture = Responder::start(vec![
            Reply::text(200, "version: 9.0.0\nfiles:\n  - url: DSH-9.0.0.zip\n    sha512: x\n"),
            Reply::text(200, "version: 0.0.1\npath: old.zip\n"),
            Reply::text(500, "no"),
        ]);
        let config = dir.path().join(CONFIG_FILE);
        std::fs::write(&config, format!("provider: generic\nurl: {}feed\n", fixture.origin())).unwrap();
        let install = Install {
            config,
            data: dir.path().join("data"),
            client_version: "0.2.3-alpha.3".into(),
            bundled_version: "0.2.3".into(),
            channel: "nightly".into(),
            channel_source: "default",
            config_version: "0".into(),
        };
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        assert_eq!(runtime.block_on(check(&install)), Ok(Some("9.0.0".into())));
        assert_eq!(runtime.block_on(check(&install)), Ok(None));
        assert_eq!(runtime.block_on(check(&install)), Err("Desktop feed request failed".into()));
        let requests = fixture.requests();
        let suffix = if cfg!(target_os = "macos") { "-mac" } else { "" };
        assert_eq!(requests[0].target, format!("/feed/nightly{suffix}.yml"));
        let device = std::fs::read_to_string(dir.path().join("data/.updaterId")).unwrap();
        assert_eq!(requests[0].header("x-user-staging-id"), Some(device.as_str()));
        assert_eq!(requests[1].header("x-client-device-id"), Some(device.as_str()));
        assert_eq!(requests[0].header("x-client-version"), Some("0.2.3-alpha.3"));
        assert_eq!(requests[0].header("x-client-update-channel"), Some("nightly"));
    }
}
