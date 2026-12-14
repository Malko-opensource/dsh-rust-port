#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_BackoffConfig {
    #[serde(rename = "initialDelayMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_initialDelayMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxDelayMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxDelayMs: MaybeMissing<WireNumber>,
    #[serde(rename = "jitterRatio", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jitterRatio: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_25_T_NormalRetryPolicyConfig_f_mode, V0 => "normal");
crate::named_wire_record!(T_NormalRetryPolicyConfig {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_25_T_NormalRetryPolicyConfig_f_mode,
    #[serde(rename = "maxRetries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxRetries: MaybeMissing<WireNumber>,
    #[serde(rename = "retryableCodes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_retryableCodes: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "backoff", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_backoff: MaybeMissing<T_BackoffConfig>,
});
crate::wire_choices!(N_25_T_AlwaysRetryPolicyConfig_f_mode, V0 => "always");
crate::named_wire_record!(T_AlwaysRetryPolicyConfig {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_25_T_AlwaysRetryPolicyConfig_f_mode,
    #[serde(rename = "backoff", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_backoff: MaybeMissing<T_BackoffConfig>,
});
crate::tagged_wire_union!(T_RetryPolicyConfig, "mode",
    V0(T_NormalRetryPolicyConfig) => ["normal"],
    V1(T_AlwaysRetryPolicyConfig) => ["always"],
);
crate::named_wire_record!(T_ResolvedRetryBackoff {
    #[serde(rename = "initialDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_initialDelayMs: WireNumber,
    #[serde(rename = "maxDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDelayMs: WireNumber,
    #[serde(rename = "jitterRatio", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jitterRatio: WireNumber,
});
crate::wire_choices!(N_27_T_ResolvedNormalRetryPolicy_f_mode, V0 => "normal");
crate::named_wire_record!(T_ResolvedNormalRetryPolicy {
    #[serde(rename = "initialDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_initialDelayMs: WireNumber,
    #[serde(rename = "maxDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDelayMs: WireNumber,
    #[serde(rename = "jitterRatio", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jitterRatio: WireNumber,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_27_T_ResolvedNormalRetryPolicy_f_mode,
    #[serde(rename = "maxRetries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRetries: WireNumber,
    #[serde(rename = "retryableCodes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retryableCodes: Vec<WireText>,
});
crate::wire_choices!(N_27_T_ResolvedAlwaysRetryPolicy_f_mode, V0 => "always");
crate::named_wire_record!(T_ResolvedAlwaysRetryPolicy {
    #[serde(rename = "initialDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_initialDelayMs: WireNumber,
    #[serde(rename = "maxDelayMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDelayMs: WireNumber,
    #[serde(rename = "jitterRatio", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jitterRatio: WireNumber,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_27_T_ResolvedAlwaysRetryPolicy_f_mode,
});
crate::tagged_wire_union!(T_ResolvedRetryPolicy, "mode",
    V0(T_ResolvedNormalRetryPolicy) => ["normal"],
    V1(T_ResolvedAlwaysRetryPolicy) => ["always"],
);
