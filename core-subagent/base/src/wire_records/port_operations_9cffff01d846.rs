#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PackageOperationContext {
    #[serde(rename = "profile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profile: WireText,
    #[serde(rename = "dir", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_dir: MaybeMissing<WireText>,
    #[serde(rename = "installAnchor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_installAnchor: WireText,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "home", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_home: MaybeMissing<WireText>,
});
