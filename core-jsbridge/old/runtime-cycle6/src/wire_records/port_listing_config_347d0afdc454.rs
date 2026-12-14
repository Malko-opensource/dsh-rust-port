#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ModelListingOptions {
    #[serde(rename = "modelsTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_modelsTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "modelsMaxAgeMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_modelsMaxAgeMs: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ListingTiming {
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxAgeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxAgeMs: WireNumber,
});
crate::named_wire_record!(T_ListingSettings {
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxAgeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxAgeMs: WireNumber,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
});
