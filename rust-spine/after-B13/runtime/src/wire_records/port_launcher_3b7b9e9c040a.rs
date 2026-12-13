#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_AgentUnderTest {
    #[serde(rename = "binScript", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_binScript: WireText,
    #[serde(rename = "libBinScript", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_libBinScript: MaybeMissing<WireText>,
    #[serde(rename = "configPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_configPath: WireText,
    #[serde(rename = "profile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_profile: MaybeMissing<WireText>,
    #[serde(rename = "tsconfigPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tsconfigPath: WireText,
});
