#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_ProductTelemetryScalar = crate::wire_records::port_event_log_dcc9ff296d2a::T_OTelEventScalar;
crate::wire_choices!(N_8_T_Config_f_compression, V0 => "none", V1 => "gzip");
crate::named_wire_record!(T_Config {
    #[serde(rename = "endpoint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endpoint: WireText,
    #[serde(rename = "channel", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_channel: WireText,
    #[serde(rename = "serviceName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_serviceName: WireText,
    #[serde(rename = "serviceVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_serviceVersion: WireText,
    #[serde(rename = "compression", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_compression: MaybeMissing<N_8_T_Config_f_compression>,
    #[serde(rename = "maxExportBatchSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxExportBatchSize: WireNumber,
    #[serde(rename = "maxQueueSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxQueueSize: WireNumber,
    #[serde(rename = "scheduledDelayMillis", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledDelayMillis: WireNumber,
    #[serde(rename = "timeoutMillis", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMillis: WireNumber,
    #[serde(rename = "exportTimeoutMillis", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exportTimeoutMillis: WireNumber,
    #[serde(rename = "shutdownTimeoutMillis", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shutdownTimeoutMillis: WireNumber,
});
