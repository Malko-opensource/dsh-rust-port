#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DomainErrorCode, V0 => "already-open", V1 => "facet-unsupported", V2 => "invalid-record", V3 => "missing-key", V4 => "closed");
crate::named_wire_record!(T_InvalidRecordDetail {
    #[serde(rename = "table", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_table: WireText,
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
});
