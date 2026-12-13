#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SkippedBundle {
    #[serde(rename = "packageName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageName: WireText,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::named_wire_record!(T_BundlePlugin {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "bundleDir", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bundleDir: WireText,
});
crate::named_wire_record!(T_LinkedRoot {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "realPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_realPath: WireText,
});
