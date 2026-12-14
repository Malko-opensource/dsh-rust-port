#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_21_T_PersistedOwnerShare_f_accessMode, V0 => "open", V1 => "selected", V2 => "approval");
crate::named_wire_record!(T_PersistedOwnerShare {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionIds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionIds: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "sessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionId: MaybeMissing<WireText>,
    #[serde(rename = "sessionTitle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionTitle: WireText,
    #[serde(rename = "accessMode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accessMode: N_21_T_PersistedOwnerShare_f_accessMode,
    #[serde(rename = "relay", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_relay: WireText,
    #[serde(rename = "gatewayToken", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_gatewayToken: WireText,
    #[serde(rename = "allowedSubjectIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowedSubjectIds: Vec<WireText>,
    #[serde(rename = "access", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_access: MaybeMissing<crate::wire_records::port_owner_types_f1aee7e7757e::T_ShareAccessSummary>,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireText,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireText>,
    #[serde(rename = "allowsFork", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowsFork: MaybeMissing<bool>,
    #[serde(rename = "sessionMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionMode: MaybeMissing<crate::wire_records::port_fork_policy_5410ab17e338::T_ViewerSessionMode>,
    #[serde(rename = "viewerPlugins", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_viewerPlugins: MaybeMissing<Vec<crate::wire_records::port_share_api_types_47986477e47d::T_ViewerPluginPolicy>>,
    #[serde(rename = "viewerPluginAccess", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_viewerPluginAccess: MaybeMissing<crate::wire_records::port_share_api_types_47986477e47d::T_ViewerPluginAccess>,
});
crate::named_wire_record!(T_PendingRelayRemoval {
    #[serde(rename = "relay", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_relay: WireText,
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "gatewayToken", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_gatewayToken: WireText,
});
