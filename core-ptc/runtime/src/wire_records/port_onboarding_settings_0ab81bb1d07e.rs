#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_OnboardingStep, V0 => "welcome", V1 => "credit", V2 => "purpose", V3 => "process", V4 => "done");
crate::wire_choices!(T_OnboardingPurpose, V0 => "office", V1 => "development", V2 => "both");
crate::wire_choices!(T_OnboardingProcess, V0 => "compact", V1 => "standard", V2 => "detailed");
crate::wire_choices!(N_38_N_20_T_OnboardingProgress_f_completion_present, V0 => "completed", V1 => "skipped", V2 => "api-key");
crate::wire_choices!(N_20_T_OnboardingProgress_f_usage, V0 => "compact", V1 => "detailed");
crate::named_wire_record!(T_OnboardingProgress {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "step", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_step: T_OnboardingStep,
    #[serde(rename = "purpose", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_purpose: Nullable<T_OnboardingPurpose>,
    #[serde(rename = "process", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_process: Nullable<T_OnboardingProcess>,
    #[serde(rename = "completion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_completion: Nullable<N_38_N_20_T_OnboardingProgress_f_completion_present>,
    #[serde(rename = "usage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_usage: N_20_T_OnboardingProgress_f_usage,
    #[serde(rename = "developerTools", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_developerTools: bool,
});
crate::wire_choices!(N_20_T_OnboardingSettings_f_usage, V0 => "compact", V1 => "detailed");
crate::wire_choices!(N_38_N_20_T_OnboardingSettings_f_completion_present, V0 => "completed", V1 => "skipped", V2 => "api-key");
crate::named_wire_record!(T_OnboardingSettings {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "step", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_step: T_OnboardingStep,
    #[serde(rename = "usage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_usage: N_20_T_OnboardingSettings_f_usage,
    #[serde(rename = "developerTools", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_developerTools: bool,
    #[serde(rename = "purpose", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_purpose: MaybeMissing<Nullable<T_OnboardingPurpose>>,
    #[serde(rename = "process", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_process: MaybeMissing<Nullable<T_OnboardingProcess>>,
    #[serde(rename = "completion", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_completion: MaybeMissing<Nullable<N_38_N_20_T_OnboardingSettings_f_completion_present>>,
});
