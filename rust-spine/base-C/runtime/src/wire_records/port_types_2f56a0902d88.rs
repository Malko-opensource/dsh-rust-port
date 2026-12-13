#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_TranscriptionRequest {
    #[serde(rename = "audioBase64", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_audioBase64: WireText,
    #[serde(rename = "providerId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_providerId: MaybeMissing<crate::brands::port_types_5fc8b8260df2::T_SpeechProviderId>,
    #[serde(rename = "language", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_language: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SpeechCatalog {
    #[serde(rename = "providers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providers: Vec<crate::wire_records::port_types_5fc8b8260df2::T_SpeechProviderView>,
    #[serde(rename = "selection", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_selection: crate::wire_records::port_types_5fc8b8260df2::T_SpeechSelection,
    #[serde(rename = "maxAudioBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxAudioBytes: WireNumber,
    #[serde(rename = "maxDurationSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDurationSeconds: WireNumber,
});
