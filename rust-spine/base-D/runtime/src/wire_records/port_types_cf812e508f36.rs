#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_CordisDynamicPluginId = crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginId;
pub type T_CordisDynamicPackageId = crate::brands::port_types_cf812e508f36::T_CordisDynamicPackageId;
pub type T_CordisDynamicPluginRunId = crate::brands::port_types_cf812e508f36::T_CordisDynamicPluginRunId;
pub type T_ApprovalRequestId = crate::brands::port_types_cf812e508f36::T_ApprovalRequestId;
pub type T_CordisInspectRequestId = crate::brands::port_types_cf812e508f36::T_CordisInspectRequestId;
crate::wire_choices!(T_CordisInspectPlatform, V0 => "host", V1 => "client");
crate::named_wire_record!(T_CordisInspectMethodManifest {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "inputSchema", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inputSchema: crate::wire_records::port_index_a7bd09005718::T_JsonValue,
    #[serde(rename = "outputSchema", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outputSchema: crate::wire_records::port_index_a7bd09005718::T_JsonValue,
});
crate::named_wire_record!(T_CordisInspectProviderManifest {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "methods", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_methods: Vec<T_CordisInspectMethodManifest>,
});
crate::named_wire_record!(T_CordisInspectProviderView {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "methods", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_methods: Vec<T_CordisInspectMethodManifest>,
    #[serde(rename = "platform", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_platform: T_CordisInspectPlatform,
});
crate::named_wire_record!(T_CordisInspectQueryRequest {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: T_CordisInspectRequestId,
    #[serde(rename = "agentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "method", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_method: WireText,
    #[serde(rename = "input", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_input: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
});
crate::named_wire_record!(N_30_T_CordisInspectQueryResolution_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: crate::wire_records::port_index_a7bd09005718::T_JsonValue,
});
crate::wire_choices!(N_38_N_30_T_CordisInspectQueryResolution_V1_f_reason, V0 => "provider-missing", V1 => "method-missing", V2 => "invalid-input", V3 => "provider-error", V4 => "cancelled");
crate::named_wire_record!(N_30_T_CordisInspectQueryResolution_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_38_N_30_T_CordisInspectQueryResolution_V1_f_reason,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_CordisInspectQueryResolution, "ok", bool;
    V0(N_30_T_CordisInspectQueryResolution_V0) => [true],
    V1(N_30_T_CordisInspectQueryResolution_V1) => [false],
);
impl T_CordisInspectQueryResolution {
    pub fn from_true(f_data: crate::wire_records::port_index_a7bd09005718::T_JsonValue) -> Self { Self::V0(N_30_T_CordisInspectQueryResolution_V0 { f_ok: crate::wire::LiteralBool::<true>, f_data }) }
    pub fn from_false(f_reason: N_38_N_30_T_CordisInspectQueryResolution_V1_f_reason, f_message: WireText) -> Self { Self::V1(N_30_T_CordisInspectQueryResolution_V1 { f_ok: crate::wire::LiteralBool::<false>, f_reason, f_message }) }
}
crate::named_wire_record!(T_CordisInspectQueryResolved {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: T_CordisInspectRequestId,
});
crate::named_wire_record!(T_CordisInspectResolveAck {
    #[serde(rename = "accepted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accepted: bool,
});
crate::wire_choices!(T_CordisDynamicRunMode, V0 => "run", V1 => "update");
crate::wire_choices!(T_RequestRunOutcome, V0 => "approved", V1 => "completed", V2 => "rejected", V3 => "cancelled", V4 => "failed");
crate::named_wire_record!(T_CordisErrorDetails {
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "stack", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stack: MaybeMissing<WireText>,
});
crate::wire_choices!(T_CordisRunStatus, V0 => "awaiting-approval", V1 => "starting-host", V2 => "client-pending", V3 => "running", V4 => "waiting", V5 => "rejected", V6 => "failed", V7 => "cancelled", V8 => "stopped");
crate::wire_choices!(N_17_T_CordisHalfState_f_status, V0 => "absent", V1 => "pending", V2 => "stopped", V3 => "running", V4 => "waiting", V5 => "failed");
crate::named_wire_record!(T_CordisHalfState {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_17_T_CordisHalfState_f_status,
    #[serde(rename = "waitingFor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_waitingFor: Vec<WireText>,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<WireText>,
});
crate::wire_choices!(N_21_T_CordisRunDiagnostic_f_phase, V0 => "approval", V1 => "host-load", V2 => "host-apply", V3 => "client-load", V4 => "client-apply", V5 => "client-render");
crate::named_wire_record!(T_CordisRunDiagnostic {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_21_T_CordisRunDiagnostic_f_phase,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "stack", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stack: MaybeMissing<WireText>,
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: T_CordisDynamicPackageId,
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: T_CordisDynamicPluginRunId,
});
crate::named_wire_record!(T_DynamicCordisRunAttempt {
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: T_CordisDynamicPluginRunId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: T_CordisDynamicPackageId,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: T_CordisDynamicRunMode,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: T_CordisRunStatus,
    #[serde(rename = "approvalRequestId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_approvalRequestId: MaybeMissing<T_ApprovalRequestId>,
    #[serde(rename = "requiresApproval", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requiresApproval: MaybeMissing<bool>,
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: T_CordisHalfState,
    #[serde(rename = "client", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_client: T_CordisHalfState,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<T_CordisRunDiagnostic>,
});
crate::named_wire_record!(T_DynamicCordisPackage {
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: T_CordisDynamicPackageId,
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: T_CordisDynamicPluginRunId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(T_DynamicCordisRunRequest {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: T_ApprovalRequestId,
    #[serde(rename = "agentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: T_CordisDynamicPackageId,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: T_CordisDynamicRunMode,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "purpose", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_purpose: WireText,
    #[serde(rename = "requiresApproval", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requiresApproval: bool,
});
crate::named_wire_record!(T_DynamicCordisRequestResolved {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: T_ApprovalRequestId,
    #[serde(rename = "outcome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcome: T_RequestRunOutcome,
});
crate::named_wire_record!(T_DynamicCordisRetracted {
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: T_CordisDynamicPackageId,
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: T_CordisDynamicPluginRunId,
});
crate::named_wire_record!(T_DynamicCordisInventoryPackage {
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: T_CordisDynamicPackageId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "purpose", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_purpose: WireText,
    #[serde(rename = "hasHostHalf", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasHostHalf: bool,
    #[serde(rename = "hasClientHalf", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasClientHalf: bool,
});
crate::named_wire_record!(N_27_T_DynamicCordisInventoryRow_f_activeRun {
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: T_CordisDynamicPluginRunId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: T_CordisDynamicPackageId,
});
crate::named_wire_record!(T_DynamicCordisInventoryRow {
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: T_CordisDynamicPluginId,
    #[serde(rename = "agentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "packages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packages: Vec<T_DynamicCordisInventoryPackage>,
    #[serde(rename = "currentPackageId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_currentPackageId: MaybeMissing<T_CordisDynamicPackageId>,
    #[serde(rename = "nextPackageId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nextPackageId: MaybeMissing<T_CordisDynamicPackageId>,
    #[serde(rename = "activeRun", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_activeRun: MaybeMissing<N_27_T_DynamicCordisInventoryRow_f_activeRun>,
    #[serde(rename = "latestRun", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_latestRun: MaybeMissing<T_DynamicCordisRunAttempt>,
});
crate::named_wire_record!(N_30_T_DynamicCordisUndefineReceipt_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "wasRunning", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wasRunning: bool,
});
crate::wire_choices!(N_38_N_30_T_DynamicCordisUndefineReceipt_V1_f_reason, V0 => "plugin-missing");
crate::named_wire_record!(N_30_T_DynamicCordisUndefineReceipt_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_38_N_30_T_DynamicCordisUndefineReceipt_V1_f_reason,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_DynamicCordisUndefineReceipt, "ok", bool;
    V0(N_30_T_DynamicCordisUndefineReceipt_V0) => [true],
    V1(N_30_T_DynamicCordisUndefineReceipt_V1) => [false],
);
impl T_DynamicCordisUndefineReceipt {
    pub fn from_true(f_wasRunning: bool) -> Self { Self::V0(N_30_T_DynamicCordisUndefineReceipt_V0 { f_ok: crate::wire::LiteralBool::<true>, f_wasRunning }) }
    pub fn from_false(f_reason: N_38_N_30_T_DynamicCordisUndefineReceipt_V1_f_reason, f_message: WireText) -> Self { Self::V1(N_30_T_DynamicCordisUndefineReceipt_V1 { f_ok: crate::wire::LiteralBool::<false>, f_reason, f_message }) }
}
crate::named_wire_record!(T_DynamicCordisRenderFailure {
    #[serde(rename = "slot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_slot: WireText,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "stack", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stack: MaybeMissing<WireText>,
    #[serde(rename = "abdicated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_abdicated: bool,
});
crate::wire_choices!(N_34_N_26_T_DynamicCordisRunResponse_V0_f_status, V0 => "awaiting-approval", V1 => "starting", V2 => "running");
crate::named_wire_record!(N_26_T_DynamicCordisRunResponse_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_34_N_26_T_DynamicCordisRunResponse_V0_f_status,
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: T_CordisDynamicPackageId,
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: T_CordisDynamicPluginRunId,
    #[serde(rename = "waitingFor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_waitingFor: Vec<WireText>,
    #[serde(rename = "clientWaitingFor", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_clientWaitingFor: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "currentPackageId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_currentPackageId: MaybeMissing<T_CordisDynamicPackageId>,
    #[serde(rename = "nextPackageId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nextPackageId: MaybeMissing<T_CordisDynamicPackageId>,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: T_CordisDynamicRunMode,
});
crate::wire_choices!(N_34_N_26_T_DynamicCordisRunResponse_V1_f_reason, V0 => "plugin-missing", V1 => "package-missing", V2 => "invalid-mode", V3 => "transition-in-flight", V4 => "host-half-failed", V5 => "client-half-failed", V6 => "rejected", V7 => "cancelled", V8 => "not-running");
crate::named_wire_record!(N_26_T_DynamicCordisRunResponse_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_34_N_26_T_DynamicCordisRunResponse_V1_f_reason,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "stack", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stack: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_DynamicCordisRunResponse, "ok", bool;
    V0(N_26_T_DynamicCordisRunResponse_V0) => [true],
    V1(N_26_T_DynamicCordisRunResponse_V1) => [false],
);
impl T_DynamicCordisRunResponse {
    pub fn from_true(f_status: N_34_N_26_T_DynamicCordisRunResponse_V0_f_status, f_pluginId: T_CordisDynamicPluginId, f_packageId: T_CordisDynamicPackageId, f_pluginRunId: T_CordisDynamicPluginRunId, f_waitingFor: Vec<WireText>, f_clientWaitingFor: MaybeMissing<Vec<WireText>>, f_currentPackageId: MaybeMissing<T_CordisDynamicPackageId>, f_nextPackageId: MaybeMissing<T_CordisDynamicPackageId>, f_mode: T_CordisDynamicRunMode) -> Self { Self::V0(N_26_T_DynamicCordisRunResponse_V0 { f_ok: crate::wire::LiteralBool::<true>, f_status, f_pluginId, f_packageId, f_pluginRunId, f_waitingFor, f_clientWaitingFor, f_currentPackageId, f_nextPackageId, f_mode }) }
    pub fn from_false(f_reason: N_34_N_26_T_DynamicCordisRunResponse_V1_f_reason, f_message: WireText, f_stack: MaybeMissing<WireText>) -> Self { Self::V1(N_26_T_DynamicCordisRunResponse_V1 { f_ok: crate::wire::LiteralBool::<false>, f_reason, f_message, f_stack }) }
}
crate::named_wire_record!(N_27_T_DynamicCordisStopResponse_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
});
crate::wire_choices!(N_35_N_27_T_DynamicCordisStopResponse_V1_f_reason, V0 => "plugin-missing", V1 => "not-running");
crate::named_wire_record!(N_27_T_DynamicCordisStopResponse_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_35_N_27_T_DynamicCordisStopResponse_V1_f_reason,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_DynamicCordisStopResponse, "ok", bool;
    V0(N_27_T_DynamicCordisStopResponse_V0) => [true],
    V1(N_27_T_DynamicCordisStopResponse_V1) => [false],
);
impl T_DynamicCordisStopResponse {
    pub fn from_true() -> Self { Self::V0(N_27_T_DynamicCordisStopResponse_V0 { f_ok: crate::wire::LiteralBool::<true> }) }
    pub fn from_false(f_reason: N_35_N_27_T_DynamicCordisStopResponse_V1_f_reason, f_message: WireText) -> Self { Self::V1(N_27_T_DynamicCordisStopResponse_V1 { f_ok: crate::wire::LiteralBool::<false>, f_reason, f_message }) }
}
crate::named_wire_record!(N_29_T_DynamicCordisHostHalfResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: T_CordisDynamicPackageId,
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: T_CordisDynamicPluginRunId,
    #[serde(rename = "waitingFor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_waitingFor: Vec<WireText>,
    #[serde(rename = "startedHere", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startedHere: bool,
});
crate::named_wire_record!(N_29_T_DynamicCordisHostHalfResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "stack", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stack: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_DynamicCordisHostHalfResult, "ok", bool;
    V0(N_29_T_DynamicCordisHostHalfResult_V0) => [true],
    V1(N_29_T_DynamicCordisHostHalfResult_V1) => [false],
);
impl T_DynamicCordisHostHalfResult {
    pub fn from_true(f_pluginId: T_CordisDynamicPluginId, f_packageId: T_CordisDynamicPackageId, f_pluginRunId: T_CordisDynamicPluginRunId, f_waitingFor: Vec<WireText>, f_startedHere: bool) -> Self { Self::V0(N_29_T_DynamicCordisHostHalfResult_V0 { f_ok: crate::wire::LiteralBool::<true>, f_pluginId, f_packageId, f_pluginRunId, f_waitingFor, f_startedHere }) }
}
crate::named_wire_record!(T_DynamicCordisClientSource {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "pluginId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginId: T_CordisDynamicPluginId,
    #[serde(rename = "packageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageId: T_CordisDynamicPackageId,
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: T_CordisDynamicPluginRunId,
});
crate::named_wire_record!(N_28_T_DynamicCordisRunResolution_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "pluginRunId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pluginRunId: T_CordisDynamicPluginRunId,
    #[serde(rename = "waitingFor", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_waitingFor: MaybeMissing<Vec<WireText>>,
});
crate::wire_choices!(N_36_N_28_T_DynamicCordisRunResolution_V1_f_reason, V0 => "rejected", V1 => "host-half-failed", V2 => "client-half-failed");
crate::named_wire_record!(N_28_T_DynamicCordisRunResolution_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_36_N_28_T_DynamicCordisRunResolution_V1_f_reason,
    #[serde(rename = "pluginRunId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pluginRunId: MaybeMissing<T_CordisDynamicPluginRunId>,
    #[serde(rename = "startedHere", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_startedHere: MaybeMissing<bool>,
    #[serde(rename = "message", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_message: MaybeMissing<WireText>,
    #[serde(rename = "stack", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stack: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_DynamicCordisRunResolution, "ok", bool;
    V0(N_28_T_DynamicCordisRunResolution_V0) => [true],
    V1(N_28_T_DynamicCordisRunResolution_V1) => [false],
);
impl T_DynamicCordisRunResolution {
    pub fn from_true(f_pluginRunId: T_CordisDynamicPluginRunId, f_waitingFor: MaybeMissing<Vec<WireText>>) -> Self { Self::V0(N_28_T_DynamicCordisRunResolution_V0 { f_ok: crate::wire::LiteralBool::<true>, f_pluginRunId, f_waitingFor }) }
    pub fn from_false(f_reason: N_36_N_28_T_DynamicCordisRunResolution_V1_f_reason, f_pluginRunId: MaybeMissing<T_CordisDynamicPluginRunId>, f_startedHere: MaybeMissing<bool>, f_message: MaybeMissing<WireText>, f_stack: MaybeMissing<WireText>) -> Self { Self::V1(N_28_T_DynamicCordisRunResolution_V1 { f_ok: crate::wire::LiteralBool::<false>, f_reason, f_pluginRunId, f_startedHere, f_message, f_stack }) }
}
crate::named_wire_record!(T_DynamicCordisResolveAck {
    #[serde(rename = "accepted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accepted: bool,
});
crate::named_wire_record!(N_27_T_DynamicCordisInvokeResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: crate::wire_records::port_index_a7bd09005718::T_JsonValue,
});
crate::wire_choices!(N_35_N_27_T_DynamicCordisInvokeResult_V1_f_code, V0 => "plugin-not-running", V1 => "stale-run", V2 => "method-not-found", V3 => "handler-error");
crate::named_wire_record!(N_27_T_DynamicCordisInvokeResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_35_N_27_T_DynamicCordisInvokeResult_V1_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "stack", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stack: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_DynamicCordisInvokeResult, "ok", bool;
    V0(N_27_T_DynamicCordisInvokeResult_V0) => [true],
    V1(N_27_T_DynamicCordisInvokeResult_V1) => [false],
);
impl T_DynamicCordisInvokeResult {
    pub fn from_true(f_value: crate::wire_records::port_index_a7bd09005718::T_JsonValue) -> Self { Self::V0(N_27_T_DynamicCordisInvokeResult_V0 { f_ok: crate::wire::LiteralBool::<true>, f_value }) }
}
