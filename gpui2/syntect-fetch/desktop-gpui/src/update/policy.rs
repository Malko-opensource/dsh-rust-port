//! The mandatory-update policy client (original mandatory-update-policy.ts;
//! configuration, decision and request as desktop/src/mandatory_policy.rs
//! has them, without the Tauri lifetime). Toolkit-free; the request runs on
//! the shell's tokio runtime.
use crate::model::update::{PolicyError, PolicyState};
use reqwest::{Client, StatusCode, Url};
use serde_json::Value;
use std::time::Duration;

#[path = "policy_contract.rs"]
mod source;

/// The policy endpoint under the configured origin.
pub const ENDPOINT: &str = source::ENDPOINT;

/// The largest policy answer read.
const MAX_BODY: usize = 1024 * 1024;

/// A validated deployment configuration (`DesktopPolicyConfig`).
#[derive(Debug, Clone)]
pub struct Config {
    pub origin: Url,
    pub pages: Vec<String>,
    pub interval: u64,
    pub timeout: u64,
    pub backoff: u64,
    pub jitter: f64,
    pub test_authentication: bool,
}

fn origin(value: &Value, loopback: bool) -> Result<Url, String> {
    let error = || "desktop policy: expected an HTTPS origin without credentials, path, query, or fragment".to_owned();
    let url = Url::parse(value.as_str().ok_or_else(error)?).map_err(|_| error())?;
    let secure = url.scheme() == "https";
    let local = loopback && url.scheme() == "http" && url.host_str() == Some("127.0.0.1");
    if !(secure || local)
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(error());
    }
    Ok(url)
}

impl Config {
    /// `resolveDesktopPolicyConfig`; `loopback` permits an `http://127.0.0.1` origin (development and tests).
    pub fn resolve(value: &Value, loopback: bool) -> Result<Self, String> {
        let page_origins = value["allowedPageOrigins"]
            .as_array()
            .filter(|items| !items.is_empty())
            .ok_or("desktop policy: configure origin and a nonempty allowedPageOrigins list")?;
        let duration = |key: &str, fallback| {
            if value[key].is_null() {
                return Ok(fallback);
            }
            value[key]
                .as_f64()
                .filter(|ms| ms.fract() == 0.0 && (source::MIN_DURATION as f64..=source::MAX_DURATION as f64).contains(ms))
                .map(|ms| ms as u64)
                .ok_or_else(|| format!("desktop policy: {key} must be an integer from {} through {}", source::MIN_DURATION, source::MAX_DURATION))
        };
        let interval = duration("intervalMs", source::INTERVAL)?;
        let backoff = duration("maxBackoffMs", source::BACKOFF)?;
        let jitter = if value["jitter"].is_null() { Some(source::JITTER) } else { value["jitter"].as_f64() };
        let jitter = jitter
            .filter(|jitter| (0.0..=1.0).contains(jitter) && backoff >= interval)
            .ok_or("desktop policy: jitter must be in [0, 1] and maxBackoffMs must cover intervalMs")?;
        let test_authentication = match &value["authentication"] {
            Value::Null => false,
            Value::String(name) if name == "anonymous" => false,
            Value::String(name) if name == "feishu-test" => true,
            _ => return Err("desktop policy: authentication must be anonymous or feishu-test".into()),
        };
        if test_authentication {
            let allowed = value["allowedAuthOrigins"]
                .as_array()
                .filter(|items| !items.is_empty())
                .ok_or("desktop policy: test authentication requires nonempty allowedAuthOrigins")?;
            for item in allowed {
                origin(item, false)?;
            }
        } else if value.get("allowedAuthOrigins").is_some() {
            return Err("desktop policy: anonymous policy must not configure allowedAuthOrigins".into());
        }
        Ok(Self {
            origin: origin(&value["origin"], loopback && !test_authentication)?,
            pages: page_origins.iter().map(|item| origin(item, false).map(|url| url.origin().ascii_serialization())).collect::<Result<_, _>>()?,
            interval,
            timeout: duration("timeoutMs", source::TIMEOUT)?,
            backoff,
            jitter,
            test_authentication,
        })
    }

    /// `desktopPolicyPage`: an allowed HTTPS page, or none.
    pub fn page(&self, value: &Value) -> Option<String> {
        let value = value.as_str()?;
        if value.encode_utf16().count() > source::URL_LIMIT {
            return None;
        }
        let url = Url::parse(value).ok()?;
        (url.scheme() == "https" && url.username().is_empty() && url.password().is_none() && self.pages.contains(&url.origin().ascii_serialization()))
            .then(|| url.to_string())
    }

