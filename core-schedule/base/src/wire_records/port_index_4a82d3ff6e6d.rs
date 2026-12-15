#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxConcurrentJobsPerOwner", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxConcurrentJobsPerOwner: MaybeMissing<WireNumber>,
    #[serde(rename = "retainBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_retainBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "settledRetainBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_settledRetainBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "pumpPollMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pumpPollMs: MaybeMissing<WireNumber>,
});
