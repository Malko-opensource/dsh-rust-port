#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SharedSnapshotClaim {
    #[serde(rename = "scenario", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scenario: WireText,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
});
crate::named_wire_record!(T_NamedSnapshotContent {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
});
crate::named_wire_record!(T_FixtureReplacement {
    #[serde(rename = "from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_from: WireText,
    #[serde(rename = "to", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_to: WireText,
});
