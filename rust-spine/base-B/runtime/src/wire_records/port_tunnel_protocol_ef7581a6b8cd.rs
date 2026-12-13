#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_TunnelRequestToken = crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRequestToken;
pub type T_TunnelRegistrationToken = crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken;
pub type T_LiveshareCapability = crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareCapability;
pub type T_LiveshareOwnerPlatform = crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareOwnerPlatform;
crate::wire_choices!(N_18_T_SharePermissions_f_accessMode, V0 => "open", V1 => "selected");
crate::wire_choices!(N_18_T_SharePermissions_f_sessionMode, V0 => "view", V1 => "write");
crate::named_wire_record!(T_SharePermissions {
    #[serde(rename = "accessMode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accessMode: N_18_T_SharePermissions_f_accessMode,
    #[serde(rename = "allowedSubjectIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowedSubjectIds: Vec<WireText>,
    #[serde(rename = "sessionMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionMode: MaybeMissing<N_18_T_SharePermissions_f_sessionMode>,
    #[serde(rename = "allowsFork", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowsFork: MaybeMissing<bool>,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireText>,
});
crate::wire_choices!(N_17_T_ShareConnection_f_mode, V0 => "relay", V1 => "direct");
crate::named_wire_record!(T_ShareConnection {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_17_T_ShareConnection_f_mode,
});
crate::named_wire_record!(T_ShareRpcActor {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: WireText,
    #[serde(rename = "tenantId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tenantId: WireText,
    #[serde(rename = "subjectId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subjectId: WireText,
    #[serde(rename = "displayName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_displayName: MaybeMissing<WireText>,
    #[serde(rename = "credential", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_credential: MaybeMissing<WireText>,
});
crate::wire_choices!(N_21_T_ShareRpcCancelFrame_f_type, V0 => "share-rpc-cancel");
crate::named_wire_record!(T_ShareRpcCancelFrame {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_21_T_ShareRpcCancelFrame_f_type,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireNumber,
});
