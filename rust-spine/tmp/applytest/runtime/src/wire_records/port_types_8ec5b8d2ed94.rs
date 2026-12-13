#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PresetOption {
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_PermissionCatalog {
    #[serde(rename = "options", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_options: Vec<T_PresetOption>,
    #[serde(rename = "defaultOptions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_defaultOptions: Vec<T_PresetOption>,
    #[serde(rename = "defaultPreset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_defaultPreset: WireText,
});
crate::named_wire_record!(T_PermissionSelection {
    #[serde(rename = "currentValue", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_currentValue: WireText,
});
crate::named_wire_record!(T_PermissionPresetSetRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "preset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_preset: WireText,
});
