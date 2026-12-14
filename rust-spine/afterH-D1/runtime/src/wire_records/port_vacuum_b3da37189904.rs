#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionStorageCompaction {
    #[serde(rename = "beforeBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_beforeBytes: WireNumber,
    #[serde(rename = "afterBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_afterBytes: WireNumber,
    #[serde(rename = "checkpointPending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checkpointPending: bool,
});
