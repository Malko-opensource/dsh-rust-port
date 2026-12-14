#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_20_T_StartupPluginState_f_state, V0 => "disabled", V1 => "active", V2 => "pending", V3 => "failed", V4 => "disposed", V5 => "loading", V6 => "unloading");
crate::named_wire_record!(T_StartupPluginState {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "module", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_module: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_20_T_StartupPluginState_f_state,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
    #[serde(rename = "missing", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_missing: Vec<WireText>,
});
crate::wire_choices!(N_48_N_38_N_21_T_StartupServiceState_f_providers_item_f_visibility, V0 => "same-scope", V1 => "other-scope");
crate::named_wire_record!(N_38_N_21_T_StartupServiceState_f_providers_item {
    #[serde(rename = "entry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_entry: WireText,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: WireText,
    #[serde(rename = "visibility", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_visibility: N_48_N_38_N_21_T_StartupServiceState_f_providers_item_f_visibility,
});
crate::named_wire_record!(T_StartupServiceState {
    #[serde(rename = "consumer", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_consumer: WireText,
    #[serde(rename = "service", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_service: WireText,
    #[serde(rename = "providers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providers: Vec<N_38_N_21_T_StartupServiceState_f_providers_item>,
});
crate::named_wire_record!(T_StartupCompositionDiagnostic {
    #[serde(rename = "plugins", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugins: Vec<T_StartupPluginState>,
    #[serde(rename = "services", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_services: Vec<T_StartupServiceState>,
    #[serde(rename = "omittedPlugins", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_omittedPlugins: WireNumber,
    #[serde(rename = "omittedServices", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_omittedServices: WireNumber,
});
