#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_HostPluginConfig {
    #[serde(rename = "host", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_host: MaybeMissing<crate::wire_records::port_controller_52f7ac52b918::N_18_T_InspectorOptions_f_host>,
    #[serde(rename = "port", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_port: MaybeMissing<WireNumber>,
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
    #[serde(rename = "clientOrigins", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_clientOrigins: MaybeMissing<Vec<WireText>>,
});
pub use crate::wire_records::port_controller_52f7ac52b918::T_InspectorEndpoint as T_InspectorEndpoint;
pub use crate::wire_records::port_controller_52f7ac52b918::T_InspectorOptions as T_InspectorOptions;
pub use crate::wire_records::port_controller_52f7ac52b918::T_InspectorSpec as T_InspectorSpec;
pub use crate::wire_records::port_model_0cb0c690ba55::T_CordisRuntimeConnection as T_CordisRuntimeConnection;
pub use crate::wire_records::port_control_f66609f46662::T_InspectorClientBootstrap as T_InspectorClientBootstrap;
pub use crate::wire_records::port_observation_a03fa3b7de88::T_InspectorRecordInput as T_InspectorRecordInput;
pub use crate::wire_records::port_observation_a03fa3b7de88::T_InspectorSourceKind as T_InspectorSourceKind;
pub use crate::wire_records::port_json_09a4a81a199a::T_InspectorJsonObject as T_InspectorJsonObject;
pub use crate::wire_records::port_json_09a4a81a199a::T_InspectorJsonPrimitive as T_InspectorJsonPrimitive;
pub use crate::wire_records::port_json_09a4a81a199a::T_InspectorJsonValue as T_InspectorJsonValue;
