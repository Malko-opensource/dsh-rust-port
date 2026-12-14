#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DesktopPaths {
    #[serde(rename = "profile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profile: WireText,
    #[serde(rename = "lock", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lock: WireText,
});
