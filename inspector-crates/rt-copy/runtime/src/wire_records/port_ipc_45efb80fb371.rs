#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DesktopUpdatePreparationFailureKind, V0 => "stop-failed", V1 => "tasks-changed", V2 => "tasks-unavailable", V3 => "fullscreen-timeout");
crate::wire_choices!(N_20_T_DesktopUpdateState_f_phase, V0 => "idle", V1 => "checking", V2 => "available", V3 => "downloading", V4 => "verifying", V5 => "installing", V6 => "ready", V7 => "error");
crate::wire_choices!(N_20_T_DesktopUpdateState_f_failedOperation, V0 => "check", V1 => "download", V2 => "install", V3 => "configuration");
crate::wire_choices!(N_20_T_DesktopUpdateState_f_downloadFailure, V0 => "space", V1 => "permission", V2 => "busy");
crate::named_wire_record!(T_DesktopUpdateState {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_20_T_DesktopUpdateState_f_phase,
    #[serde(rename = "version", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_version: MaybeMissing<WireText>,
    #[serde(rename = "message", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_message: MaybeMissing<WireText>,
    #[serde(rename = "technicalDetails", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_technicalDetails: MaybeMissing<WireText>,
    #[serde(rename = "percent", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_percent: MaybeMissing<WireNumber>,
    #[serde(rename = "failedOperation", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failedOperation: MaybeMissing<N_20_T_DesktopUpdateState_f_failedOperation>,
    #[serde(rename = "preparationFailure", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_preparationFailure: MaybeMissing<T_DesktopUpdatePreparationFailureKind>,
    #[serde(rename = "downloadFailure", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_downloadFailure: MaybeMissing<N_20_T_DesktopUpdateState_f_downloadFailure>,
});
crate::wire_choices!(T_DesktopUpdateFailureKind, V0 => "configuration", V1 => "check", V2 => "check-network", V3 => "download", V4 => "download-network", V5 => "download-space", V6 => "download-permission", V7 => "download-busy", V8 => "install", V9 => "install-network", V10 => "stop-failed", V11 => "tasks-changed", V12 => "tasks-unavailable", V13 => "fullscreen-timeout");
