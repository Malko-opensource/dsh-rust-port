#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_LlmCallControls {
    #[serde(rename = "reasoningEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningEffort: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_ReasoningEffortId>,
    #[serde(rename = "temperature", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_temperature: MaybeMissing<WireNumber>,
    #[serde(rename = "maxTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "stop", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stop: MaybeMissing<Vec<WireText>>,
});
crate::named_wire_record!(T_LlmCallConfig {
    #[serde(rename = "reasoningEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningEffort: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_ReasoningEffortId>,
    #[serde(rename = "temperature", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_temperature: MaybeMissing<WireNumber>,
    #[serde(rename = "maxTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "stop", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stop: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
});
crate::named_wire_record!(T_LlmCallConfigAdapterDefaults {
    #[serde(rename = "reasoningEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningEffort: MaybeMissing<True>,
    #[serde(rename = "maxTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTokens: MaybeMissing<True>,
});
