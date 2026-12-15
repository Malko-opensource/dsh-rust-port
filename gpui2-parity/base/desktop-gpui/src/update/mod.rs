//! Update sources and checks (toolkit-free; requests run on the shell's
//! tokio runtime). What the shell shows is `crate::model::update`.
//!
//! - The ordinary check reads `app-update.yml` from the resources directory
//!   (present only in a packaged build, as the original's `enabled()`).
//! - The mandatory policy reads `dshMandatoryUpdatePolicy` from the
//!   resources' `package.json`; debug builds read the
//!   `DSH_DESKTOP_MANDATORY_UPDATE_CONFIG` JSON instead and may point it at
//!   `http://127.0.0.1` (the Tauri shell's development switch).
pub mod eligibility;
pub mod feed;
pub mod fixture;
pub mod policy;

use serde_json::Value;
use std::path::Path;

/// The debug-build policy override.
pub const POLICY_ENV: &str = "DSH_DESKTOP_MANDATORY_UPDATE_CONFIG";

/// Where update decisions come from in this run.
pub struct Sources {
    pub feed: Option<feed::Install>,
    pub policy: Option<policy::Policy>,
    /// Why a configured source could not be used.
    pub errors: Vec<String>,
}

/// The selected channel (`ported_runtime::desktop_settings`), its source and settings version.
pub fn channel(data: &Path) -> (String, &'static str, String) {
    let settings = ported_runtime::desktop_settings::StartupSettings::open(data);
    match settings.selected_channel() {
        Some(selected) => (selected.channel.to_owned(), if selected.unlocked { "explicit" } else { "default" }, selected.config_version.to_owned()),
        None => ("nightly".into(), "default", "0".into()),
    }
}

/// The policy configuration of this run (`None`: no policy queries).
pub fn policy_config(resources: &Path, debug: bool, env: Option<&str>) -> Result<Option<policy::Config>, String> {
    let raw = if debug {
        match env {
            Some(text) => Some(serde_json::from_str::<Value>(text).map_err(|error| error.to_string())?),
            None => None,
        }
    } else {
        match std::fs::read(resources.join("package.json")) {
            Ok(bytes) => serde_json::from_slice::<Value>(&bytes).map_err(|error| error.to_string())?.get("dshMandatoryUpdatePolicy").cloned(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.to_string()),
        }
    };
    raw.map(|raw| policy::Config::resolve(&raw, debug)).transpose()
}

impl Sources {
    pub fn resolve(resources: &Path, data: &Path, locale: &str) -> Self {
        let mut errors = Vec::new();
        let (channel, channel_source, config_version) = channel(data);
        let versions = desktop_core::client_metadata::desktop_client_version()
            .map_err(str::to_owned)
            .and_then(|client| Ok((client.to_owned(), ported_runtime::package_resources::bundled_desktop_runtime_version()?.to_owned())));
        let config = resources.join(feed::CONFIG_FILE);
        let feed = match (config.exists(), versions) {
            (false, _) => None,
            (true, Ok((client_version, bundled_version))) => Some(feed::Install {
                config,
                data: data.to_path_buf(),
                client_version,
                bundled_version,
                channel: channel.clone(),
                channel_source,
                config_version,
            }),
            (true, Err(error)) => {
                errors.push(error);
                None
            }
        };
        let env = std::env::var(POLICY_ENV).ok();
        let policy = match policy_config(resources, cfg!(debug_assertions), env.as_deref()) {
            Ok(Some(config)) => match policy::Identity::current(locale).and_then(|identity| policy::Policy::new(config, identity)) {
                Ok(policy) => Some(policy),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            Ok(None) => None,
            Err(error) => {
                errors.push(error);
                None
            }
        };
        Self { feed, policy, errors }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_policy_comes_from_the_manifest_or_the_debug_override() {
        let dir = tempfile::tempdir().unwrap();
        assert!(policy_config(dir.path(), false, None).unwrap().is_none());
        let config = r#"{"origin":"https://policy.example","allowedPageOrigins":["https://dl.example"]}"#;
        std::fs::write(dir.path().join("package.json"), format!(r#"{{"name":"x","dshMandatoryUpdatePolicy":{config}}}"#)).unwrap();
        assert_eq!(policy_config(dir.path(), false, None).unwrap().unwrap().origin.as_str(), "https://policy.example/");
        // Debug builds use only the override, and may use loopback HTTP.
        assert!(policy_config(dir.path(), true, None).unwrap().is_none());
        let local = r#"{"origin":"http://127.0.0.1:9/","allowedPageOrigins":["https://dl.example"]}"#;
        assert!(policy_config(dir.path(), true, Some(local)).unwrap().is_some());
        std::fs::write(dir.path().join("package.json"), format!(r#"{{"dshMandatoryUpdatePolicy":{local}}}"#)).unwrap();
        assert!(policy_config(dir.path(), false, None).is_err());
    }

    #[test]
    fn a_fresh_profile_uses_the_default_channel() {
        let dir = tempfile::tempdir().unwrap();
        let (channel, source, _) = channel(dir.path());
        assert!(matches!(channel.as_str(), "stable" | "nightly"));
        assert_eq!(source, "default");
    }
}
