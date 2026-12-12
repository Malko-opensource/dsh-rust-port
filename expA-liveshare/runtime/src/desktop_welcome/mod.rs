//! Read-side Host metadata used by the first desktop window. Only the five
//! public welcome facts, a policy boolean and the write outcome leave this boundary.
pub(crate) mod account;
mod contract;
pub(crate) mod credentials;
mod live;
mod profile;
#[cfg(all(windows, test))]
mod windows_tests;
use crate::{desktop_theme::Preference, launch_environment::Snapshot};
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WelcomeState {
    pub logged_in: bool,
    pub has_api_key: bool,
    pub writable: bool,
    pub locale_preference: Option<String>,
    pub theme_preference: Preference,
}

impl WelcomeState {
    pub fn needs_welcome(&self) -> bool {
        !self.logged_in && !self.has_api_key
    }
}

pub trait WelcomeMetadata {
    fn describe(&self, refs: &[String]) -> Result<Value, String>;
    fn account_stored(&self) -> Result<bool, String>;
}

fn namespace<'a>(rows: &'a [Value], name: &str) -> Option<&'a Value> {
    rows.iter()
        .find(|item| item.get("ns").and_then(Value::as_str) == Some(name))
}
fn namespaces(settings: &Value) -> Result<&[Value], String> {
    settings
        .get("namespaces")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| contract::MISSING_SETTINGS_NAMESPACES.into())
}
fn official(rows: &[Value]) -> Result<Option<&str>, String> {
    namespace(rows, contract::OFFICIAL_NS)
        .map(|item| {
            item["value"]["apiKeyEnv"]
                .as_str()
                .ok_or_else(|| contract::MISSING_OFFICIAL_DEEPSEEK_CREDENTIAL_REFERENCE.into())
        })
        .transpose()
}
fn locale(rows: &[Value]) -> Result<Option<String>, String> {
    let values = namespace(rows, "locale")
        .and_then(|item| item["value"].as_object())
        .ok_or(contract::INVALID_LOCALE_PREFERENCE)?;
    values
        .get("preference")
        .map(|v| {
            v.as_str()
                .map(str::to_owned)
                .ok_or_else(|| contract::INVALID_LOCALE_PREFERENCE.into())
        })
        .transpose()
}

pub fn read(
    settings: &Value,
    providers: &Value,
    metadata: &impl WelcomeMetadata,
) -> Result<WelcomeState, String> {
    let rows = namespaces(settings)?;
    let reference = official(rows)?;
    let providers = providers
        .as_array()
        .ok_or(contract::INVALID_PROVIDER_DIRECTORY)?;
    let mut unique = indexmap::IndexSet::new();
    if let Some(reference) = reference {
        unique.insert(reference.to_owned());
    }
    for provider in providers {
        let ns = provider["settingsNs"]
            .as_str()
            .ok_or(contract::INVALID_PROVIDER_SETTINGS_ADDRESS)?;
        let path = provider["settingsPath"]
            .as_array()
            .ok_or(contract::INVALID_PROVIDER_SETTINGS_ADDRESS)?;
        let mut value = namespace(rows, ns).and_then(|item| item.get("value"));
        for key in path {
            let key = key
                .as_str()
                .ok_or(contract::INVALID_PROVIDER_SETTINGS_PATH)?;
            value = value
                .and_then(Value::as_object)
                .and_then(|fields| fields.get(key));
        }
        if let Some(key) = value.and_then(|v| v["apiKeyEnv"].as_str()) {
            unique.insert(key.to_owned());
        }
    }
    let mut states = Map::new();
    // Object.assign on the original ordinary object invokes its inherited
    // __proto__ setter. Such a row is not one of Object.values(states).
    let mut prototype = Value::Object(Map::new());
    for batch in unique
        .into_iter()
        .collect::<Vec<_>>()
        .chunks(contract::BATCH)
    {
        let result = metadata.describe(batch)?;
        for (key, value) in result
            .as_object()
            .ok_or(contract::INVALID_CREDENTIAL_METADATA)?
        {
            if key == "__proto__"
                && !states.contains_key(key)
                && !prototype.is_null()
                && prototype.get(key).is_none()
            {
                if value.is_object() || value.is_array() || value.is_null() {
                    prototype = value.clone();
                }
            } else {
                states.insert(key.clone(), value.clone());
            }
        }
    }
    let official = reference
        .map(|key| {
            let row = states
                .get(key)
                .or_else(|| prototype.get(key))
                .or_else(|| (key == "__proto__" && !prototype.is_null()).then_some(&prototype))
                .and_then(Value::as_object);
            row.ok_or(contract::MISSING_CREDENTIAL_METADATA)
        })
        .transpose()?;
    let logged_in = metadata.account_stored()?;
    let locale_preference = locale(rows)?;
    let theme_preference = match namespace(rows, "ui-theme") {
        None => Preference::System,
        Some(theme) => crate::desktop_theme::preference(theme["value"].get("preference"))
            .unwrap_or_else(|message| {
                eprintln!("{message}");
                Preference::System
            }),
    };
    Ok(WelcomeState {
        logged_in,
        has_api_key: states
            .values()
            .any(|v| v.get("configured") == Some(&Value::Bool(true))),
        writable: official.is_some_and(|s| s.get("writable") == Some(&Value::Bool(true))),
        locale_preference,
        theme_preference,
    })
}