    /// `parsePolicy`: a mandatory block, an explicit no-force, or unavailable.
    pub fn decision(&self, status: StatusCode, body: &Value) -> Result<PolicyState, PolicyError> {
        if self.test_authentication && status == StatusCode::UNAUTHORIZED && body["error"]["code"] == "UNAUTHENTICATED" {
            return Err(PolicyError::AuthenticationRequired);
        }
        let data = &body["data"];
        match body["code"].as_f64() {
            Some(code) if code == source::BLOCKED_CODE as f64 => {
                let bounds = |value: &Value, limit| {
                    value
                        .as_str()
                        .filter(|text| {
                            !text.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}').is_empty()
                                && text.encode_utf16().count() <= limit
                        })
                        .map(str::to_owned)
                };
                Ok(PolicyState {
                    blocking: true,
                    title: bounds(&data["show_content"]["title"], source::TITLE_LIMIT),
                    detail: bounds(&data["show_content"]["detail"], source::DETAIL_LIMIT),
                    page: self.page(&data["desktop_app_link"]),
                    ..PolicyState::default()
                })
            }
            Some(0.0) if status.is_success() && data["biz_code"].as_f64() == Some(0.0) && data.get("biz_data") == Some(&Value::Null) => {
                Ok(PolicyState::default())
            }
            _ => Err(PolicyError::Unavailable),
        }
    }

    /// The delay before the next periodic check after `failures` failures in a row.
    pub fn next_delay(&self, failures: u32, sample: f64) -> Duration {
        Duration::from_millis(source::next_delay(self.interval, self.backoff, self.jitter, failures, sample))
    }
}

/// The installed release's identity (`DesktopPolicyIdentity`).
#[derive(Clone)]
pub struct Identity {
    pub platform: Option<ported_runtime::platform_client_metadata::DesktopPlatform>,
    pub arch: &'static str,
    pub client_version: String,
    pub bundled_version: String,
    pub locale: String,
}

impl Identity {
    /// This build's identity; the original supports Windows x64 and macOS
    /// x64/arm64 only (elsewhere no policy queries run).
    pub fn current(locale: &str) -> Result<Self, String> {
        use ported_runtime::platform_client_metadata::DesktopPlatform;
        let platform = match std::env::consts::OS {
            "windows" => Some(DesktopPlatform::Windows),
            "macos" => Some(DesktopPlatform::MacOs),
            _ => return Err("desktop policy: unsupported platform".into()),
        };
        let arch = match std::env::consts::ARCH {
            "x86_64" => "x64",
            "aarch64" if platform != Some(DesktopPlatform::Windows) => "arm64",
            _ => return Err("desktop policy: unsupported platform architecture".into()),
        };
        let client_version = desktop_core::client_metadata::desktop_client_version()?.to_owned();
        let bundled_version = ported_runtime::package_resources::bundled_desktop_runtime_version()?.to_owned();
        if super::eligibility::version(&client_version).is_none() || super::eligibility::version(&bundled_version).is_none() {
            return Err("desktop policy: invalid installed client identity".into());
        }
        Ok(Self { platform, arch, client_version, bundled_version, locale: locale.to_owned() })
    }
}

/// The policy client: one configuration, one HTTP client without redirects.
pub struct Policy {
    pub config: Config,
    identity: Identity,
    client: Client,
}

impl Policy {
    pub fn new(config: Config, identity: Identity) -> Result<Self, String> {
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_millis(config.timeout))
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self { config, identity, client })
    }

    /// One check (`scenario` goes into the query): the decision, or why there is none.
    pub async fn check(&self, channel: &str, scenario: &str) -> Result<PolicyState, PolicyError> {
        if self.config.test_authentication {
            // The test-environment sign-in window is not part of this shell yet.
            return Err(PolicyError::AuthenticationRequired);
        }
        let mut url = self.config.origin.join(source::ENDPOINT).map_err(|_| PolicyError::Unavailable)?;
        url.query_pairs_mut().append_pair("scenario", scenario);
        let identity = &self.identity;
        let mut request = self.client.get(url).header("cache-control", "no-store");
        for (name, value) in ported_runtime::platform_client_metadata::platform_client_headers(
            identity.platform,
            &identity.client_version,
            &identity.locale,
            ported_runtime::desktop_locale::local_offset_seconds(),
        ) {
            request = request.header(name, &*value);
        }
        let response = request
            .header("x-client-arch", identity.arch)
            .header("x-client-update-channel", channel)
            .header("x-client-bundled-dsh-version", &identity.bundled_version)
            .send()
            .await
            .map_err(|_| PolicyError::Unavailable)?;
        let status = response.status();
        if status.is_redirection() {
            return Err(PolicyError::Unavailable);
        }
        // Bounded like the feed's metadata: a policy answer is small.
        let mut response = response;
        let mut bytes = Vec::new();
        while let Some(part) = response.chunk().await.map_err(|_| PolicyError::Unavailable)? {
            if bytes.len().saturating_add(part.len()) > MAX_BODY {
                return Err(PolicyError::Unavailable);
            }
            bytes.extend_from_slice(&part);
        }
        let body = serde_json::from_slice(&bytes).map_err(|_| PolicyError::Unavailable)?;
        self.config.decision(status, &body)
    }
}

