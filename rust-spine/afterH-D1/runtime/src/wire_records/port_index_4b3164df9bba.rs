#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "handle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_handle: WireText,
    #[serde(rename = "displayName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayName: WireText,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "node", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_node: WireText,
    #[serde(rename = "daemon", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_daemon: MaybeMissing<WireText>,
    #[serde(rename = "killGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_killGraceMs: WireNumber,
    #[serde(rename = "maxStderrBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxStderrBytes: WireNumber,
});
