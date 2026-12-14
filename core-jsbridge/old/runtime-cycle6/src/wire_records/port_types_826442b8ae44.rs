#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_TypertGatewayErrorCode, V0 => "gateway/ambiguous-endpoint", V1 => "gateway/arguments-invalid", V2 => "gateway/binding-invalid", V3 => "gateway/context-failed", V4 => "gateway/context-not-found", V5 => "gateway/context-unavailable", V6 => "gateway/definition-unavailable", V7 => "gateway/input-invalid", V8 => "gateway/interactions-forbidden", V9 => "gateway/invocation-unavailable", V10 => "gateway/lookup-failed", V11 => "gateway/lookup-not-found", V12 => "gateway/lookup-unavailable", V13 => "gateway/method-unavailable", V14 => "gateway/peer-disposed", V15 => "gateway/protocol", V16 => "gateway/provider-mismatch", V17 => "gateway/result-invalid", V18 => "gateway/service-unavailable", V19 => "gateway/signature-invalid", V20 => "gateway/uplink-overflow");
crate::named_wire_record!(T_PendingRemoteEventInfo {
    #[serde(rename = "event", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_event: WireText,
    #[serde(rename = "agentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentId: crate::brands::port_stream_protocol_045e98abffac::T_RemoteEventAgentId,
});
