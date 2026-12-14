#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PluginReferenceInput {
    #[serde(rename = "packageName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageName: WireText,
    #[serde(rename = "label", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_label: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_PluginMentionMatch {
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: WireNumber,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: WireNumber,
    #[serde(rename = "packageName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageName: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
});
crate::named_wire_record!(T_PluginMentionReference {
    #[serde(rename = "packageName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageName: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
});
