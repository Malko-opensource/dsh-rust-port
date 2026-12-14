#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_FrameRxId = crate::brands::port_types_ae49a6996bdd::T_FrameRxId;
pub type T_FrameConnectionId = crate::brands::port_types_ae49a6996bdd::T_FrameConnectionId;
crate::named_wire_record!(T_FrameForwardingViewport {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireNumber,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
    #[serde(rename = "deviceScaleFactor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deviceScaleFactor: WireNumber,
    #[serde(rename = "visible", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_visible: bool,
});
crate::named_wire_record!(T_FrameForwardingFrameMetadata {
    #[serde(rename = "rx", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rx: T_FrameRxId,
    #[serde(rename = "connectionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_connectionId: T_FrameConnectionId,
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "frameId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_frameId: WireNumber,
    #[serde(rename = "generation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_generation: WireNumber,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
});
crate::named_wire_record!(T_FrameForwardingCapabilities {
    #[serde(rename = "supported", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_supported: bool,
    #[serde(rename = "reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reason: MaybeMissing<WireText>,
});
crate::wire_choices!(T_FrameChannelCloseCause, V0 => "closed", V1 => "lost", V2 => "failed");
crate::wire_choices!(N_27_N_19_T_FrameChannelState_V0_f_state, V0 => "idle");
crate::named_wire_record!(N_19_T_FrameChannelState_V0 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_27_N_19_T_FrameChannelState_V0_f_state,
});
crate::wire_choices!(N_27_N_19_T_FrameChannelState_V1_f_state, V0 => "connected");
crate::named_wire_record!(N_19_T_FrameChannelState_V1 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_27_N_19_T_FrameChannelState_V1_f_state,
    #[serde(rename = "connectionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_connectionId: T_FrameConnectionId,
    #[serde(rename = "viewportVersion", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_viewportVersion: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_27_N_19_T_FrameChannelState_V2_f_state, V0 => "closed");
crate::named_wire_record!(N_19_T_FrameChannelState_V2 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_27_N_19_T_FrameChannelState_V2_f_state,
    #[serde(rename = "cause", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cause: T_FrameChannelCloseCause,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::tagged_wire_union!(T_FrameChannelState, "state",
    V0(N_19_T_FrameChannelState_V0) => ["idle"],
    V1(N_19_T_FrameChannelState_V1) => ["connected"],
    V2(N_19_T_FrameChannelState_V2) => ["closed"],
);
impl T_FrameChannelState {
    pub fn from_idle() -> Self { Self::V0(N_19_T_FrameChannelState_V0 { f_state: N_27_N_19_T_FrameChannelState_V0_f_state::V0 }) }
    pub fn from_connected(f_connectionId: T_FrameConnectionId, f_viewportVersion: MaybeMissing<WireNumber>) -> Self { Self::V1(N_19_T_FrameChannelState_V1 { f_state: N_27_N_19_T_FrameChannelState_V1_f_state::V0, f_connectionId, f_viewportVersion }) }
    pub fn from_closed(f_cause: T_FrameChannelCloseCause, f_reason: WireText) -> Self { Self::V2(N_19_T_FrameChannelState_V2 { f_state: N_27_N_19_T_FrameChannelState_V2_f_state::V0, f_cause, f_reason }) }
}
crate::wire_choices!(T_FrameFailureSource, V0 => "producer", V1 => "presentation");
crate::named_wire_record!(T_FrameChannelSnapshot {
    #[serde(rename = "rx", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rx: T_FrameRxId,
    #[serde(rename = "sequence", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sequence: WireNumber,
    #[serde(rename = "channel", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_channel: T_FrameChannelState,
});
crate::wire_choices!(N_30_N_22_T_FrameForwardingEvent_V0_f_kind, V0 => "snapshot");
crate::named_wire_record!(N_22_T_FrameForwardingEvent_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_FrameForwardingEvent_V0_f_kind,
    #[serde(rename = "channels", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_channels: Vec<T_FrameChannelSnapshot>,
});
crate::wire_choices!(N_30_N_22_T_FrameForwardingEvent_V1_f_kind, V0 => "state");
crate::named_wire_record!(N_22_T_FrameForwardingEvent_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_FrameForwardingEvent_V1_f_kind,
    #[serde(rename = "rx", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rx: T_FrameRxId,
    #[serde(rename = "sequence", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sequence: WireNumber,
    #[serde(rename = "channel", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_channel: T_FrameChannelState,
});
crate::wire_choices!(N_30_N_22_T_FrameForwardingEvent_V2_f_kind, V0 => "error");
crate::named_wire_record!(N_22_T_FrameForwardingEvent_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_FrameForwardingEvent_V2_f_kind,
    #[serde(rename = "rx", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rx: T_FrameRxId,
    #[serde(rename = "connectionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_connectionId: T_FrameConnectionId,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: T_FrameFailureSource,
    #[serde(rename = "requestId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestId: MaybeMissing<WireText>,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: WireText,
});
crate::tagged_wire_union!(T_FrameForwardingEvent, "kind",
    V0(N_22_T_FrameForwardingEvent_V0) => ["snapshot"],
    V1(N_22_T_FrameForwardingEvent_V1) => ["state"],
    V2(N_22_T_FrameForwardingEvent_V2) => ["error"],
);
impl T_FrameForwardingEvent {
    pub fn from_snapshot(f_channels: Vec<T_FrameChannelSnapshot>) -> Self { Self::V0(N_22_T_FrameForwardingEvent_V0 { f_kind: N_30_N_22_T_FrameForwardingEvent_V0_f_kind::V0, f_channels }) }
    pub fn from_error(f_rx: T_FrameRxId, f_connectionId: T_FrameConnectionId, f_source: T_FrameFailureSource, f_requestId: MaybeMissing<WireText>, f_error: WireText) -> Self { Self::V2(N_22_T_FrameForwardingEvent_V2 { f_kind: N_30_N_22_T_FrameForwardingEvent_V2_f_kind::V0, f_rx, f_connectionId, f_source, f_requestId, f_error }) }
}
