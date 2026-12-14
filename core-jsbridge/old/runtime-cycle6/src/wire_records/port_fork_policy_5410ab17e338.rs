#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ViewerSessionMode, V0 => "view", V1 => "write");
crate::named_wire_record!(T_ForkViewer {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: WireText,
    #[serde(rename = "tenantId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tenantId: WireText,
    #[serde(rename = "subjectId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subjectId: WireText,
});
crate::named_wire_record!(T_ForkShareState {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionIds: Vec<WireText>,
    #[serde(rename = "allowsFork", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowsFork: bool,
    #[serde(rename = "viewerAdmitted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerAdmitted: bool,
    #[serde(rename = "sessionMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionMode: MaybeMissing<T_ViewerSessionMode>,
    #[serde(rename = "stopped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stopped: bool,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireText>,
    #[serde(rename = "viewerPlugins", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_viewerPlugins: MaybeMissing<Vec<crate::wire_records::port_share_api_types_47986477e47d::T_ViewerPluginPolicy>>,
    #[serde(rename = "viewerPluginAccess", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_viewerPluginAccess: MaybeMissing<crate::wire_records::port_share_api_types_47986477e47d::T_ViewerPluginAccess>,
});
crate::named_wire_record!(T_ForkRequest {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sourceSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceSessionId: WireText,
    #[serde(rename = "atSeq", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_atSeq: MaybeMissing<WireNumber>,
    #[serde(rename = "requestKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestKey: WireText,
});
crate::named_wire_record!(T_ForkCeiling {
    #[serde(rename = "readOnly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readOnly: True,
    #[serde(rename = "allowedTools", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowedTools: Vec<WireText>,
    #[serde(rename = "deniedCapabilities", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deniedCapabilities: Vec<WireText>,
});
crate::wire_choices!(T_ForkRefusal, V0 => "share-not-found", V1 => "share-stopped", V2 => "share-expired", V3 => "fork-not-permitted", V4 => "viewer-not-authorized", V5 => "source-session-mismatch");
crate::named_wire_record!(N_14_T_ForkDecision_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "boundary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_boundary: WireNumber,
    #[serde(rename = "ceiling", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ceiling: T_ForkCeiling,
    #[serde(rename = "requestKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestKey: WireText,
});
crate::named_wire_record!(N_14_T_ForkDecision_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: T_ForkRefusal,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_ForkDecision, "ok", bool;
    V0(N_14_T_ForkDecision_V0) => [true],
    V1(N_14_T_ForkDecision_V1) => [false],
);
impl T_ForkDecision {
    pub fn from_true(f_boundary: WireNumber, f_ceiling: T_ForkCeiling, f_requestKey: WireText) -> Self { Self::V0(N_14_T_ForkDecision_V0 { f_ok: crate::wire::LiteralBool::<true>, f_boundary, f_ceiling, f_requestKey }) }
    pub fn from_false(f_code: T_ForkRefusal, f_message: WireText) -> Self { Self::V1(N_14_T_ForkDecision_V1 { f_ok: crate::wire::LiteralBool::<false>, f_code, f_message }) }
}
