#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_18_T_GeneratedVersion_f_engines {
    #[serde(rename = "dsh", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dsh: WireText,
});
crate::named_wire_record!(T_GeneratedVersion {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "publishTimestamp", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_publishTimestamp: WireNumber,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: crate::wire::WireMap<WireText>,
    #[serde(rename = "engines", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_engines: MaybeMissing<N_18_T_GeneratedVersion_f_engines>,
});
