#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_TokenUsageProjection {
    #[serde(rename = "uncachedInputTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uncachedInputTokens: WireNumber,
    #[serde(rename = "outputTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outputTokens: WireNumber,
    #[serde(rename = "cacheReadTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cacheReadTokens: WireNumber,
    #[serde(rename = "cacheWriteTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cacheWriteTokens: WireNumber,
});
crate::named_wire_record!(T_ContextPressureProjection {
    #[serde(rename = "pressureTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pressureTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "projectedTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_projectedTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "contextWindow", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_contextWindow: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ContextBreakdownProjection {
    #[serde(rename = "systemTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_systemTokens: WireNumber,
    #[serde(rename = "toolsTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolsTokens: WireNumber,
    #[serde(rename = "messageTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageTokens: WireNumber,
});
