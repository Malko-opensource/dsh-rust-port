#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_8_T_Config_f_websocketCompression, V0 => "none", V1 => "deflate");
crate::named_wire_record!(T_Config {
    #[serde(rename = "websocketHeartbeatIntervalMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_websocketHeartbeatIntervalMs: MaybeMissing<WireNumber>,
    #[serde(rename = "streamInboxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_streamInboxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "streamOutboxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_streamOutboxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "websocketCompression", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_websocketCompression: MaybeMissing<N_8_T_Config_f_websocketCompression>,
});
pub use crate::wire_records::port_remote_error_codes_7f6d9e68e90b::T_TypertGatewayFaultDetails as T_TypertGatewayFaultDetails;
pub use crate::wire_records::port_types_826442b8ae44::T_PendingRemoteEventInfo as T_PendingRemoteEventInfo;
pub use crate::wire_records::port_types_826442b8ae44::T_TypertGatewayErrorCode as T_TypertGatewayErrorCode;
pub use crate::wire_records::port_stream_protocol_045e98abffac::T_RemoteEventHostInfo as T_RemoteEventHostInfo;
