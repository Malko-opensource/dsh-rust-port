#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "runtime", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runtime: WireText,
    #[serde(rename = "providerName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_providerName: MaybeMissing<WireText>,
    #[serde(rename = "model", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_model: MaybeMissing<WireText>,
    #[serde(rename = "effort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_effort: MaybeMissing<WireText>,
    #[serde(rename = "env", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_env: MaybeMissing<crate::wire::WireMap<Nullable<WireText>>>,
    #[serde(rename = "launchArgs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_launchArgs: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_run_6157e4d5fc20::T_OarFailureCode as T_OarFailureCode;
