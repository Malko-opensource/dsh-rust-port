#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CdpTargetDescriptor {
    #[serde(rename = "targetId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetId: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
});
