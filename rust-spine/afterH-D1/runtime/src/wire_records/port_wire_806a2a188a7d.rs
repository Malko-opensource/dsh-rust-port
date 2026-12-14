#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_23_T_CodexWireFailureFacts_f_stage, V0 => "turn-start", V1 => "turn");
crate::wire_choices!(N_23_T_CodexWireFailureFacts_f_category, V0 => "limit", V1 => "access-policy", V2 => "service", V3 => "transport", V4 => "product-error", V5 => "invalid-result", V6 => "unknown");
crate::named_wire_record!(T_CodexWireFailureFacts {
    #[serde(rename = "stage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stage: N_23_T_CodexWireFailureFacts_f_stage,
    #[serde(rename = "category", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_category: N_23_T_CodexWireFailureFacts_f_category,
    #[serde(rename = "httpStatus", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_httpStatus: MaybeMissing<WireNumber>,
});
