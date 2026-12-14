#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_LaunchEnvironmentSource, V0 => "process", V1 => "project-env", V2 => "user-env");
crate::named_wire_record!(T_LaunchEnvironmentEntry {
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: WireText,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: T_LaunchEnvironmentSource,
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_LaunchEnvironmentLayerInput {
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: T_LaunchEnvironmentSource,
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
    #[serde(rename = "values", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_values: crate::wire::WireMap<WireText>,
});
