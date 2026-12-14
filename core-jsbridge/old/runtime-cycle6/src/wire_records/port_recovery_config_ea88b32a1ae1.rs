#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ConnectionRecoveryConfig {
    #[serde(rename = "backoffBaseMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_backoffBaseMs: MaybeMissing<WireNumber>,
    #[serde(rename = "backoffFactor", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_backoffFactor: MaybeMissing<WireNumber>,
    #[serde(rename = "backoffMaxMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_backoffMaxMs: MaybeMissing<WireNumber>,
    #[serde(rename = "generationReadyWarnMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_generationReadyWarnMs: MaybeMissing<WireNumber>,
    #[serde(rename = "generationReadyTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_generationReadyTimeoutMs: MaybeMissing<WireNumber>,
});
