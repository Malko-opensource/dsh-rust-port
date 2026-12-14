#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_OwnerIdentityState, V0 => "verified", V1 => "expired", V2 => "unverified", V3 => "relay-unsupported");
crate::named_wire_record!(T_ClaimOutcome {
    #[serde(rename = "claimed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_claimed: WireNumber,
    #[serde(rename = "skipped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_skipped: WireNumber,
});
crate::named_wire_record!(T_OwnerIdentityStatus {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: T_OwnerIdentityState,
    #[serde(rename = "relay", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_relay: WireText,
    #[serde(rename = "displayName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_displayName: MaybeMissing<WireText>,
    #[serde(rename = "subjectId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_subjectId: MaybeMissing<WireText>,
    #[serde(rename = "avatarUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_avatarUrl: MaybeMissing<WireText>,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireText>,
    #[serde(rename = "renewed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_renewed: MaybeMissing<bool>,
    #[serde(rename = "claim", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_claim: MaybeMissing<T_ClaimOutcome>,
});
crate::named_wire_record!(T_ShareAccessSelection {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: WireText,
    #[serde(rename = "tenantId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tenantId: WireText,
    #[serde(rename = "subjectId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subjectId: WireText,
    #[serde(rename = "identityKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_identityKey: WireText,
});
crate::wire_choices!(N_13_T_ShareAccess_f_mode, V0 => "open", V1 => "selected");
crate::named_wire_record!(T_ShareAccess {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_13_T_ShareAccess_f_mode,
    #[serde(rename = "selected", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_selected: Vec<T_ShareAccessSelection>,
    #[serde(rename = "deploymentAllowedSubjectIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deploymentAllowedSubjectIds: Vec<WireText>,
    #[serde(rename = "shareAllowedSubjectIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareAllowedSubjectIds: Vec<WireText>,
    #[serde(rename = "broadenedByDeploymentSubjects", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_broadenedByDeploymentSubjects: bool,
    #[serde(rename = "identityKeyAcl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_identityKeyAcl: True,
});
crate::named_wire_record!(T_ShareCapabilityGroup {
    #[serde(rename = "plugin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin: WireText,
    #[serde(rename = "package", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_package: MaybeMissing<WireText>,
    #[serde(rename = "titles", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_titles: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "endpoints", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endpoints: Vec<WireText>,
    #[serde(rename = "descriptions", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_descriptions: MaybeMissing<crate::wire::WireMap<WireText>>,
});
crate::wire_choices!(T_ViewerPluginAccess, V0 => "all", V1 => "none", V2 => "custom");
crate::wire_choices!(N_20_T_ViewerPluginPolicy_f_mode, V0 => "all", V1 => "none", V2 => "selected");
crate::named_wire_record!(T_ViewerPluginPolicy {
    #[serde(rename = "plugin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin: WireText,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_20_T_ViewerPluginPolicy_f_mode,
    #[serde(rename = "endpoints", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_endpoints: MaybeMissing<Vec<WireText>>,
});
crate::wire_choices!(N_16_T_OwnerShareView_f_sessionMode, V0 => "view", V1 => "write");
crate::named_wire_record!(T_OwnerShareView {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "sessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionIds: Vec<WireText>,
    #[serde(rename = "sessionTitle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionTitle: WireText,
    #[serde(rename = "link", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_link: WireText,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireText,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireText>,
    #[serde(rename = "allowsFork", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowsFork: bool,
    #[serde(rename = "sessionMode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionMode: N_16_T_OwnerShareView_f_sessionMode,
    #[serde(rename = "viewerPluginAccess", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_viewerPluginAccess: MaybeMissing<T_ViewerPluginAccess>,
    #[serde(rename = "viewerPlugins", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerPlugins: Vec<T_ViewerPluginPolicy>,
    #[serde(rename = "online", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_online: bool,
    #[serde(rename = "reconnectStopped", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reconnectStopped: MaybeMissing<bool>,
    #[serde(rename = "access", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_access: MaybeMissing<T_ShareAccess>,
});
crate::named_wire_record!(T_OwnerShareList {
    #[serde(rename = "shares", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shares: Vec<T_OwnerShareView>,
});
crate::wire_choices!(N_20_T_CreateShareRequest_f_accessMode, V0 => "open", V1 => "selected");
crate::wire_choices!(N_20_T_CreateShareRequest_f_sessionMode, V0 => "view", V1 => "write");
crate::named_wire_record!(T_CreateShareRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "sessionTitle", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionTitle: MaybeMissing<WireText>,
    #[serde(rename = "accessMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_accessMode: MaybeMissing<N_20_T_CreateShareRequest_f_accessMode>,
    #[serde(rename = "ttlMinutes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ttlMinutes: MaybeMissing<WireNumber>,
    #[serde(rename = "allowedSubjectIds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowedSubjectIds: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "allowsFork", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowsFork: MaybeMissing<bool>,
    #[serde(rename = "sessionMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionMode: MaybeMissing<N_20_T_CreateShareRequest_f_sessionMode>,
});
crate::wire_choices!(N_14_T_CreatedShare_f_sessionMode, V0 => "view", V1 => "write");
crate::named_wire_record!(T_CreatedShare {
    #[serde(rename = "link", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_link: WireText,
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "sessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionIds: Vec<WireText>,
    #[serde(rename = "sessionMode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionMode: N_14_T_CreatedShare_f_sessionMode,
    #[serde(rename = "access", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_access: T_ShareAccess,
});
crate::named_wire_record!(T_AddShareSessionsRequest {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionIds: Vec<WireText>,
});
crate::named_wire_record!(T_ShareSessions {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionIds: Vec<WireText>,
});
crate::named_wire_record!(T_ReconnectShareRequest {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
});
crate::named_wire_record!(T_StopShareRequest {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
});
crate::wire_choices!(N_17_T_StopShareResult_f_relay, V0 => "unreachable");
crate::named_wire_record!(T_StopShareResult {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "relay", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_relay: MaybeMissing<N_17_T_StopShareResult_f_relay>,
});
crate::wire_choices!(N_31_T_UpdateSharePermissionsRequest_f_sessionMode, V0 => "view", V1 => "write");
crate::named_wire_record!(T_UpdateSharePermissionsRequest {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionMode: MaybeMissing<N_31_T_UpdateSharePermissionsRequest_f_sessionMode>,
    #[serde(rename = "allowsFork", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowsFork: MaybeMissing<bool>,
    #[serde(rename = "ttlMinutes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ttlMinutes: MaybeMissing<Nullable<WireNumber>>,
});
crate::wire_choices!(N_18_T_SharePermissions_f_sessionMode, V0 => "view", V1 => "write");
crate::named_wire_record!(T_SharePermissions {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sessionMode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionMode: N_18_T_SharePermissions_f_sessionMode,
    #[serde(rename = "allowsFork", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowsFork: bool,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SetShareCapabilitiesRequest {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "viewerPluginAccess", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_viewerPluginAccess: MaybeMissing<T_ViewerPluginAccess>,
    #[serde(rename = "viewerPlugins", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_viewerPlugins: MaybeMissing<Vec<T_ViewerPluginPolicy>>,
});
crate::named_wire_record!(T_ShareCapabilities {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "viewerPluginAccess", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerPluginAccess: T_ViewerPluginAccess,
    #[serde(rename = "viewerPlugins", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_viewerPlugins: Vec<T_ViewerPluginPolicy>,
});
crate::named_wire_record!(T_ShareCapabilityOffers {
    #[serde(rename = "capabilities", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_capabilities: Vec<T_ShareCapabilityGroup>,
});
crate::named_wire_record!(T_OwnerRelayState {
    #[serde(rename = "configured", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_configured: MaybeMissing<WireText>,
    #[serde(rename = "override", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_override: MaybeMissing<WireText>,
    #[serde(rename = "effective", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_effective: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SetRelayRequest {
    #[serde(rename = "relayUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_relayUrl: Nullable<WireText>,
});
crate::named_wire_record!(T_OwnerIdentityRequest {
    #[serde(rename = "relay", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_relay: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_RelayConnectivityView {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: bool,
    #[serde(rename = "httpReachable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_httpReachable: bool,
    #[serde(rename = "blocking", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_blocking: bool,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_TestPublishRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
});
crate::named_wire_record!(T_RelayPublishView {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: bool,
    #[serde(rename = "blocking", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_blocking: bool,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ShareAuditRequest {
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
});
crate::named_wire_record!(T_ShareAuditEntryView {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: WireText,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireText,
    #[serde(rename = "actor", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_actor: MaybeMissing<WireText>,
    #[serde(rename = "detail", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detail: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
});
crate::named_wire_record!(T_ShareAudit {
    #[serde(rename = "events", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_events: Vec<T_ShareAuditEntryView>,
});
