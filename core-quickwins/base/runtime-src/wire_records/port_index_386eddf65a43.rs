#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DshHomeCategory, V0 => "config", V1 => "data", V2 => "state", V3 => "cache", V4 => "backup");
crate::named_wire_record!(T_DshPathLocation {
    #[serde(rename = "category", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_category: T_DshHomeCategory,
    #[serde(rename = "dshHome", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_dshHome: MaybeMissing<WireText>,
});
