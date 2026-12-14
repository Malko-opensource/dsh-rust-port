#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_SynthesisProviderId = crate::brands::port_types_ebb7331d5690::T_SynthesisProviderId;
crate::wire_choices!(N_22_T_SynthesisAudioFormat_f_encoding, V0 => "pcm-s16le");
crate::named_wire_record!(T_SynthesisAudioFormat {
    #[serde(rename = "encoding", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_encoding: N_22_T_SynthesisAudioFormat_f_encoding,
    #[serde(rename = "sampleRate", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sampleRate: WireNumber,
});
crate::wire_choices!(N_23_T_SynthesisProviderInfo_f_location, V0 => "host-local", V1 => "cloud");
crate::named_wire_record!(T_SynthesisProviderInfo {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_SynthesisProviderId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: N_23_T_SynthesisProviderInfo_f_location,
    #[serde(rename = "audio", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_audio: T_SynthesisAudioFormat,
    #[serde(rename = "maxCharacters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCharacters: WireNumber,
    #[serde(rename = "voices", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voices: Vec<WireText>,
});
crate::wire_choices!(T_SynthesisUnavailableReason, V0 => "sign-in-required");
crate::wire_choices!(N_31_N_23_T_SynthesisAvailability_V0_f_phase, V0 => "ready");
crate::named_wire_record!(N_23_T_SynthesisAvailability_V0 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_31_N_23_T_SynthesisAvailability_V0_f_phase,
});
crate::wire_choices!(N_31_N_23_T_SynthesisAvailability_V1_f_phase, V0 => "unavailable");
crate::named_wire_record!(N_23_T_SynthesisAvailability_V1 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_31_N_23_T_SynthesisAvailability_V1_f_phase,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: T_SynthesisUnavailableReason,
});
crate::wire_choices!(N_31_N_23_T_SynthesisAvailability_V2_f_phase, V0 => "failed");
crate::named_wire_record!(N_23_T_SynthesisAvailability_V2 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_31_N_23_T_SynthesisAvailability_V2_f_phase,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_SynthesisAvailability, "phase",
    V0(N_23_T_SynthesisAvailability_V0) => ["ready"],
    V1(N_23_T_SynthesisAvailability_V1) => ["unavailable"],
    V2(N_23_T_SynthesisAvailability_V2) => ["failed"],
);
impl T_SynthesisAvailability {
    pub fn from_ready() -> Self { Self::V0(N_23_T_SynthesisAvailability_V0 { f_phase: N_31_N_23_T_SynthesisAvailability_V0_f_phase::V0 }) }
    pub fn from_unavailable(f_reason: T_SynthesisUnavailableReason) -> Self { Self::V1(N_23_T_SynthesisAvailability_V1 { f_phase: N_31_N_23_T_SynthesisAvailability_V1_f_phase::V0, f_reason }) }
    pub fn from_failed(f_message: WireText) -> Self { Self::V2(N_23_T_SynthesisAvailability_V2 { f_phase: N_31_N_23_T_SynthesisAvailability_V2_f_phase::V0, f_message }) }
}
crate::wire_choices!(N_23_T_SynthesisProviderView_f_location, V0 => "host-local", V1 => "cloud");
crate::named_wire_record!(T_SynthesisProviderView {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_SynthesisProviderId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "location", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_location: N_23_T_SynthesisProviderView_f_location,
    #[serde(rename = "audio", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_audio: T_SynthesisAudioFormat,
    #[serde(rename = "maxCharacters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCharacters: WireNumber,
    #[serde(rename = "voices", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voices: Vec<WireText>,
    #[serde(rename = "availability", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_availability: T_SynthesisAvailability,
    #[serde(rename = "voice", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voice: WireText,
});
crate::named_wire_record!(T_SynthesisSnapshot {
    #[serde(rename = "providers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providers: Vec<T_SynthesisProviderView>,
    #[serde(rename = "selected", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_selected: T_SynthesisProviderId,
});
crate::named_wire_record!(T_SynthesisSelectionPatch {
    #[serde(rename = "voice", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voice: WireText,
});
crate::wire_choices!(T_SynthesisFailureCode, V0 => "sign-in-required", V1 => "api-key-invalid", V2 => "rate-limited", V3 => "quota-exceeded", V4 => "service-unavailable", V5 => "text-rejected", V6 => "timeout", V7 => "service-error");
crate::named_wire_record!(T_SynthesisInput {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "voice", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voice: WireText,
});
crate::named_wire_record!(T_SynthesisRequest {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "voice", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_voice: MaybeMissing<WireText>,
});
