#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "runnerCommand", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_runnerCommand: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "runnerFailureSignatures", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_runnerFailureSignatures: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "probeTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_probeTimeoutMs: MaybeMissing<WireNumber>,
});
