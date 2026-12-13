#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_NetworkStoreOptions {
    #[serde(rename = "maxRetainedRequests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRetainedRequests: WireNumber,
    #[serde(rename = "maxJournalBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxJournalBytes: WireNumber,
});
crate::wire_choices!(N_27_N_19_T_NetworkStoreEvent_V0_f_type, V0 => "request-started");
crate::named_wire_record!(N_19_T_NetworkStoreEvent_V0 {
    #[serde(rename = "requestKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestKey: WireText,
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "timestampMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timestampMs: WireNumber,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_NetworkStoreEvent_V0_f_type,
    #[serde(rename = "wallTimeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wallTimeMs: WireNumber,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "method", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_method: WireText,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: Vec<crate::wire_records::port_observation_c90cc8ed9e2c::T_InspectorHeader>,
    #[serde(rename = "hasBody", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasBody: bool,
});
crate::wire_choices!(N_27_N_19_T_NetworkStoreEvent_V1_f_type, V0 => "response-received");
crate::named_wire_record!(N_19_T_NetworkStoreEvent_V1 {
    #[serde(rename = "requestKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestKey: WireText,
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "timestampMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timestampMs: WireNumber,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_NetworkStoreEvent_V1_f_type,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: WireNumber,
    #[serde(rename = "statusText", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_statusText: WireText,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: Vec<crate::wire_records::port_observation_c90cc8ed9e2c::T_InspectorHeader>,
    #[serde(rename = "mimeType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mimeType: WireText,
});
crate::wire_choices!(N_27_N_19_T_NetworkStoreEvent_V2_f_type, V0 => "response-data");
crate::named_wire_record!(N_19_T_NetworkStoreEvent_V2 {
    #[serde(rename = "requestKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestKey: WireText,
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "timestampMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timestampMs: WireNumber,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_NetworkStoreEvent_V2_f_type,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
    #[serde(rename = "byteLength", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_byteLength: WireNumber,
});
crate::wire_choices!(N_27_N_19_T_NetworkStoreEvent_V3_f_type, V0 => "event-source-message");
crate::named_wire_record!(N_19_T_NetworkStoreEvent_V3 {
    #[serde(rename = "requestKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestKey: WireText,
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "timestampMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timestampMs: WireNumber,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_NetworkStoreEvent_V3_f_type,
    #[serde(rename = "eventName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_eventName: WireText,
    #[serde(rename = "eventId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_eventId: WireText,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
});
crate::wire_choices!(N_27_N_19_T_NetworkStoreEvent_V4_f_type, V0 => "request-finished");
crate::named_wire_record!(N_19_T_NetworkStoreEvent_V4 {
    #[serde(rename = "requestKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestKey: WireText,
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "timestampMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timestampMs: WireNumber,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_NetworkStoreEvent_V4_f_type,
    #[serde(rename = "encodedDataLength", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_encodedDataLength: WireNumber,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::wire_choices!(N_27_N_19_T_NetworkStoreEvent_V5_f_type, V0 => "request-failed");
crate::named_wire_record!(N_19_T_NetworkStoreEvent_V5 {
    #[serde(rename = "requestKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestKey: WireText,
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "timestampMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timestampMs: WireNumber,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_NetworkStoreEvent_V5_f_type,
    #[serde(rename = "errorText", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_errorText: WireText,
    #[serde(rename = "canceled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_canceled: bool,
});
crate::wire_choices!(N_27_N_19_T_NetworkStoreEvent_V6_f_type, V0 => "request-evicted");
crate::named_wire_record!(N_19_T_NetworkStoreEvent_V6 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_NetworkStoreEvent_V6_f_type,
    #[serde(rename = "requestKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestKey: WireText,
});
crate::tagged_wire_union!(T_NetworkStoreEvent, "type",
    V0(N_19_T_NetworkStoreEvent_V0) => ["request-started"],
    V1(N_19_T_NetworkStoreEvent_V1) => ["response-received"],
    V2(N_19_T_NetworkStoreEvent_V2) => ["response-data"],
    V3(N_19_T_NetworkStoreEvent_V3) => ["event-source-message"],
    V4(N_19_T_NetworkStoreEvent_V4) => ["request-finished"],
    V5(N_19_T_NetworkStoreEvent_V5) => ["request-failed"],
    V6(N_19_T_NetworkStoreEvent_V6) => ["request-evicted"],
);
