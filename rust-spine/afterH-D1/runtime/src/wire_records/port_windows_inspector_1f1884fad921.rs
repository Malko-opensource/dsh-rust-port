#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ProcessEntry {
    #[serde(rename = "pid", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pid: WireNumber,
    #[serde(rename = "parentPid", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parentPid: WireNumber,
});
crate::named_wire_record!(T_WindowsProcessState {
    #[serde(rename = "started", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_started: WireText,
    #[serde(rename = "active", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_active: bool,
});
