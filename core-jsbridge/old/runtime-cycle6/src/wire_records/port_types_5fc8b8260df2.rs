#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_SpeechProviderId = crate::brands::port_types_5fc8b8260df2::T_SpeechProviderId;
crate::named_wire_record!(T_SpeechSetupEstimate {
    #[serde(rename = "recommendedDiskBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_recommendedDiskBytes: WireNumber,
    #[serde(rename = "expectedMemoryBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expectedMemoryBytes: WireNumber,
    #[serde(rename = "minimumMinutes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minimumMinutes: WireNumber,
    #[serde(rename = "maximumMinutes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maximumMinutes: WireNumber,
});
crate::wire_choices!(N_20_T_SpeechProviderInfo_f_location, V0 => "host-local", V1 => "cloud");
crate::named_wire_record!(T_SpeechProviderInfo {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_SpeechProviderId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: N_20_T_SpeechProviderInfo_f_location,
    #[serde(rename = "languages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_languages: Vec<WireText>,
    #[serde(rename = "setupEstimate", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_setupEstimate: MaybeMissing<T_SpeechSetupEstimate>,
    #[serde(rename = "downloadSources", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_downloadSources: MaybeMissing<Vec<WireText>>,
});
crate::wire_choices!(T_SpeechPreparationStepKind, V0 => "check", V1 => "model", V2 => "vad", V3 => "verify", V4 => "load");
crate::wire_choices!(N_23_T_SpeechPreparationStep_f_status, V0 => "pending", V1 => "running", V2 => "complete", V3 => "failed", V4 => "cancelled");
crate::named_wire_record!(T_SpeechPreparationStep {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: T_SpeechPreparationStepKind,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_23_T_SpeechPreparationStep_f_status,
    #[serde(rename = "startedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_startedAt: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_23_T_SpeechDownloadFailure_f_reason, V0 => "network", V1 => "dns", V2 => "timeout", V3 => "certificate", V4 => "http", V5 => "integrity", V6 => "storage", V7 => "unknown");
crate::named_wire_record!(T_SpeechDownloadFailure {
    #[serde(rename = "resource", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_resource: WireText,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_23_T_SpeechDownloadFailure_f_reason,
    #[serde(rename = "code", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_code: MaybeMissing<WireText>,
    #[serde(rename = "status", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_status: MaybeMissing<WireNumber>,
});
crate::wire_choices!(T_SpeechUnavailableReason, V0 => "sign-in-required");
crate::wire_choices!(N_32_N_24_T_SpeechPreparationState_V0_f_phase, V0 => "unprepared", V1 => "ready", V2 => "standby", V3 => "cancelled");
crate::named_wire_record!(N_24_T_SpeechPreparationState_V0 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_32_N_24_T_SpeechPreparationState_V0_f_phase,
    #[serde(rename = "step", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_step: MaybeMissing<T_SpeechPreparationStepKind>,
    #[serde(rename = "steps", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_steps: MaybeMissing<Vec<T_SpeechPreparationStep>>,
});
crate::wire_choices!(N_32_N_24_T_SpeechPreparationState_V1_f_phase, V0 => "unavailable");
crate::named_wire_record!(N_24_T_SpeechPreparationState_V1 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_32_N_24_T_SpeechPreparationState_V1_f_phase,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: T_SpeechUnavailableReason,
    #[serde(rename = "step", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_step: MaybeMissing<T_SpeechPreparationStepKind>,
    #[serde(rename = "steps", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_steps: MaybeMissing<Vec<T_SpeechPreparationStep>>,
});
crate::wire_choices!(N_32_N_24_T_SpeechPreparationState_V2_f_phase, V0 => "downloading");
crate::named_wire_record!(N_24_T_SpeechPreparationState_V2 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_32_N_24_T_SpeechPreparationState_V2_f_phase,
    #[serde(rename = "resource", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_resource: WireText,
    #[serde(rename = "completedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_completedBytes: WireNumber,
    #[serde(rename = "totalBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_totalBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "step", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_step: MaybeMissing<T_SpeechPreparationStepKind>,
    #[serde(rename = "steps", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_steps: MaybeMissing<Vec<T_SpeechPreparationStep>>,
});
crate::wire_choices!(N_32_N_24_T_SpeechPreparationState_V3_f_phase, V0 => "checking", V1 => "loading", V2 => "waking", V3 => "cancelling");
crate::named_wire_record!(N_24_T_SpeechPreparationState_V3 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_32_N_24_T_SpeechPreparationState_V3_f_phase,
    #[serde(rename = "startedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startedAt: WireNumber,
    #[serde(rename = "step", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_step: MaybeMissing<T_SpeechPreparationStepKind>,
    #[serde(rename = "steps", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_steps: MaybeMissing<Vec<T_SpeechPreparationStep>>,
});
crate::wire_choices!(N_32_N_24_T_SpeechPreparationState_V4_f_phase, V0 => "failed");
crate::named_wire_record!(N_24_T_SpeechPreparationState_V4 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_32_N_24_T_SpeechPreparationState_V4_f_phase,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "download", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_download: MaybeMissing<T_SpeechDownloadFailure>,
    #[serde(rename = "step", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_step: MaybeMissing<T_SpeechPreparationStepKind>,
    #[serde(rename = "steps", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_steps: MaybeMissing<Vec<T_SpeechPreparationStep>>,
});
crate::tagged_wire_union!(T_SpeechPreparationState, "phase",
    V0(N_24_T_SpeechPreparationState_V0) => ["unprepared", "ready", "standby", "cancelled"],
    V1(N_24_T_SpeechPreparationState_V1) => ["unavailable"],
    V2(N_24_T_SpeechPreparationState_V2) => ["downloading"],
    V3(N_24_T_SpeechPreparationState_V3) => ["checking", "loading", "waking", "cancelling"],
    V4(N_24_T_SpeechPreparationState_V4) => ["failed"],
);
impl T_SpeechPreparationState {
    pub fn from_unavailable(f_reason: T_SpeechUnavailableReason, f_step: MaybeMissing<T_SpeechPreparationStepKind>, f_steps: MaybeMissing<Vec<T_SpeechPreparationStep>>) -> Self { Self::V1(N_24_T_SpeechPreparationState_V1 { f_phase: N_32_N_24_T_SpeechPreparationState_V1_f_phase::V0, f_reason, f_step, f_steps }) }
    pub fn from_downloading(f_resource: WireText, f_completedBytes: WireNumber, f_totalBytes: MaybeMissing<WireNumber>, f_step: MaybeMissing<T_SpeechPreparationStepKind>, f_steps: MaybeMissing<Vec<T_SpeechPreparationStep>>) -> Self { Self::V2(N_24_T_SpeechPreparationState_V2 { f_phase: N_32_N_24_T_SpeechPreparationState_V2_f_phase::V0, f_resource, f_completedBytes, f_totalBytes, f_step, f_steps }) }
    pub fn from_failed(f_message: WireText, f_download: MaybeMissing<T_SpeechDownloadFailure>, f_step: MaybeMissing<T_SpeechPreparationStepKind>, f_steps: MaybeMissing<Vec<T_SpeechPreparationStep>>) -> Self { Self::V4(N_24_T_SpeechPreparationState_V4 { f_phase: N_32_N_24_T_SpeechPreparationState_V4_f_phase::V0, f_message, f_download, f_step, f_steps }) }
}
crate::wire_choices!(N_20_T_SpeechProviderView_f_location, V0 => "host-local", V1 => "cloud");
crate::named_wire_record!(T_SpeechProviderView {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_SpeechProviderId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: N_20_T_SpeechProviderView_f_location,
    #[serde(rename = "languages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_languages: Vec<WireText>,
    #[serde(rename = "setupEstimate", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_setupEstimate: MaybeMissing<T_SpeechSetupEstimate>,
    #[serde(rename = "downloadSources", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_downloadSources: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "preparation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_preparation: T_SpeechPreparationState,
});
crate::wire_choices!(T_SpeechAutomaticChoice, V0 => "auto");
crate::wire_choices!(N_17_T_SpeechSelection_f_mode, V0 => "auto", V1 => "explicit");
crate::named_wire_record!(T_SpeechSelection {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_17_T_SpeechSelection_f_mode,
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: T_SpeechProviderId,
    #[serde(rename = "language", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_language: WireText,
});
crate::wire_choices!(T_SpeechFailureCode, V0 => "sign-in-required", V1 => "api-key-invalid", V2 => "rate-limited", V3 => "quota-exceeded", V4 => "service-unavailable", V5 => "invalid-audio", V6 => "timeout", V7 => "service-error");
crate::named_wire_record!(T_SpeechSnapshot {
    #[serde(rename = "providers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providers: Vec<T_SpeechProviderView>,
    #[serde(rename = "selection", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_selection: T_SpeechSelection,
});
crate::named_wire_record!(T_SpeechPreparationOptions {
    #[serde(rename = "downloadSource", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_downloadSource: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_Transcript {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "audioSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_audioSeconds: WireNumber,
    #[serde(rename = "inferenceSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inferenceSeconds: WireNumber,
});