/// Fold one check's answer into the published state: a failure keeps a
/// known block ("a known block survives transport and parsing failures, but
/// not a fresh no-force success").
pub fn settle(previous: &PolicyState, answer: Result<PolicyState, PolicyError>) -> PolicyState {
    match answer {
        Ok(state) => state,
        Err(error) => PolicyState { checking: false, error: Some(error), ..previous.clone() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::fixture::{Reply, Responder};
    use serde_json::json;

    #[test]
    fn policy_keeps_only_allowed_https_pages_and_requires_explicit_no_force() {
        let config = Config::resolve(&json!({"origin": "https://policy.example", "allowedPageOrigins": ["https://updates.example:443"]}), false).unwrap();
        assert_eq!(config.decision(StatusCode::OK, &json!({"code":0,"data":{"biz_code":0}})), Err(PolicyError::Unavailable));
        assert!(!config.decision(StatusCode::OK, &json!({"code":0,"data":{"biz_code":0,"biz_data":null}})).unwrap().blocking);
        for (page, allowed) in [
            ("https://updates.example/latest", true),
            ("https://updates.example.test/latest", false),
            ("https://person@updates.example/latest", false),
            ("https://updates.example:8443/latest", false),
            ("http://updates.example/latest", false),
        ] {
            let decision = config
                .decision(
                    StatusCode::FORBIDDEN,
                    &json!({"code":40005, "data":{"desktop_app_link":page,"show_content":{"title":" required ","detail":"   "}}}),
                )
                .unwrap();
            assert!(decision.blocking);
            assert_eq!(decision.title.as_deref(), Some(" required "));
            assert_eq!(decision.detail, None);
            assert_eq!(decision.page.is_some(), allowed);
        }
    }

    #[test]
    fn development_loopback_never_applies_to_test_authentication() {
        let mut raw = json!({"origin": "http://127.0.0.1:8000", "allowedPageOrigins": ["https://updates.example"], "intervalMs": 1000.0});
        assert!(Config::resolve(&raw, false).is_err());
        assert!(Config::resolve(&raw, true).is_ok());
        raw["authentication"] = "feishu-test".into();
        raw["allowedAuthOrigins"] = json!(["https://login.example"]);
        assert!(Config::resolve(&raw, true).is_err());
    }

    #[test]
    fn a_failure_keeps_a_known_block() {
        let block = PolicyState { blocking: true, title: Some("t".into()), ..Default::default() };
        let kept = settle(&block, Err(PolicyError::Unavailable));
        assert!(kept.blocking);
        assert_eq!(kept.error, Some(PolicyError::Unavailable));
        assert!(!settle(&block, Ok(PolicyState::default())).blocking);
    }

    fn identity() -> Identity {
        Identity {
            platform: Some(ported_runtime::platform_client_metadata::DesktopPlatform::MacOs),
            arch: "arm64",
            client_version: "0.2.3-alpha.3".into(),
            bundled_version: "0.2.3".into(),
            locale: "en".into(),
        }
    }

    #[test]
    fn the_check_asks_the_fixture_endpoint_with_the_client_headers() {
        let blocked = json!({"code": 40005, "data": {"desktop_app_link": "https://updates.example/get", "show_content": {"title": "Update now", "detail": "Old"}}});
        let fixture = Responder::start(vec![
            Reply::json(403, &blocked),
            Reply::json(200, &json!({"code": 0, "data": {"biz_code": 0, "biz_data": null}})),
            Reply::json(200, &json!({"unexpected": true})),
            Reply::redirect("https://elsewhere.example/"),
        ]);
        let config = Config::resolve(&json!({"origin": fixture.origin(), "allowedPageOrigins": ["https://updates.example"]}), true).unwrap();
        let policy = Policy::new(config, identity()).unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let first = runtime.block_on(policy.check("nightly", "startup")).unwrap();
        assert_eq!(
            first,
            PolicyState { blocking: true, title: Some("Update now".into()), detail: Some("Old".into()), page: Some("https://updates.example/get".into()), ..Default::default() }
        );
        assert_eq!(runtime.block_on(policy.check("nightly", "periodic")), Ok(PolicyState::default()));
        assert_eq!(runtime.block_on(policy.check("nightly", "periodic")), Err(PolicyError::Unavailable));
        assert_eq!(runtime.block_on(policy.check("nightly", "periodic")), Err(PolicyError::Unavailable));
        let requests = fixture.requests();
        assert_eq!(requests.len(), 4);
        assert_eq!(requests[0].target, "/api/v0/check_client_update?scenario=startup");
        for (name, value) in [
            ("x-client-arch", "arm64"),
            ("x-client-update-channel", "nightly"),
            ("x-client-bundled-dsh-version", "0.2.3"),
            ("x-client-version", "0.2.3-alpha.3"),
            ("cache-control", "no-store"),
        ] {
            assert_eq!(requests[0].header(name), Some(value), "{name}");
        }
    }
}
