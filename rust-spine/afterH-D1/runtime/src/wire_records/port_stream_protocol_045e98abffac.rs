#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_RemoteEventClientId = crate::brands::port_stream_protocol_045e98abffac::T_RemoteEventClientId;
pub type T_RemoteEventId = crate::brands::port_stream_protocol_045e98abffac::T_RemoteEventId;
crate::named_wire_record!(T_RemoteEventHostInfo {
    #[serde(rename = "home", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_home: WireText,
});
crate::wire_choices!(N_23_T_RemoteEventReadyFrame_f_type, V0 => "ready");
crate::named_wire_record!(T_RemoteEventReadyFrame {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_23_T_RemoteEventReadyFrame_f_type,
    #[serde(rename = "clientId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clientId: T_RemoteEventClientId,
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: T_RemoteEventHostInfo,
});
pub type T_RemoteEventAgentId = crate::brands::port_stream_protocol_045e98abffac::T_RemoteEventAgentId;
crate::wire_choices!(N_30_T_RemoteEventCancellationFrame_f_type, V0 => "cancel");
crate::named_wire_record!(T_RemoteEventCancellationFrame {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_30_T_RemoteEventCancellationFrame_f_type,
    #[serde(rename = "eventId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_eventId: T_RemoteEventId,
});