pub struct WelcomeHost {
    selected: profile::Selection,
    profile: Option<live::Profile>,
    store: Option<std::sync::Arc<credentials::Store>>,
    launch: Snapshot,
}

impl WelcomeHost {
    pub fn mount(rows: &[Value], home: &Path, launch: Snapshot) -> Result<Self, String> {
        let selected = profile::select(rows)?;
        let store = selected
            .storage
            .as_ref()
            .map(|config| credentials::Store::mount(config, home).map(std::sync::Arc::new))
            .transpose()?;
        if let (Some(store), Ok(Some(origin))) = (&store, &selected.origin) {
            store.init_account(origin)?;
        }
        Ok(Self {
            selected,
            profile: None,
            store,
            launch,
        })
    }
    pub(crate) fn credential_store(&self) -> Option<std::sync::Arc<credentials::Store>> {
        self.store.clone()
    }

    fn selection(&self) -> Result<std::borrow::Cow<'_, profile::Selection>, String> {
        let Some(profile) = &self.profile else {
            return Ok(std::borrow::Cow::Borrowed(&self.selected));
        };
        let selection = profile.selection(&self.launch)?;
        if selection.storage != self.selected.storage || selection.origin != self.selected.origin {
            return Err(contract::WEB_RPC_FAILED.into());
        }
        Ok(std::borrow::Cow::Owned(selection))
    }
    pub fn set_locale_preference(&self, id: &str) -> Result<(), String> {
        self.profile.as_ref().ok_or(contract::WEB_RPC_FAILED)?.set_locale(&self.launch, id)
    }

    pub fn locale_preference(&self) -> Result<Option<String>, String> {
        let active;
        let selected = if let Some(profile) = &self.profile {
            active = profile.select(&self.launch, true)?;
            &active
        } else {
            &self.selected
        };
        if !selected.settings {
            return Err(contract::WEB_RPC_FAILED.into());
        }
        locale(namespaces(&selected.namespaces)?)
    }
    pub fn read(&self) -> Result<WelcomeState, String> {
        let selection = self.selection()?;
        if !selection.settings {
            return Err(contract::WEB_RPC_FAILED.into());
        }
        official(namespaces(&selection.namespaces)?)?;
        if !selection.llm {
            return Err(contract::WEB_RPC_FAILED.into());
        }
        read(
            &selection.namespaces,
            selection.providers.as_ref().map_err(Clone::clone)?,
            self,
        )
    }
    pub fn account_stored(&self) -> Result<bool, String> {
        let selected = self.selection()?;
        selected
            .origin
            .as_ref()
            .map_err(Clone::clone)?
            .as_ref()
            .ok_or(contract::WEB_RPC_FAILED)?;
        self.store
            .as_ref()
            .ok_or(contract::WEB_RPC_FAILED)?
            .account_stored()
    }
    pub fn analytics_enabled(&self) -> Result<bool, String> {
        // The original Host answers "enabled" only with an active productTelemetry
        // recipient. Its native OTEL intake has not been mounted.
        match self.selection()?.analytics {
            Some(false) => Ok(false),
            _ => Err(contract::WEB_RPC_FAILED.into()),
        }
    }
    pub fn save(&self, value: &str) -> bool {
        if value.is_empty() || !value.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
            return false;
        }
        let selected_ref = || -> Result<String, String> {
            let selected = self.selection()?;
            if !selected.settings {
                return Err(contract::WEB_RPC_FAILED.into());
            }
            Ok(official(namespaces(&selected.namespaces)?)?
                .ok_or(contract::WEB_RPC_FAILED)?
                .to_owned())
        };
        let Some(store) = &self.store else {
            return false;
        };
        let Ok(reference) = selected_ref() else {
            return false;
        };
        store
            .save(&reference, value, || {
                selected_ref().is_ok_and(|current| current == reference)
            })
            .is_ok()
    }
}

impl WelcomeMetadata for WelcomeHost {
    fn describe(&self, refs: &[String]) -> Result<Value, String> {
        let values = self
            .store
            .as_ref()
            .ok_or(contract::WEB_RPC_FAILED)?
            .describe(refs, &self.launch)?;
        Ok(Value::Object(
            values
                .into_iter()
                .map(|(name, configured)| (name, json!({"configured":configured,"writable":true})))
                .collect(),
        ))
    }
    fn account_stored(&self) -> Result<bool, String> {
        self.account_stored()
    }
}

impl crate::desktop_profile::DesktopProfile {
    pub fn mount_welcome(&self, home: &Path) -> Result<WelcomeHost, String> {
        let snapshot = self.launch_environment.snapshot.clone();
        let live = live::Profile::new(home, &self.layers)?;
        let current = live.selection(&snapshot)?;
        let original = profile::select(self.tree()?.rows())?;
        if current.storage != original.storage || current.origin != original.origin {
            return Err(contract::WEB_RPC_FAILED.into());
        }
        let mut host = WelcomeHost::mount(self.tree()?.rows(), home, snapshot)?;
        host.profile = Some(live);
        Ok(host)
    }
}
