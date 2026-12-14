#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "prefix", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prefix: WireText,
    #[serde(rename = "suffix", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_suffix: MaybeMissing<WireText>,
    #[serde(rename = "complete", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_complete: MaybeMissing<bool>,
    #[serde(rename = "includeRuntimeContext", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_includeRuntimeContext: MaybeMissing<bool>,
});
