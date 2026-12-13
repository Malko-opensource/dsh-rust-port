#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_21_T_DeepSeekWebGuidance_f_subject, V0 => "Search", V1 => "Fetch");
crate::named_wire_record!(T_DeepSeekWebGuidance {
    #[serde(rename = "subject", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subject: N_21_T_DeepSeekWebGuidance_f_subject,
    #[serde(rename = "plugin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin: WireText,
    #[serde(rename = "custom", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_custom: bool,
    #[serde(rename = "baseURLField", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_baseURLField: WireText,
    #[serde(rename = "apiKeyEnvField", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_apiKeyEnvField: WireText,
});
