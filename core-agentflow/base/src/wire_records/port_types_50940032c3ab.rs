#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CompactionPolicyConfig {
    #[serde(rename = "thresholdRatio", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thresholdRatio: MaybeMissing<WireNumber>,
    #[serde(rename = "headroomTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_headroomTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "retainRatio", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_retainRatio: MaybeMissing<WireNumber>,
    #[serde(rename = "retainTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_retainTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "summarizationProvider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summarizationProvider: MaybeMissing<WireText>,
    #[serde(rename = "summarizationModel", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summarizationModel: MaybeMissing<WireText>,
    #[serde(rename = "maxTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "compactionRetries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_compactionRetries: MaybeMissing<WireNumber>,
    #[serde(rename = "maxOverflowRetries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxOverflowRetries: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ModelCompactPolicyConfig {
    #[serde(rename = "thresholdRatio", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thresholdRatio: MaybeMissing<WireNumber>,
    #[serde(rename = "headroomTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_headroomTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "retainRatio", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_retainRatio: MaybeMissing<WireNumber>,
    #[serde(rename = "retainTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_retainTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "summarizationProvider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summarizationProvider: MaybeMissing<WireText>,
    #[serde(rename = "summarizationModel", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summarizationModel: MaybeMissing<WireText>,
    #[serde(rename = "maxTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "compactionRetries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_compactionRetries: MaybeMissing<WireNumber>,
    #[serde(rename = "maxOverflowRetries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxOverflowRetries: MaybeMissing<WireNumber>,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
});
crate::named_wire_record!(T_BasicCompactionConfig {
    #[serde(rename = "thresholdRatio", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thresholdRatio: MaybeMissing<WireNumber>,
    #[serde(rename = "headroomTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_headroomTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "retainRatio", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_retainRatio: MaybeMissing<WireNumber>,
    #[serde(rename = "retainTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_retainTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "summarizationProvider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summarizationProvider: MaybeMissing<WireText>,
    #[serde(rename = "summarizationModel", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summarizationModel: MaybeMissing<WireText>,
    #[serde(rename = "maxTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTokens: MaybeMissing<WireNumber>,
    #[serde(rename = "compactionRetries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_compactionRetries: MaybeMissing<WireNumber>,
    #[serde(rename = "maxOverflowRetries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxOverflowRetries: MaybeMissing<WireNumber>,
    #[serde(rename = "modelPolicies", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_modelPolicies: MaybeMissing<Vec<T_ModelCompactPolicyConfig>>,
    #[serde(rename = "auto", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_auto: MaybeMissing<bool>,
});
