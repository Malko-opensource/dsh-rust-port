#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_ClaudeCodeHookConfig = crate::wire::WireMap<Vec<crate::wire_records::port_types_63ac6492d75d::T_MatcherGroup>>;
crate::named_wire_record!(T_SkippedHook {
    #[serde(rename = "event", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_event: WireText,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: WireText,
});
crate::named_wire_record!(T_ParsedClaudeConfig {
    #[serde(rename = "config", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_config: T_ClaudeCodeHookConfig,
    #[serde(rename = "skipped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_skipped: Vec<T_SkippedHook>,
});
crate::named_wire_record!(T_SubstitutionVars {
    #[serde(rename = "pluginRoot", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pluginRoot: MaybeMissing<WireText>,
    #[serde(rename = "projectDir", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_projectDir: MaybeMissing<WireText>,
});
