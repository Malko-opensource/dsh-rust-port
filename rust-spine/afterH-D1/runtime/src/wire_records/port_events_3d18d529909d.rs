#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DomainChangedBase {
    #[serde(rename = "domain", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_domain: WireText,
    #[serde(rename = "table", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_table: WireText,
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
});
