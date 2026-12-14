#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_TurnTokenUsageRoute {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
});
crate::named_wire_record!(T_TurnTokenUsage {
    #[serde(rename = "uncachedInputTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uncachedInputTokens: WireNumber,
    #[serde(rename = "outputTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outputTokens: WireNumber,
    #[serde(rename = "totalTokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_totalTokens: WireNumber,
    #[serde(rename = "cacheReadTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cacheReadTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "cacheWriteTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cacheWriteTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "reasoningTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "routes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_routes: MaybeMissing<Vec<T_TurnTokenUsageRoute>>,
});
