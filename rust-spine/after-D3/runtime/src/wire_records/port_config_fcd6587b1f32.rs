#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "overscanViewports", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_overscanViewports: WireNumber,
    #[serde(rename = "reanchorHysteresis", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reanchorHysteresis: WireNumber,
    #[serde(rename = "zoomSettleMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_zoomSettleMs: WireNumber,
    #[serde(rename = "creditRetryLimit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_creditRetryLimit: WireNumber,
    #[serde(rename = "maxPagePreviewBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPagePreviewBytes: WireNumber,
    #[serde(rename = "renderBackend", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_renderBackend: crate::wire_records::port_types_42297ba14554::T_OfficeRenderBackend,
    #[serde(rename = "presentationFrameRate", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_presentationFrameRate: WireNumber,
    #[serde(rename = "maxDocumentBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDocumentBytes: WireNumber,
    #[serde(rename = "orphanRetentionMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_orphanRetentionMs: WireNumber,
    #[serde(rename = "operationTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operationTimeoutMs: WireNumber,
    #[serde(rename = "channelConnectTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_channelConnectTimeoutMs: WireNumber,
    #[serde(rename = "frameTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_frameTimeoutMs: WireNumber,
    #[serde(rename = "automaticReconnects", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_automaticReconnects: WireNumber,
    #[serde(rename = "automaticReconnectWindowMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_automaticReconnectWindowMs: WireNumber,
});
