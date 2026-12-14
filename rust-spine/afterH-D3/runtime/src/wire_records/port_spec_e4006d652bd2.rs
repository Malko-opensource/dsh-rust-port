#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionReadRecord {
    #[serde(rename = "completedTurn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_completedTurn: WireNumber,
    #[serde(rename = "failed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failed: bool,
    #[serde(rename = "readTurn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readTurn: WireNumber,
    #[serde(rename = "manualUnread", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_manualUnread: bool,
});
