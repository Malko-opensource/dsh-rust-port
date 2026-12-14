#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxReferences", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxReferences: MaybeMissing<WireNumber>,
    #[serde(rename = "candidateLimit", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_candidateLimit: MaybeMissing<WireNumber>,
    #[serde(rename = "maxReferenceBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxReferenceBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "referenceContextFraction", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_referenceContextFraction: MaybeMissing<WireNumber>,
});
crate::wire_choices!(T_SessionReferenceErrorCode, V0 => "SESSION_REFERENCE_INVALID_CONFIG", V1 => "SESSION_REFERENCE_INVALID_REFERENCE", V2 => "SESSION_REFERENCE_SELF_REFERENCE", V3 => "SESSION_REFERENCE_TOO_MANY", V4 => "SESSION_REFERENCE_READ_FAILED", V5 => "SESSION_REFERENCE_BUDGET_EXCEEDED", V6 => "SESSION_REFERENCE_CANCELLED");
