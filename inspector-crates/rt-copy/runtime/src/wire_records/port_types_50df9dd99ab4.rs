#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_CuaAppHandle = crate::brands::port_types_50df9dd99ab4::T_CuaAppHandle;
pub type T_CuaSnapshotId = crate::brands::port_types_50df9dd99ab4::T_CuaSnapshotId;
pub type T_CuaElementId = crate::brands::port_types_50df9dd99ab4::T_CuaElementId;
crate::named_wire_record!(T_CuaProgramImage {
    #[serde(rename = "attachmentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachmentId: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
});
crate::named_wire_record!(T_CuaAccessibilityOptions {
    #[serde(rename = "includeMenus", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_includeMenus: MaybeMissing<bool>,
    #[serde(rename = "details", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_details: MaybeMissing<bool>,
    #[serde(rename = "showDiff", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_showDiff: MaybeMissing<bool>,
    #[serde(rename = "maxElements", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxElements: MaybeMissing<WireNumber>,
    #[serde(rename = "maxDepth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxDepth: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_CuaCoordinateOptions {
    #[serde(rename = "relative", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_relative: MaybeMissing<bool>,
});
crate::named_wire_record!(T_CuaSystemInputOptions {
    #[serde(rename = "useSystemInput", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_useSystemInput: MaybeMissing<bool>,
});
