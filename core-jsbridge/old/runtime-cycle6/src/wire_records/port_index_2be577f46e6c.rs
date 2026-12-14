#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
    #[serde(rename = "root", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_root: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_PrimaryRuntimeManifest {
    #[serde(rename = "desktopVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_desktopVersion: WireText,
    #[serde(rename = "platform", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_platform: WireText,
    #[serde(rename = "arch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_arch: WireText,
    #[serde(rename = "payloadDigest", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_payloadDigest: MaybeMissing<WireText>,
    #[serde(rename = "python", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_python: WireText,
    #[serde(rename = "node", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_node: MaybeMissing<WireText>,
    #[serde(rename = "pnpm", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pnpm: MaybeMissing<WireText>,
    #[serde(rename = "pythonPackages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pythonPackages: crate::wire::WireMap<WireText>,
});
crate::named_wire_record!(T_WorkspaceDependencies {
    #[serde(rename = "python", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_python: WireText,
    #[serde(rename = "node", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_node: MaybeMissing<WireText>,
    #[serde(rename = "pnpm", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pnpm: MaybeMissing<WireText>,
    #[serde(rename = "pythonPackages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pythonPackages: WireText,
    #[serde(rename = "nodePackages", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nodePackages: MaybeMissing<WireText>,
    #[serde(rename = "pythonDistributions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pythonDistributions: crate::wire::WireMap<WireText>,
});
pub use crate::wire_records::port_error_78d2b4473c8e::T_WorkspaceDependencyErrorCode as T_WorkspaceDependencyErrorCode;
