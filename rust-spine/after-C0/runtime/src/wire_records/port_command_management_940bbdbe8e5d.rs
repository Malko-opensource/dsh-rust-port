#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CommandPresentation {
    #[serde(rename = "managed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_managed: bool,
    #[serde(rename = "available", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_available: bool,
    #[serde(rename = "destination", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_destination: WireText,
    #[serde(rename = "activeCommand", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_activeCommand: MaybeMissing<WireText>,
    #[serde(rename = "target", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_target: MaybeMissing<WireText>,
    #[serde(rename = "selectionUnknown", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_selectionUnknown: MaybeMissing<bool>,
});
