#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CachedPatch {
    #[serde(rename = "patch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_patch: WireText,
    #[serde(rename = "attributes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attributes: WireText,
});
