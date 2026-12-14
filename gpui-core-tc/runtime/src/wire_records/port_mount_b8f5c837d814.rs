#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_RowAudit {
    #[serde(rename = "failed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failed: Vec<WireText>,
    #[serde(rename = "pending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pending: Vec<WireText>,
});
