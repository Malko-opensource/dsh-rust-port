#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_CodexHookConfig = crate::wire::WireMap<Vec<crate::wire_records::port_types_63ac6492d75d::T_MatcherGroup>>;
crate::named_wire_record!(T_SkippedHook {
    #[serde(rename = "event", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_event: WireText,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::named_wire_record!(T_ParsedCodexConfig {
    #[serde(rename = "config", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_config: T_CodexHookConfig,
    #[serde(rename = "skipped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_skipped: Vec<T_SkippedHook>,
});
