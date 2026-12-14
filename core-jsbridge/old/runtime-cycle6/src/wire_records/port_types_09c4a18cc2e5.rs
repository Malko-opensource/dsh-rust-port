#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DeepSeekPluginPackageIdentity {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_version: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_DeepSeekPluginPackageInventoryExtension {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "packages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packages: Vec<T_DeepSeekPluginPackageIdentity>,
});
