//! Port of `src/host/owner-types.ts` and the share-record parts of `src/share-api-types.ts`: the
//! share record the owner host keeps and persists.

use serde_json::{Map, Value};

use super::fork_policy::ViewerSessionMode;
use crate::experimental::liveshare_protocol::js_json::JsJson;

/// Mode a share's ACL uses (`'open' | 'selected'`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessMode {
    Open,
    Selected,
}

impl AccessMode {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Selected => "selected",
        }
    }
}

/// Global switch over installed-plugin methods (`ViewerPluginAccess`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewerPluginAccess {
    All,
    None,
    Custom,
}

impl ViewerPluginAccess {
    pub const fn name(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::None => "none",
            Self::Custom => "custom",
        }
    }

    /// Read `'all' | 'none' | 'custom'`.
    pub fn parse(value: Option<&Value>) -> Option<Self> {
        match value?.as_str()? {
            "all" => Some(Self::All),
            "none" => Some(Self::None),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}

/// One share's exposure for one plugin (`ViewerPluginPolicy`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewerPluginPolicy {
    pub plugin: String,
    /// `all`, `none` or `selected`.
    pub mode: String,
    /// Subset for `selected`; absent or empty exposes nothing.
    pub endpoints: Option<Vec<String>>,
}

impl ViewerPluginPolicy {
    /// Read a policy value the owner state or a request carried (already validated).
    pub fn of(value: &Value) -> Option<Self> {
        Some(Self {
            plugin: value.get("plugin")?.as_str()?.to_owned(),
            mode: value.get("mode")?.as_str()?.to_owned(),
            endpoints: match value.get("endpoints") {
                None => None,
                Some(list) => Some(
                    list.as_array()?
                        .iter()
                        .map(|e| e.as_str().map(str::to_owned))
                        .collect::<Option<_>>()?,
                ),
            },
        })
    }

    pub fn to_value(&self) -> Value {
        let mut map = Map::new();
        map.insert("plugin".into(), self.plugin.clone().into());
        map.insert("mode".into(), self.mode.clone().into());
        if let Some(endpoints) = &self.endpoints {
            map.insert("endpoints".into(), endpoints.clone().into());
        }
        Value::Object(map)
    }
}

/// One share this host keeps in its owner state (`OwnerShare`).
///
/// `access` and `viewer_plugins` keep the stored JSON values as the original does (it spreads the
/// parsed objects, extra keys included); read them through [`ViewerPluginPolicy::of`].
#[derive(Clone, Debug, PartialEq)]
pub struct OwnerShare {
    pub share_id: String,
    /// Every source Session, primary first.
    pub session_ids: Vec<String>,
    pub session_title: String,
    pub access_mode: AccessMode,
    pub link: String,
    pub relay: String,
    pub gateway_token: String,
    pub allowed_subject_ids: Vec<String>,
    /// `ShareAccessSummary` (a held JSON object), its `mode` already read through
    /// `storedAccessMode`.
    pub access: Option<JsJson>,
    pub revision: f64,
    pub created_at: String,
    pub expires_at: Option<String>,
    pub allows_fork: bool,
    pub session_mode: ViewerSessionMode,
    /// Held JSON policies.
    pub viewer_plugins: Option<Vec<JsJson>>,
    pub viewer_plugin_access: Option<ViewerPluginAccess>,
    /// Not persisted.
    pub reconnect_stopped: Option<bool>,
    pub online: bool,
}

impl OwnerShare {
    /// The share's per-plugin policies (`viewerPlugins ?? []`).
    pub fn viewer_plugin_policies(&self) -> Vec<ViewerPluginPolicy> {
        self.viewer_plugins
            .iter()
            .flatten()
            .filter_map(|policy| ViewerPluginPolicy::of(policy))
            .collect()
    }
}
