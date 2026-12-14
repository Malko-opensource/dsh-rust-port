#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SynthesisFacts {
    #[serde(rename = "voices", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voices: Vec<WireText>,
    #[serde(rename = "voice", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voice: WireText,
    #[serde(rename = "sampleRate", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sampleRate: WireNumber,
});
crate::wire_choices!(N_17_T_ReadAloudStatus_f_state, V0 => "ready", V1 => "sign-in-required", V2 => "unavailable");
crate::named_wire_record!(T_ReadAloudStatus {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_17_T_ReadAloudStatus_f_state,
    #[serde(rename = "synthesis", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_synthesis: MaybeMissing<T_SynthesisFacts>,
});
crate::named_wire_record!(T_VoiceSelection {
    #[serde(rename = "voice", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voice: WireText,
});
crate::named_wire_record!(T_SampleRequest {
    #[serde(rename = "voice", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voice: WireText,
    #[serde(rename = "language", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_language: WireText,
});
crate::named_wire_record!(T_ReadingTarget {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
});
crate::named_wire_record!(T_ReadingSegment {
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: WireNumber,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: WireNumber,
});
crate::named_wire_record!(T_ReadingPlan {
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "segments", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_segments: Vec<T_ReadingSegment>,
    #[serde(rename = "dispatchBelowMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dispatchBelowMs: WireNumber,
    #[serde(rename = "sampleRate", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sampleRate: WireNumber,
    #[serde(rename = "voice", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voice: WireText,
});
crate::named_wire_record!(T_SegmentRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: WireNumber,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: WireNumber,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: WireNumber,
    #[serde(rename = "voice", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_voice: WireText,
});
crate::named_wire_record!(T_AudioFrame {
    #[serde(rename = "pcm", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pcm: WireText,
});
