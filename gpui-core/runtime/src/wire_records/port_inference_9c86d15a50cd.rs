#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_InferenceConfig {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: WireText,
    #[serde(rename = "dataRoot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dataRoot: WireText,
    #[serde(rename = "modelDirectory", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_modelDirectory: MaybeMissing<WireText>,
    #[serde(rename = "vadModelPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_vadModelPath: MaybeMissing<WireText>,
    #[serde(rename = "precision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_precision: crate::wire_records::port_config_d9dae0ac9727::N_8_T_Config_f_precision,
    #[serde(rename = "modelOrigin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_modelOrigin: MaybeMissing<WireText>,
    #[serde(rename = "modelOrigins", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_modelOrigins: Vec<WireText>,
    #[serde(rename = "modelProbeTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_modelProbeTimeoutMs: WireNumber,
    #[serde(rename = "threads", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_threads: WireNumber,
    #[serde(rename = "segmentSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_segmentSeconds: WireNumber,
    #[serde(rename = "vadThreshold", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_vadThreshold: WireNumber,
    #[serde(rename = "minSpeechSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minSpeechSeconds: WireNumber,
    #[serde(rename = "minSilenceSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minSilenceSeconds: WireNumber,
    #[serde(rename = "vadOnsetPaddingSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_vadOnsetPaddingSeconds: WireNumber,
    #[serde(rename = "maxAudioBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxAudioBytes: WireNumber,
    #[serde(rename = "prepareTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prepareTimeoutMs: WireNumber,
    #[serde(rename = "inferenceTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inferenceTimeoutMs: WireNumber,
    #[serde(rename = "idleTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_idleTimeoutMs: WireNumber,
    #[serde(rename = "maxPending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPending: WireNumber,
    #[serde(rename = "graceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_graceMs: WireNumber,
    #[serde(rename = "maxLogBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxLogBytes: WireNumber,
    #[serde(rename = "maxResponseBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResponseBytes: WireNumber,
    #[serde(rename = "progressIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_progressIntervalMs: WireNumber,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tokens: WireText,
    #[serde(rename = "vad", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_vad: WireText,
});
