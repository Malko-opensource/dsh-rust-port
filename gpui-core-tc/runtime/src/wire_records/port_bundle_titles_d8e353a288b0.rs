#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_BundleTitles = crate::wire::WireMap<WireText>;
crate::named_wire_record!(T_BundleTitleEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "titles", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_titles: MaybeMissing<T_BundleTitles>,
    #[serde(rename = "core", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_core: bool,
});
crate::named_wire_record!(T_BundleTitleRow {
    #[serde(rename = "moduleName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_moduleName: MaybeMissing<WireText>,
});
