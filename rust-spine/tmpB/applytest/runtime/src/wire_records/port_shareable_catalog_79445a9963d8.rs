#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PluginMetadata {
    #[serde(rename = "package", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_package: MaybeMissing<WireText>,
    #[serde(rename = "titles", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_titles: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "bundle", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bundle: MaybeMissing<WireText>,
    #[serde(rename = "core", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_core: MaybeMissing<bool>,
});
