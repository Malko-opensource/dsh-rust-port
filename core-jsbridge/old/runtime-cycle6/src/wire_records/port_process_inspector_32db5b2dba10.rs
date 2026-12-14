#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ProcessIdentity {
    #[serde(rename = "pid", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pid: WireNumber,
    #[serde(rename = "started", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_started: WireText,
});
