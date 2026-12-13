#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PiImageRequestBudget {
    #[serde(rename = "maxPixels", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPixels: WireNumber,
    #[serde(rename = "maxWidth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxWidth: MaybeMissing<WireNumber>,
    #[serde(rename = "maxHeight", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxHeight: MaybeMissing<WireNumber>,
    #[serde(rename = "maxImageBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImageBytes: WireNumber,
});
