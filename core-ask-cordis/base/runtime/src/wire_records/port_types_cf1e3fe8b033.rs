#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ReadOnlyReason, V0 => "management-required", V1 => "unaddressable");
crate::named_wire_record!(T_IncompatiblePlugin {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "runtimeVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runtimeVersion: WireText,
    #[serde(rename = "requirements", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requirements: crate::wire::WireMap<WireText>,
});
crate::wire_choices!(N_17_T_ManagementError_f_code, V0 => "management-required", V1 => "unaddressable", V2 => "unknown-plugin", V3 => "invalid-spec", V4 => "already-installed", V5 => "ambiguous-install", V6 => "not-bundle", V7 => "not-removable", V8 => "stop-profile", V9 => "bundle-in-use", V10 => "stale-approval", V11 => "incompatible-version", V12 => "unsupported-platform", V13 => "unexpected-package", V14 => "operation-error");
crate::named_wire_record!(T_ManagementError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_17_T_ManagementError_f_code,
    #[serde(rename = "diagnostic", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_diagnostic: MaybeMissing<WireText>,
    #[serde(rename = "incompatible", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_incompatible: MaybeMissing<Vec<T_IncompatiblePlugin>>,
    #[serde(rename = "platforms", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_platforms: MaybeMissing<Vec<WireText>>,
});
crate::wire_choices!(T_RestartReason, V0 => "no-hmr", V1 => "package-moved", V2 => "host-module", V3 => "unmanaged-plugin", V4 => "module-comparison");
pub type T_Registry = Nullable<WireText>;
crate::named_wire_record!(T_PluginRegistries {
    #[serde(rename = "registry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_registry: T_Registry,
    #[serde(rename = "fallbackRegistries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fallbackRegistries: Vec<WireText>,
    #[serde(rename = "resolved", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_resolved: Nullable<WireText>,
});
crate::wire_choices!(T_PluginInstallFailureKind, V0 => "pnpm-missing", V1 => "timeout", V2 => "not-found", V3 => "no-matching-version", V4 => "network", V5 => "disk-full", V6 => "permission", V7 => "build-blocked", V8 => "integrity", V9 => "unknown");
crate::wire_choices!(N_15_T_PackageResult_f_unmet, V0 => "unexpected-package", V1 => "not-bundle");
crate::named_wire_record!(T_PackageResult {
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: WireNumber,
    #[serde(rename = "output", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_output: WireText,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "logPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_logPath: WireText,
    #[serde(rename = "kind", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_kind: MaybeMissing<T_PluginInstallFailureKind>,
    #[serde(rename = "timedOut", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timedOut: MaybeMissing<bool>,
    #[serde(rename = "incompatible", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_incompatible: MaybeMissing<Vec<T_IncompatiblePlugin>>,
    #[serde(rename = "unmet", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_unmet: MaybeMissing<N_15_T_PackageResult_f_unmet>,
});
crate::wire_choices!(N_14_T_ChangeResult_f_application, V0 => "applied", V1 => "restart-required", V2 => "overridden", V3 => "failed", V4 => "cancelled");
crate::wire_choices!(N_14_T_ChangeResult_f_stage, V0 => "install", V1 => "enable", V2 => "remove");
crate::wire_choices!(N_14_T_ChangeResult_f_failedAt, V0 => "registry", V1 => "spec-host");
crate::named_wire_record!(T_ChangeResult {
    #[serde(rename = "changed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_changed: bool,
    #[serde(rename = "application", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_application: N_14_T_ChangeResult_f_application,
    #[serde(rename = "restartReason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_restartReason: MaybeMissing<T_RestartReason>,
    #[serde(rename = "stage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stage: N_14_T_ChangeResult_f_stage,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: WireText,
    #[serde(rename = "enabled", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enabled: MaybeMissing<bool>,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<T_ManagementError>,
    #[serde(rename = "warnings", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_warnings: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "packageResult", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_packageResult: MaybeMissing<T_PackageResult>,
    #[serde(rename = "bundle", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bundle: MaybeMissing<WireText>,
    #[serde(rename = "version", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_version: MaybeMissing<WireText>,
    #[serde(rename = "pendingBuilds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pendingBuilds: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "approvedBuilds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_approvedBuilds: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "registries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_registries: MaybeMissing<Vec<T_Registry>>,
    #[serde(rename = "failedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failedAt: MaybeMissing<N_14_T_ChangeResult_f_failedAt>,
});
pub type T_PluginInstallRequestId = crate::brands::port_types_cf1e3fe8b033::T_PluginInstallRequestId;
crate::named_wire_record!(N_22_T_InstallBundleOptions_f_expected {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
});
crate::named_wire_record!(T_InstallBundleOptions {
    #[serde(rename = "enabled", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enabled: MaybeMissing<bool>,
    #[serde(rename = "saveExact", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_saveExact: MaybeMissing<bool>,
    #[serde(rename = "requestId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestId: MaybeMissing<T_PluginInstallRequestId>,
    #[serde(rename = "approvedBuilds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_approvedBuilds: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "registry", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_registry: MaybeMissing<T_Registry>,
    #[serde(rename = "expected", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expected: MaybeMissing<N_22_T_InstallBundleOptions_f_expected>,
});
crate::named_wire_record!(T_InspectOptions {
    #[serde(rename = "registry", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_registry: MaybeMissing<T_Registry>,
});
crate::wire_choices!(T_InstallSpecKind, V0 => "registry", V1 => "path", V2 => "git", V3 => "tarball");
crate::wire_choices!(T_PluginInspectProblem, V0 => "invalid-spec", V1 => "already-installed", V2 => "not-found", V3 => "not-a-package", V4 => "not-a-bundle", V5 => "network", V6 => "unknown");
crate::wire_choices!(N_30_N_22_T_PluginSpecInspection_V0_f_status, V0 => "accepted");
crate::named_wire_record!(N_22_T_PluginSpecInspection_V0 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_30_N_22_T_PluginSpecInspection_V0_f_status,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: T_InstallSpecKind,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "version", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_version: MaybeMissing<WireText>,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "bundle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bundle: Nullable<bool>,
    #[serde(rename = "registry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_registry: T_Registry,
    #[serde(rename = "host", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_host: MaybeMissing<WireText>,
});
crate::wire_choices!(N_30_N_22_T_PluginSpecInspection_V1_f_status, V0 => "refused");
crate::named_wire_record!(N_22_T_PluginSpecInspection_V1 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_30_N_22_T_PluginSpecInspection_V1_f_status,
    #[serde(rename = "problem", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_problem: T_PluginInspectProblem,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
    #[serde(rename = "registries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_registries: MaybeMissing<Vec<T_Registry>>,
});
crate::tagged_wire_union!(T_PluginSpecInspection, "status",
    V0(N_22_T_PluginSpecInspection_V0) => ["accepted"],
    V1(N_22_T_PluginSpecInspection_V1) => ["refused"],
);
impl T_PluginSpecInspection {
    pub fn from_accepted(f_kind: T_InstallSpecKind, f_name: MaybeMissing<WireText>, f_version: MaybeMissing<WireText>, f_description: MaybeMissing<WireText>, f_bundle: Nullable<bool>, f_registry: T_Registry, f_host: MaybeMissing<WireText>) -> Self { Self::V0(N_22_T_PluginSpecInspection_V0 { f_status: N_30_N_22_T_PluginSpecInspection_V0_f_status::V0, f_kind, f_name, f_version, f_description, f_bundle, f_registry, f_host }) }
    pub fn from_refused(f_problem: T_PluginInspectProblem, f_reason: WireText, f_registries: MaybeMissing<Vec<T_Registry>>) -> Self { Self::V1(N_22_T_PluginSpecInspection_V1 { f_status: N_30_N_22_T_PluginSpecInspection_V1_f_status::V0, f_problem, f_reason, f_registries }) }
}
crate::wire_choices!(N_17_T_RegistryAttempt_f_problem, V0 => "not-found", V1 => "network", V2 => "unknown");
crate::named_wire_record!(T_RegistryAttempt {
    #[serde(rename = "registry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_registry: T_Registry,
    #[serde(rename = "problem", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_problem: MaybeMissing<N_17_T_RegistryAttempt_f_problem>,
    #[serde(rename = "reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reason: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_PluginVersion {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "publishedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_publishedAt: MaybeMissing<WireText>,
    #[serde(rename = "tags", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tags: Vec<WireText>,
    #[serde(rename = "prerelease", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prerelease: bool,
    #[serde(rename = "deprecated", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deprecated: MaybeMissing<WireText>,
    #[serde(rename = "bundle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bundle: bool,
    #[serde(rename = "incompatible", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_incompatible: MaybeMissing<T_IncompatiblePlugin>,
});
crate::wire_choices!(N_27_N_19_T_PluginVersionList_V0_f_status, V0 => "listed");
crate::named_wire_record!(N_19_T_PluginVersionList_V0 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_27_N_19_T_PluginVersionList_V0_f_status,
    #[serde(rename = "installed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_installed: WireText,
    #[serde(rename = "registry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_registry: T_Registry,
    #[serde(rename = "attempts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attempts: Vec<T_RegistryAttempt>,
    #[serde(rename = "versions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_versions: Vec<T_PluginVersion>,
    #[serde(rename = "omitted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_omitted: WireNumber,
});
crate::wire_choices!(N_27_N_19_T_PluginVersionList_V1_f_status, V0 => "refused");
crate::wire_choices!(N_27_N_19_T_PluginVersionList_V1_f_problem, V0 => "not-updatable", V1 => "not-found", V2 => "network", V3 => "unknown");
crate::named_wire_record!(N_19_T_PluginVersionList_V1 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_27_N_19_T_PluginVersionList_V1_f_status,
    #[serde(rename = "problem", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_problem: N_27_N_19_T_PluginVersionList_V1_f_problem,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
    #[serde(rename = "attempts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attempts: Vec<T_RegistryAttempt>,
});
crate::tagged_wire_union!(T_PluginVersionList, "status",
    V0(N_19_T_PluginVersionList_V0) => ["listed"],
    V1(N_19_T_PluginVersionList_V1) => ["refused"],
);
impl T_PluginVersionList {
    pub fn from_listed(f_installed: WireText, f_registry: T_Registry, f_attempts: Vec<T_RegistryAttempt>, f_versions: Vec<T_PluginVersion>, f_omitted: WireNumber) -> Self { Self::V0(N_19_T_PluginVersionList_V0 { f_status: N_27_N_19_T_PluginVersionList_V0_f_status::V0, f_installed, f_registry, f_attempts, f_versions, f_omitted }) }
    pub fn from_refused(f_problem: N_27_N_19_T_PluginVersionList_V1_f_problem, f_reason: WireText, f_attempts: Vec<T_RegistryAttempt>) -> Self { Self::V1(N_19_T_PluginVersionList_V1 { f_status: N_27_N_19_T_PluginVersionList_V1_f_status::V0, f_problem, f_reason, f_attempts }) }
}
crate::named_wire_record!(T_ListVersionsOptions {
    #[serde(rename = "registry", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_registry: MaybeMissing<T_Registry>,
});
crate::named_wire_record!(T_UpdateBundleOptions {
    #[serde(rename = "registry", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_registry: MaybeMissing<T_Registry>,
    #[serde(rename = "spec", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_spec: MaybeMissing<WireText>,
    #[serde(rename = "requestId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestId: MaybeMissing<T_PluginInstallRequestId>,
    #[serde(rename = "approvedBuilds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_approvedBuilds: MaybeMissing<Vec<WireText>>,
});
crate::wire_choices!(T_PluginUpdateStep, V0 => "checking", V1 => "removing", V2 => "installing", V3 => "restoring");
crate::named_wire_record!(T_PluginUpdateProgress {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: T_PluginInstallRequestId,
    #[serde(rename = "step", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_step: T_PluginUpdateStep,
});
crate::wire_choices!(N_20_T_PluginUpdateResult_f_step, V0 => "check", V1 => "remove", V2 => "install");
crate::named_wire_record!(T_PluginUpdateResult {
    #[serde(rename = "from", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_from: WireText,
    #[serde(rename = "to", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_to: WireText,
    #[serde(rename = "step", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_step: N_20_T_PluginUpdateResult_f_step,
    #[serde(rename = "result", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_result: T_ChangeResult,
    #[serde(rename = "restore", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_restore: MaybeMissing<T_ChangeResult>,
});
crate::wire_choices!(N_23_T_PluginInstallProgress_f_phase, V0 => "installing", V1 => "cancelling", V2 => "applying");
crate::named_wire_record!(N_23_T_PluginInstallProgress_f_attempt {
    #[serde(rename = "registry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_registry: T_Registry,
    #[serde(rename = "index", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_index: WireNumber,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
});
crate::named_wire_record!(T_PluginInstallProgress {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: T_PluginInstallRequestId,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_23_T_PluginInstallProgress_f_phase,
    #[serde(rename = "attempt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_attempt: MaybeMissing<N_23_T_PluginInstallProgress_f_attempt>,
});
crate::wire_choices!(N_27_T_PluginInstallCancellation_f_status, V0 => "cancelled", V1 => "too-late", V2 => "not-running");
crate::named_wire_record!(T_PluginInstallCancellation {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_27_T_PluginInstallCancellation_f_status,
});
crate::wire_choices!(N_23_T_PluginInstallLogChunk_f_stream, V0 => "stdout", V1 => "stderr");
crate::named_wire_record!(T_PluginInstallLogChunk {
    #[serde(rename = "requestId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestId: MaybeMissing<T_PluginInstallRequestId>,
    #[serde(rename = "jobId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jobId: WireText,
    #[serde(rename = "argv", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_argv: Vec<WireText>,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "stream", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stream: N_23_T_PluginInstallLogChunk_f_stream,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "exitCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_exitCode: MaybeMissing<Nullable<WireNumber>>,
});
crate::wire_choices!(N_22_N_14_T_BundleDetail_V0_f_status, V0 => "found");
crate::wire_choices!(N_22_N_14_T_BundleDetail_V0_f_origin, V0 => "locale", V1 => "readme");
crate::named_wire_record!(N_14_T_BundleDetail_V0 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_22_N_14_T_BundleDetail_V0_f_status,
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: N_22_N_14_T_BundleDetail_V0_f_origin,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "markdown", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_markdown: WireText,
});
crate::wire_choices!(N_22_N_14_T_BundleDetail_V1_f_status, V0 => "none");
crate::named_wire_record!(N_14_T_BundleDetail_V1 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_22_N_14_T_BundleDetail_V1_f_status,
});
crate::tagged_wire_union!(T_BundleDetail, "status",
    V0(N_14_T_BundleDetail_V0) => ["found"],
    V1(N_14_T_BundleDetail_V1) => ["none"],
);
impl T_BundleDetail {
    pub fn from_found(f_origin: N_22_N_14_T_BundleDetail_V0_f_origin, f_path: WireText, f_markdown: WireText) -> Self { Self::V0(N_14_T_BundleDetail_V0 { f_status: N_22_N_14_T_BundleDetail_V0_f_status::V0, f_origin, f_path, f_markdown }) }
    pub fn from_none() -> Self { Self::V1(N_14_T_BundleDetail_V1 { f_status: N_22_N_14_T_BundleDetail_V1_f_status::V0 }) }
}
crate::wire_choices!(N_14_T_PluginChange_f_reason, V0 => "plugin", V1 => "bundle", V2 => "install", V3 => "remove");
crate::named_wire_record!(T_PluginChange {
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_14_T_PluginChange_f_reason,
});
pub type T_PluginOperationId = crate::brands::port_types_cf1e3fe8b033::T_PluginOperationId;
crate::wire_choices!(N_25_N_17_T_PluginOperation_V0_f_reason, V0 => "plugin", V1 => "bundle", V2 => "install", V3 => "remove");
crate::wire_choices!(N_25_N_17_T_PluginOperation_V0_f_stage, V0 => "install", V1 => "enable", V2 => "remove");
crate::wire_choices!(N_25_N_17_T_PluginOperation_V0_f_phase, V0 => "started");
crate::named_wire_record!(N_17_T_PluginOperation_V0 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_PluginOperationId,
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireText,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_25_N_17_T_PluginOperation_V0_f_reason,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: Nullable<WireText>,
    #[serde(rename = "stage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stage: N_25_N_17_T_PluginOperation_V0_f_stage,
    #[serde(rename = "enabled", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enabled: MaybeMissing<bool>,
    #[serde(rename = "version", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_version: MaybeMissing<WireText>,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_25_N_17_T_PluginOperation_V0_f_phase,
});
crate::wire_choices!(N_25_N_17_T_PluginOperation_V1_f_reason, V0 => "plugin", V1 => "bundle", V2 => "install", V3 => "remove");
crate::wire_choices!(N_25_N_17_T_PluginOperation_V1_f_stage, V0 => "install", V1 => "enable", V2 => "remove");
crate::wire_choices!(N_25_N_17_T_PluginOperation_V1_f_phase, V0 => "settled");
crate::wire_choices!(N_25_N_17_T_PluginOperation_V1_f_application, V0 => "applied", V1 => "restart-required", V2 => "overridden", V3 => "failed", V4 => "cancelled");
crate::wire_choices!(N_25_N_17_T_PluginOperation_V1_f_errorCode, V0 => "management-required", V1 => "unaddressable", V2 => "unknown-plugin", V3 => "invalid-spec", V4 => "already-installed", V5 => "ambiguous-install", V6 => "not-bundle", V7 => "not-removable", V8 => "stop-profile", V9 => "bundle-in-use", V10 => "stale-approval", V11 => "incompatible-version", V12 => "unsupported-platform", V13 => "unexpected-package", V14 => "operation-error");
crate::named_wire_record!(N_17_T_PluginOperation_V1 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_PluginOperationId,
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireText,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_25_N_17_T_PluginOperation_V1_f_reason,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: Nullable<WireText>,
    #[serde(rename = "stage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stage: N_25_N_17_T_PluginOperation_V1_f_stage,
    #[serde(rename = "enabled", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enabled: MaybeMissing<bool>,
    #[serde(rename = "version", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_version: MaybeMissing<WireText>,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_25_N_17_T_PluginOperation_V1_f_phase,
    #[serde(rename = "application", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_application: N_25_N_17_T_PluginOperation_V1_f_application,
    #[serde(rename = "changed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_changed: bool,
    #[serde(rename = "errorCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_errorCode: MaybeMissing<N_25_N_17_T_PluginOperation_V1_f_errorCode>,
    #[serde(rename = "restartReason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_restartReason: MaybeMissing<T_RestartReason>,
});
crate::wire_choices!(N_25_N_17_T_PluginOperation_V2_f_reason, V0 => "plugin", V1 => "bundle", V2 => "install", V3 => "remove");
crate::wire_choices!(N_25_N_17_T_PluginOperation_V2_f_stage, V0 => "install", V1 => "enable", V2 => "remove");
crate::wire_choices!(N_25_N_17_T_PluginOperation_V2_f_phase, V0 => "unknown");
crate::named_wire_record!(N_17_T_PluginOperation_V2 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_PluginOperationId,
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireText,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_25_N_17_T_PluginOperation_V2_f_reason,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: Nullable<WireText>,
    #[serde(rename = "stage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stage: N_25_N_17_T_PluginOperation_V2_f_stage,
    #[serde(rename = "enabled", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enabled: MaybeMissing<bool>,
    #[serde(rename = "version", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_version: MaybeMissing<WireText>,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_25_N_17_T_PluginOperation_V2_f_phase,
});
crate::tagged_wire_union!(T_PluginOperation, "phase",
    V0(N_17_T_PluginOperation_V0) => ["started"],
    V1(N_17_T_PluginOperation_V1) => ["settled"],
    V2(N_17_T_PluginOperation_V2) => ["unknown"],
);
impl T_PluginOperation {
    pub fn from_started(f_id: T_PluginOperationId, f_time: WireText, f_reason: N_25_N_17_T_PluginOperation_V0_f_reason, f_target: Nullable<WireText>, f_stage: N_25_N_17_T_PluginOperation_V0_f_stage, f_enabled: MaybeMissing<bool>, f_version: MaybeMissing<WireText>) -> Self { Self::V0(N_17_T_PluginOperation_V0 { f_id, f_time, f_reason, f_target, f_stage, f_enabled, f_version, f_phase: N_25_N_17_T_PluginOperation_V0_f_phase::V0 }) }
    pub fn from_settled(f_id: T_PluginOperationId, f_time: WireText, f_reason: N_25_N_17_T_PluginOperation_V1_f_reason, f_target: Nullable<WireText>, f_stage: N_25_N_17_T_PluginOperation_V1_f_stage, f_enabled: MaybeMissing<bool>, f_version: MaybeMissing<WireText>, f_application: N_25_N_17_T_PluginOperation_V1_f_application, f_changed: bool, f_errorCode: MaybeMissing<N_25_N_17_T_PluginOperation_V1_f_errorCode>, f_restartReason: MaybeMissing<T_RestartReason>) -> Self { Self::V1(N_17_T_PluginOperation_V1 { f_id, f_time, f_reason, f_target, f_stage, f_enabled, f_version, f_phase: N_25_N_17_T_PluginOperation_V1_f_phase::V0, f_application, f_changed, f_errorCode, f_restartReason }) }
    pub fn from_unknown(f_id: T_PluginOperationId, f_time: WireText, f_reason: N_25_N_17_T_PluginOperation_V2_f_reason, f_target: Nullable<WireText>, f_stage: N_25_N_17_T_PluginOperation_V2_f_stage, f_enabled: MaybeMissing<bool>, f_version: MaybeMissing<WireText>) -> Self { Self::V2(N_17_T_PluginOperation_V2 { f_id, f_time, f_reason, f_target, f_stage, f_enabled, f_version, f_phase: N_25_N_17_T_PluginOperation_V2_f_phase::V0 }) }
}
pub use crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId as T_PluginEntryId;
