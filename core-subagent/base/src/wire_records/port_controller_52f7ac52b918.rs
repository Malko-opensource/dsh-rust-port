#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_18_T_InspectorOptions_f_host, V0 => "127.0.0.1");
crate::named_wire_record!(T_InspectorOptions {
    #[serde(rename = "host", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_host: MaybeMissing<N_18_T_InspectorOptions_f_host>,
    #[serde(rename = "port", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_port: MaybeMissing<WireNumber>,
    #[serde(rename = "clientOrigins", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_clientOrigins: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "captureFetch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_captureFetch: MaybeMissing<bool>,
    #[serde(rename = "maxRequestBodyBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxRequestBodyBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxResponseBodyBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxResponseBodyBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxBodyChunkBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxBodyChunkBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxJournalBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxJournalBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxRetainedRequests", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxRetainedRequests: MaybeMissing<WireNumber>,
    #[serde(rename = "maxSourceFrameBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxSourceFrameBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxSourceRecordsPerFrame", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxSourceRecordsPerFrame: MaybeMissing<WireNumber>,
    #[serde(rename = "maxQueuedRecords", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxQueuedRecords: MaybeMissing<WireNumber>,
    #[serde(rename = "maxQueuedBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxQueuedBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "startupTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_startupTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "stopTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stopTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "clientReconnectBaseMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_clientReconnectBaseMs: MaybeMissing<WireNumber>,
    #[serde(rename = "clientReconnectMaxMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_clientReconnectMaxMs: MaybeMissing<WireNumber>,
    #[serde(rename = "clientRuntimeTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_clientRuntimeTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "queryTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_queryTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxClientRuntimeObjects", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxClientRuntimeObjects: MaybeMissing<WireNumber>,
    #[serde(rename = "maxClientRuntimeProperties", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxClientRuntimeProperties: MaybeMissing<WireNumber>,
    #[serde(rename = "maxClientSourceBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxClientSourceBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxCordisNodes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxCordisNodes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxDisconnectedCordisTrees", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxDisconnectedCordisTrees: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_15_T_InspectorSpec_f_host, V0 => "127.0.0.1");
crate::named_wire_record!(T_InspectorSpec {
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: N_15_T_InspectorSpec_f_host,
    #[serde(rename = "port", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_port: WireNumber,
    #[serde(rename = "clientOrigins", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clientOrigins: Vec<WireText>,
    #[serde(rename = "captureFetch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_captureFetch: bool,
    #[serde(rename = "maxRequestBodyBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRequestBodyBytes: WireNumber,
    #[serde(rename = "maxResponseBodyBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResponseBodyBytes: WireNumber,
    #[serde(rename = "maxBodyChunkBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBodyChunkBytes: WireNumber,
    #[serde(rename = "maxJournalBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxJournalBytes: WireNumber,
    #[serde(rename = "maxRetainedRequests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRetainedRequests: WireNumber,
    #[serde(rename = "maxSourceFrameBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxSourceFrameBytes: WireNumber,
    #[serde(rename = "maxSourceRecordsPerFrame", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxSourceRecordsPerFrame: WireNumber,
    #[serde(rename = "maxQueuedRecords", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxQueuedRecords: WireNumber,
    #[serde(rename = "maxQueuedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxQueuedBytes: WireNumber,
    #[serde(rename = "startupTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startupTimeoutMs: WireNumber,
    #[serde(rename = "stopTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stopTimeoutMs: WireNumber,
    #[serde(rename = "clientReconnectBaseMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clientReconnectBaseMs: WireNumber,
    #[serde(rename = "clientReconnectMaxMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clientReconnectMaxMs: WireNumber,
    #[serde(rename = "clientRuntimeTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clientRuntimeTimeoutMs: WireNumber,
    #[serde(rename = "queryTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_queryTimeoutMs: WireNumber,
    #[serde(rename = "maxClientRuntimeObjects", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxClientRuntimeObjects: WireNumber,
    #[serde(rename = "maxClientRuntimeProperties", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxClientRuntimeProperties: WireNumber,
    #[serde(rename = "maxClientSourceBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxClientSourceBytes: WireNumber,
    #[serde(rename = "maxCordisNodes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCordisNodes: WireNumber,
    #[serde(rename = "maxDisconnectedCordisTrees", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDisconnectedCordisTrees: WireNumber,
});
crate::named_wire_record!(T_InspectorEndpoint {
    #[serde(rename = "httpUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_httpUrl: WireText,
    #[serde(rename = "webSocketDebuggerUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_webSocketDebuggerUrl: WireText,
    #[serde(rename = "devtoolsFrontendUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_devtoolsFrontendUrl: WireText,
    #[serde(rename = "client", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_client: crate::wire_records::port_control_f66609f46662::T_InspectorClientBootstrap,
});
