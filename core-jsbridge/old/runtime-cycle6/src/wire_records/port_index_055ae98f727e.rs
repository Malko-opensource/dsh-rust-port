#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "configPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_configPath: WireText,
    #[serde(rename = "pluginRoot", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pluginRoot: MaybeMissing<WireText>,
    #[serde(rename = "projectDir", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_projectDir: MaybeMissing<WireText>,
    #[serde(rename = "defaultTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_defaultTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "stderrSummaryMaxChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stderrSummaryMaxChars: MaybeMissing<WireNumber>,
});
