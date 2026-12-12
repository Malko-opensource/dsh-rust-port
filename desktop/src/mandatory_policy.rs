//! Native lifetime for independently polled mandatory-update decisions.
use reqwest::{Client, Url};
use serde::Serialize;
use serde_json::Value;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{AppHandle, Manager};
use tokio::{
    sync::{mpsc, oneshot},
    time::Instant,
};

#[path = "mandatory_policy_contract.rs"]
mod source;

struct Config {
    origin: Url,
    pages: Vec<String>,
    interval: u64,
    timeout: u64,
    backoff: u64,
    jitter: f64,
    test_authentication: bool,
}

fn origin(value: &Value, loopback: bool) -> Result<Url, String> {
    let error = || {
        "desktop policy: expected an HTTPS origin without credentials, path, query, or fragment"
            .to_owned()
    };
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
    fn resolve(value: &Value, loopback: bool) -> Result<Self, String> {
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
                .filter(|ms| {
                    ms.fract() == 0.0
                        && (source::MIN_DURATION as f64..=source::MAX_DURATION as f64).contains(ms)
                })
                .map(|ms| ms as u64)
                .ok_or_else(|| {
                    format!(
                        "desktop policy: {key} must be an integer from {} through {}",
                        source::MIN_DURATION,
                        source::MAX_DURATION
                    )
                })
        };
        let interval = duration("intervalMs", source::INTERVAL)?;
        let backoff = duration("maxBackoffMs", source::BACKOFF)?;
        let jitter = if value["jitter"].is_null() {
            Some(source::JITTER)
        } else {
            value["jitter"].as_f64()
        };
        let jitter = jitter
            .filter(|jitter| (0.0..=1.0).contains(jitter) && backoff >= interval)
            .ok_or(
                "desktop policy: jitter must be in [0, 1] and maxBackoffMs must cover intervalMs",
            )?;
        let test_authentication = match &value["authentication"] {
            Value::Null => false,
            Value::String(name) if name == "anonymous" => false,
            Value::String(name) if name == "feishu-test" => true,
            _ => {
                return Err(
                    "desktop policy: authentication must be anonymous or feishu-test".into(),
                )
            }
        };
        if test_authentication {
            let allowed = value["allowedAuthOrigins"]
                .as_array()
                .filter(|items| !items.is_empty())
                .ok_or(
                    "desktop policy: test authentication requires nonempty allowedAuthOrigins",
                )?;
            for item in allowed {
                origin(item, false)?;
            }
        } else if value.get("allowedAuthOrigins").is_some() {
            return Err(
                "desktop policy: anonymous policy must not configure allowedAuthOrigins".into(),
            );
        }
        Ok(Self {
            origin: origin(&value["origin"], loopback && !test_authentication)?,
            pages: page_origins
                .iter()
                .map(|item| origin(item, false).map(|url| url.origin().ascii_serialization()))
                .collect::<Result<_, _>>()?,
            interval,
            timeout: duration("timeoutMs", source::TIMEOUT)?,
            backoff,
            jitter,
            test_authentication,
        })
    }

    fn page(&self, value: &Value) -> Option<String> {
        let value = value.as_str()?;
        if value.encode_utf16().count() > source::URL_LIMIT {
            return None;
        }
        let url = Url::parse(value).ok()?;
        (url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && self.pages.contains(&url.origin().ascii_serialization()))
        .then(|| url.to_string())
    }

    fn decision(
        &self,
        status: reqwest::StatusCode,
        body: &Value,
    ) -> Result<PolicyState, PolicyError> {
        if self.test_authentication
            && status == reqwest::StatusCode::UNAUTHORIZED
            && body["error"]["code"] == "UNAUTHENTICATED"
        {
            return Err(PolicyError::AuthenticationRequired);
        }
        let data = &body["data"];
        match body["code"].as_f64() {
            Some(code) if code == source::BLOCKED_CODE as f64 => {
                let bounds = |value: &Value, limit| {
                    value
                        .as_str()
                        .filter(|text| {
                            !text
                                .trim_matches(|c: char| {
                                    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
                                })
                                .is_empty()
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
            Some(0.0)
                if status.is_success()
                    && data["biz_code"].as_f64() == Some(0.0)
                    && data.get("biz_data") == Some(&Value::Null) =>
            {
                Ok(PolicyState::default())
            }
            _ => Err(PolicyError::Unavailable),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum PolicyError {
    Unavailable,
    AuthenticationRequired,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(crate) struct PolicyState {
    blocking: bool,
    checking: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<PolicyError>,
}

impl PolicyState {
    pub(crate) fn is_blocking(&self) -> bool {
        self.blocking
    }
}

struct Identity {
    platform: ported_runtime::platform_client_metadata::DesktopPlatform,
    arch: &'static str,
    bundled_version: &'static str,
}

impl Identity {
    fn new() -> Result<Self, String> {
        use ported_runtime::platform_client_metadata::DesktopPlatform;

        let version = crate::client_metadata::desktop_client_version()?;
        let bundled_version = ported_runtime::package_resources::bundled_desktop_runtime_version()?;
        let platform = match std::env::consts::OS {
            "windows" => DesktopPlatform::Windows,
            "macos" => DesktopPlatform::MacOs,
            _ => return Err("desktop policy: unsupported platform".into()),
        };
        let arch = match std::env::consts::ARCH {
            "x86_64" => "x64",
            "aarch64" if platform != DesktopPlatform::Windows => "arm64",
            _ => return Err("desktop policy: unsupported platform architecture".into()),
        };
        if crate::update_eligibility::version(version).is_none()
            || crate::update_eligibility::version(bundled_version).is_none()
        {
            return Err("desktop policy: invalid installed client identity".into());
        }
        Ok(Self {
            platform,
            arch,
            bundled_version,
        })
    }
}

async fn request(
    client: &Client,
    config: &Config,
    identity: &Identity,
    channel: &str,
    metadata: crate::client_metadata::ClientMetadata<'_>,
    scenario: &str,
) -> Result<PolicyState, PolicyError> {
    if config.test_authentication {
        return Err(PolicyError::AuthenticationRequired);
    }
    let mut url = config
        .origin
        .join(source::ENDPOINT)
        .map_err(|_| PolicyError::Unavailable)?;
    url.query_pairs_mut().append_pair("scenario", scenario);
    let mut request = client.get(url).header("cache-control", "no-store");
    for (name, value) in ported_runtime::platform_client_metadata::platform_client_headers(
        Some(identity.platform), metadata.version, metadata.locale, metadata.timezone_offset_seconds,
    ) {
        request = request.header(name, &*value);
    }
    let response = request
        .header("x-client-arch", identity.arch)
        .header("x-client-update-channel", channel)
        .header("x-client-bundled-dsh-version", identity.bundled_version)
        .send()
        .await
        .map_err(|_| PolicyError::Unavailable)?;
    let status = response.status();
    if matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308)
        && response.headers().contains_key(reqwest::header::LOCATION)
    {
        return Err(PolicyError::Unavailable);
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|_| PolicyError::Unavailable)?;
    let body = serde_json::from_slice(&bytes).map_err(|_| PolicyError::Unavailable)?;
    config.decision(status, &body)
}

struct Trigger {
    scenario: &'static str,
    complete: Option<oneshot::Sender<()>>,
}

struct Owner {
    pages: Vec<String>,
    task: tauri::async_runtime::JoinHandle<()>,
    triggers: mpsc::UnboundedSender<Trigger>,
}

#[derive(Default)]
pub(crate) struct MandatoryPolicy {
    state: Arc<Mutex<PolicyState>>,
    owner: Mutex<Option<Owner>>,
}

fn channel(app: &AppHandle) -> &'static str {
    app.state::<ported_runtime::desktop_settings::StartupSettings>()
        .selected_channel()
        .map(|setting| setting.channel)
        .unwrap_or("stable")
}

fn publish(app: &AppHandle, shared: &Mutex<PolicyState>, state: &PolicyState) {
    if crate::quit::approved(app) {
        return;
    }
    *shared.lock().unwrap() = state.clone();
    crate::update_feed::publish(app);
    crate::mandatory_update_window::sync(app);
}

async fn run(
    app: AppHandle,
    config: Config,
    identity: Identity,
    client: Client,
    mut triggers: mpsc::UnboundedReceiver<Trigger>,
    shared: Arc<Mutex<PolicyState>>,
) {
    let mut state = PolicyState::default();
    let mut failures = 0_u32;
    let mut scenario = "launch";
    let mut callers = Vec::new();
    loop {
        if crate::quit::approved(&app) {
            return;
        }
        let scope = channel(&app);
        state.checking = true;
        publish(&app, &shared, &state);
        let language = crate::shell_tray::current_language(&app);
        let response = match crate::client_metadata::desktop_client_metadata(language) {
            Ok(metadata) => request(&client, &config, &identity, scope, metadata, scenario).await,
            Err(_) => Err(PolicyError::Unavailable),
        };
        // Requests queued for the same channel used this in-flight check.
        let mut next_scenario = scenario;
        while let Ok(trigger) = triggers.try_recv() {
            next_scenario = trigger.scenario;
            callers.extend(trigger.complete);
        }
        if channel(&app) != scope {
            scenario = next_scenario;
            continue;
        }
        let was_blocking = state.blocking;
        state.checking = false;
        match response {
            Ok(decision) => {
                state = decision;
                failures = 0;
            }
            Err(error) => {
                state.error = Some(error);
                failures = failures.saturating_add(1);
            }
        }
        publish(&app, &shared, &state);
        if state.blocking && !was_blocking {
            crate::update_feed::wake_for_policy(&app);
        }
        for caller in callers.drain(..) {
            let _ = caller.send(());
        }
        let word = uuid::Uuid::new_v4().as_u128() as u64;
        let sample = (word & ((1 << 53) - 1)) as f64 / (1_u64 << 53) as f64;
        let delay = source::next_delay(
            config.interval,
            config.backoff,
            config.jitter,
            failures,
            sample,
        );
        let due = Instant::now() + Duration::from_millis(delay);
        loop {
            tokio::select! {
                _ = tokio::time::sleep_until(due) => { scenario = "periodic"; break; }
                next = triggers.recv() => {
                    let Some(next) = next else { return; };
                    if next.complete.is_some() || channel(&app) != scope {
                        scenario = next.scenario;
                        callers.extend(next.complete);
                        break;
                    }
                }
            }
        }
    }
}

pub(crate) fn initialize(app: &AppHandle) -> Result<(), String> {
    let raw = if cfg!(debug_assertions) {
        match std::env::var("DSH_DESKTOP_MANDATORY_UPDATE_CONFIG") {
            Ok(raw) => Some(serde_json::from_str(&raw).map_err(|error| error.to_string())?),
            Err(std::env::VarError::NotPresent) => None,
            Err(error) => return Err(error.to_string()),
        }
    } else {
        let manifest = app
            .path()
            .resource_dir()
            .map_err(|error| error.to_string())?
            .join("package.json");
        match std::fs::read(manifest) {
            Ok(bytes) => {
                let manifest: Value =
                    serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
                manifest.get("dshMandatoryUpdatePolicy").cloned()
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.to_string()),
        }
    };
    let Some(raw) = raw else {
        return Ok(());
    };
    let cfg = Config::resolve(&raw, cfg!(debug_assertions))?;
    let identity = Identity::new()?;
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_millis(cfg.timeout))
        .build()
        .map_err(|error| error.to_string())?;
    let state = app.state::<MandatoryPolicy>();
    let pages = cfg.pages.clone();
    let (triggers, receiver) = mpsc::unbounded_channel();
    let task = tauri::async_runtime::spawn(run(
        app.clone(),
        cfg,
        identity,
        client,
        receiver,
        state.state.clone(),
    ));
    *state.owner.lock().unwrap() = Some(Owner {
        pages,
        task,
        triggers,
    });
    Ok(())
}

pub(crate) fn snapshot(app: &AppHandle) -> PolicyState {
    app.try_state::<MandatoryPolicy>()
        .map(|owner| owner.state.lock().unwrap().clone())
        .unwrap_or_default()
}

pub(crate) fn allowed_page(app: &AppHandle) -> Option<String> {
    let state = app.try_state::<MandatoryPolicy>()?;
    let policy = state.state.lock().ok()?;
    let page = policy
        .blocking
        .then_some(policy.page.as_deref())
        .flatten()?;
    let url = Url::parse(page).ok()?;
    let owner = state.owner.lock().ok()?;
    let allowed = &owner.as_ref()?.pages;
    (url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && allowed.contains(&url.origin().ascii_serialization()))
    .then(|| url.to_string())
}

fn enqueue(app: &AppHandle, trigger: Trigger) -> bool {
    let Some(state) = app.try_state::<MandatoryPolicy>() else {
        return false;
    };
    let owner = state.owner.lock().unwrap();
    owner
        .as_ref()
        .is_some_and(|owner| owner.triggers.send(trigger).is_ok())
}

pub(crate) fn wake(app: &AppHandle) {
    enqueue(
        app,
        Trigger {
            scenario: "foreground-or-resume",
            complete: None,
        },
    );
}

pub(crate) async fn check(app: &AppHandle) {
    let (complete, result) = oneshot::channel();
    if enqueue(
        app,
        Trigger {
            scenario: "manual",
            complete: Some(complete),
        },
    ) {
        let _ = result.await;
    }
}

/// Withdraw and abort the policy task, returning it for the caller to await
/// (quit's cleanup awaits it after the window steps).
pub(crate) fn abort(app: &AppHandle) -> Option<tauri::async_runtime::JoinHandle<()>> {
    let owner = app
        .try_state::<MandatoryPolicy>()
        .and_then(|state| state.owner.lock().unwrap().take())?;
    owner.task.abort();
    Some(owner.task)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::StatusCode;
    use serde_json::json;

    #[test]
    fn policy_keeps_only_allowed_https_pages_and_requires_explicit_no_force() {
        let config = Config::resolve(
            &json!({
                "origin": "https://policy.example",
                "allowedPageOrigins": ["https://updates.example:443"],
            }),
            false,
        )
        .unwrap();
        let blank = config.decision(StatusCode::OK, &json!({"code":0,"data":{"biz_code":0}}));
        assert_eq!(blank, Err(PolicyError::Unavailable));
        let decision = config
            .decision(
                StatusCode::OK,
                &json!({"code":0,"data":{"biz_code":0,"biz_data":null}}),
            )
            .unwrap();
        assert!(!decision.blocking);

        for (page, allowed) in [
            ("https://updates.example/latest", true),
            ("https://updates.example.test/latest", false),
            ("https://person@updates.example/latest", false),
            ("https://updates.example:8443/latest", false),
            ("http://updates.example/latest", false),
        ] {
            let decision = config.decision(StatusCode::FORBIDDEN, &json!({
                "code":40005,
                "data":{"desktop_app_link":page,"show_content":{"title":" required ","detail":"   "}},
            })).unwrap();
            assert!(decision.blocking);
            assert_eq!(decision.title.as_deref(), Some(" required "));
            assert_eq!(decision.detail, None);
            assert_eq!(decision.page.is_some(), allowed);
        }
    }

    #[test]
    fn development_loopback_never_applies_to_test_authentication_or_policy_pages() {
        let mut raw = json!({
            "origin": "http://127.0.0.1:8000",
            "allowedPageOrigins": ["https://updates.example"],
            "intervalMs": 1000.0,
        });
        assert!(Config::resolve(&raw, false).is_err());
        assert!(Config::resolve(&raw, true).is_ok());
        raw["authentication"] = "feishu-test".into();
        raw["allowedAuthOrigins"] = json!(["https://login.example"]);
        assert!(Config::resolve(&raw, true).is_err());
    }
}
