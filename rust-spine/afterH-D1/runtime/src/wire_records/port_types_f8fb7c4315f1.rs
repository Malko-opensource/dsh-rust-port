#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_DeepSeekLlmApiJson = crate::wire_json::WireJson;
crate::named_wire_record!(T_DeepSeekLlmApiHeaderRequest {
    #[serde(rename = "sessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionId: MaybeMissing<WireText>,
    #[serde(rename = "purpose", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_purpose: MaybeMissing<WireText>,
});
