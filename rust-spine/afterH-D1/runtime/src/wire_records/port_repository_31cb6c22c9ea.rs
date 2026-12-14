#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PreviewFixture {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "trees", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_trees: Vec<crate::wire_records::port_pack_65a273c23dac::T_ImageTree>,
});
crate::named_wire_record!(T_ProfileRoster {
    #[serde(rename = "bundles", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bundles: Vec<WireText>,
    #[serde(rename = "roster", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_roster: Vec<WireText>,
});
