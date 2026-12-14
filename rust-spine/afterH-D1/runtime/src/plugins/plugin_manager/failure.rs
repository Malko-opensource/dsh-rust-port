//! failure.ts, error.ts and the `managementError` / `InstallCancelledError`
//! pieces of index.ts: expected refusals, typed manager failures, and how
//! each becomes a `ManagementError` record.
use crate::profile_compatibility::Issue;
use serde_json::{json, Map, Value};

/// `PluginManagerError` codes (`PLUGIN_MANAGER_ERROR_CODES`).
pub const PROFILE_READ_FAILED: &str = "PLUGIN_MANAGER_PROFILE_READ_FAILED";
pub const UNAVAILABLE: &str = "PLUGIN_MANAGER_UNAVAILABLE";

/// A failure inside a management operation (the values the TS code throws).
#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    /// `ManagementFailure(code, incompatible)`.
    Management { code: &'static str, incompatible: Option<Vec<Value>> },
    /// `UnsupportedBundlePlatformError`.
    UnsupportedPlatform { platforms: Vec<String>, message: String },
    /// `InstallCancelledError`.
    Cancelled,
    /// `PluginManagerError(message, code)`; rejects the call instead of
    /// folding into its result.
    Manager { code: &'static str, message: String },
    /// Any other error, by its message.
    Other(String),
}

impl Failure {
    pub fn management(code: &'static str) -> Self {
        Self::Management { code, incompatible: None }
    }
    pub fn incompatible(issues: Vec<Value>) -> Self {
        Self::Management { code: "incompatible-version", incompatible: Some(issues) }
    }
    /// `readProfileState` around a failed read.
    pub fn profile_read(message: impl std::fmt::Display) -> Self {
        Self::Manager { code: PROFILE_READ_FAILED, message: format!("plugin-manager: failed to read the profile: {message}") }
    }
    /// `error.message`.
    pub fn message(&self) -> String {
        match self {
            Self::Management { code, .. } => (*code).to_owned(),
            Self::UnsupportedPlatform { message, .. } => message.clone(),
            Self::Cancelled => "Installation cancelled".into(),
            Self::Manager { message, .. } | Self::Other(message) => message.clone(),
        }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self::Other(message)
    }
}

impl From<&str> for Failure {
    fn from(message: &str) -> Self {
        Self::Other(message.to_owned())
    }
}

/// `managementError(error)`: the `ManagementError` record.
pub fn management_error(error: &Failure) -> Value {
    match error {
        Failure::UnsupportedPlatform { platforms, .. } => json!({"code": "unsupported-platform", "platforms": platforms}),
        Failure::Management { code, incompatible } => {
            let mut out = Map::new();
            out.insert("code".into(), json!(code));
            if let Some(incompatible) = incompatible {
                out.insert("incompatible".into(), Value::Array(incompatible.clone()));
            }
            Value::Object(out)
        }
        other => json!({"code": "operation-error", "diagnostic": other.message()}),
    }
}

/// `incompatiblePlugin(issue)`.
pub fn incompatible_plugin(issue: &Issue) -> Value {
    json!({
        "name": issue.name,
        "version": issue.version,
        "runtimeVersion": issue.runtime_version,
        "requirements": issue.requirements,
    })
}

/// A `BundlePlatformError` as the manager throws it.
pub fn platform_failure(error: crate::host_environment::BundlePlatformError) -> Failure {
    match &error {
        crate::host_environment::BundlePlatformError::Unsupported { platforms, .. } => {
            Failure::UnsupportedPlatform { platforms: platforms.clone(), message: error.to_string() }
        }
        _ => Failure::Other(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn management_error_records() {
        assert_eq!(management_error(&Failure::management("not-bundle")), json!({"code": "not-bundle"}));
        assert_eq!(
            management_error(&Failure::incompatible(vec![json!({"name": "x"})])),
            json!({"code": "incompatible-version", "incompatible": [{"name": "x"}]})
        );
        assert_eq!(
            management_error(&Failure::UnsupportedPlatform { platforms: vec!["win32".into()], message: "m".into() }),
            json!({"code": "unsupported-platform", "platforms": ["win32"]})
        );
        assert_eq!(management_error(&Failure::Other("boom".into())), json!({"code": "operation-error", "diagnostic": "boom"}));
        assert_eq!(
            management_error(&Failure::Cancelled),
            json!({"code": "operation-error", "diagnostic": "Installation cancelled"})
        );
        assert_eq!(
            Failure::profile_read("bad json").message(),
            "plugin-manager: failed to read the profile: bad json"
        );
    }
}
