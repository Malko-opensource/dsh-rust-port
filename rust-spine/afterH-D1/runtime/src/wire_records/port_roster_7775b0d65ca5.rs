#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ClientRosterRow {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "inject", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inject: Vec<WireText>,
    #[serde(rename = "immediately", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_immediately: bool,
});
