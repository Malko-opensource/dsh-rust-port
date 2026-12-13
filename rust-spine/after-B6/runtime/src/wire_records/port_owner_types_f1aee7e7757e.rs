#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_20_T_ShareAccessSummary_f_mode, V0 => "open", V1 => "selected", V2 => "approval");
crate::named_wire_record!(T_ShareAccessSummary {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_20_T_ShareAccessSummary_f_mode,
    #[serde(rename = "selected", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_selected: Vec<crate::wire_records::port_share_api_types_47986477e47d::T_ShareAccessSelection>,
    #[serde(rename = "deploymentAllowedSubjectIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deploymentAllowedSubjectIds: Vec<WireText>,
    #[serde(rename = "shareAllowedSubjectIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareAllowedSubjectIds: Vec<WireText>,
    #[serde(rename = "broadenedByDeploymentSubjects", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_broadenedByDeploymentSubjects: bool,
    #[serde(rename = "identityKeyAcl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_identityKeyAcl: True,
});
crate::wire_choices!(N_12_T_OwnerShare_f_accessMode, V0 => "open", V1 => "selected");
crate::named_wire_record!(T_OwnerShare {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionIds: Vec<WireText>,
    #[serde(rename = "sessionTitle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionTitle: WireText,
    #[serde(rename = "accessMode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accessMode: N_12_T_OwnerShare_f_accessMode,
    #[serde(rename = "link", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_link: WireText,
    #[serde(rename = "relay", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_relay: WireText,
    #[serde(rename = "gatewayToken", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_gatewayToken: WireText,
    #[serde(rename = "allowedSubjectIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowedSubjectIds: Vec<WireText>,
    #[serde(rename = "access", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_access: MaybeMissing<T_ShareAccessSummary>,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireText,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireText>,
    #[serde(rename = "allowsFork", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowsFork: bool,
    #[serde(rename = "sessionMode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionMode: crate::wire_records::port_fork_policy_5410ab17e338::T_ViewerSessionMode,
    #[serde(rename = "viewerPlugins", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_viewerPlugins: MaybeMissing<Vec<crate::wire_records::port_share_api_types_47986477e47d::T_ViewerPluginPolicy>>,
    #[serde(rename = "viewerPluginAccess", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_viewerPluginAccess: MaybeMissing<crate::wire_records::port_share_api_types_47986477e47d::T_ViewerPluginAccess>,
    #[serde(rename = "reconnectStopped", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reconnectStopped: MaybeMissing<bool>,
    #[serde(rename = "online", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_online: bool,
});
