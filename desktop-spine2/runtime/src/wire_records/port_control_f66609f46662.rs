#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_23_T_InspectorWorkerConfig_f_host, V0 => "127.0.0.1");
crate::named_wire_record!(T_InspectorWorkerConfig {
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: N_23_T_InspectorWorkerConfig_f_host,
    #[serde(rename = "startPort", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startPort: WireNumber,
    #[serde(rename = "targetId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetId: WireText,
    #[serde(rename = "clientToken", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clientToken: WireText,
    #[serde(rename = "clientOrigins", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clientOrigins: Vec<WireText>,
    #[serde(rename = "maxSourceFrameBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxSourceFrameBytes: WireNumber,
    #[serde(rename = "maxSourceRecordsPerFrame", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxSourceRecordsPerFrame: WireNumber,
    #[serde(rename = "maxRetainedRequests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRetainedRequests: WireNumber,
    #[serde(rename = "maxJournalBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxJournalBytes: WireNumber,
    #[serde(rename = "clientRuntimeTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clientRuntimeTimeoutMs: WireNumber,
    #[serde(rename = "maxClientSourceBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxClientSourceBytes: WireNumber,
    #[serde(rename = "maxCordisNodes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCordisNodes: WireNumber,
    #[serde(rename = "maxDisconnectedCordisTrees", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDisconnectedCordisTrees: WireNumber,
});
crate::wire_choices!(N_25_T_InspectorWorkerShutdown_f_type, V0 => "shutdown");
crate::named_wire_record!(T_InspectorWorkerShutdown {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_25_T_InspectorWorkerShutdown_f_type,
});
pub type T_InspectorHostControl = T_InspectorWorkerShutdown;
crate::wire_choices!(N_22_T_InspectorWorkerReady_f_type, V0 => "ready");
crate::named_wire_record!(T_InspectorWorkerReady {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_22_T_InspectorWorkerReady_f_type,
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "port", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_port: WireNumber,
    #[serde(rename = "targetId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetId: WireText,
});
crate::wire_choices!(N_24_T_InspectorWorkerFailure_f_type, V0 => "failure");
crate::named_wire_record!(T_InspectorWorkerFailure {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_24_T_InspectorWorkerFailure_f_type,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_24_T_InspectorWorkerStopped_f_type, V0 => "stopped");
crate::named_wire_record!(T_InspectorWorkerStopped {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_24_T_InspectorWorkerStopped_f_type,
});
crate::tagged_wire_union!(T_InspectorWorkerControl, "type",
    V0(T_InspectorWorkerReady) => ["ready"],
    V1(T_InspectorWorkerFailure) => ["failure"],
    V2(T_InspectorWorkerStopped) => ["stopped"],
);
crate::named_wire_record!(T_InspectorClientBootstrap {
    #[serde(rename = "endpoint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endpoint: WireText,
    #[serde(rename = "protocol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_protocol: WireText,
    #[serde(rename = "maxQueuedRecords", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxQueuedRecords: WireNumber,
    #[serde(rename = "maxQueuedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxQueuedBytes: WireNumber,
    #[serde(rename = "maxRecordsPerFrame", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRecordsPerFrame: WireNumber,
    #[serde(rename = "maxFrameBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFrameBytes: WireNumber,
    #[serde(rename = "reconnectBaseMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reconnectBaseMs: WireNumber,
    #[serde(rename = "reconnectMaxMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reconnectMaxMs: WireNumber,
    #[serde(rename = "queryTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_queryTimeoutMs: WireNumber,
    #[serde(rename = "maxRuntimeObjectsPerSession", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRuntimeObjectsPerSession: WireNumber,
    #[serde(rename = "maxRuntimePropertiesPerResult", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRuntimePropertiesPerResult: WireNumber,
    #[serde(rename = "maxClientSourceBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxClientSourceBytes: WireNumber,
    #[serde(rename = "maxCordisNodes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCordisNodes: WireNumber,
});
