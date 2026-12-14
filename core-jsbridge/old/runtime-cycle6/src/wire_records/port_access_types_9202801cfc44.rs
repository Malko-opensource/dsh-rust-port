#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_CuaSystemPermission, V0 => "accessibility", V1 => "screenRecording");
crate::named_wire_record!(T_CuaPermissionProcess {
    #[serde(rename = "pid", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pid: WireNumber,
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::wire_choices!(N_34_N_26_T_CuaSystemPermissionState_V0_f_platform, V0 => "darwin");
crate::named_wire_record!(N_34_N_26_T_CuaSystemPermissionState_V0_f_launchApplication {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "icon", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_icon: MaybeMissing<WireText>,
});
crate::named_wire_record!(N_26_T_CuaSystemPermissionState_V0 {
    #[serde(rename = "platform", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_platform: N_34_N_26_T_CuaSystemPermissionState_V0_f_platform,
    #[serde(rename = "accessibility", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accessibility: bool,
    #[serde(rename = "screenRecording", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_screenRecording: bool,
    #[serde(rename = "helper", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_helper: T_CuaPermissionProcess,
    #[serde(rename = "parent", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parent: T_CuaPermissionProcess,
    #[serde(rename = "launchApplication", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_launchApplication: MaybeMissing<N_34_N_26_T_CuaSystemPermissionState_V0_f_launchApplication>,
});
crate::wire_choices!(N_34_N_26_T_CuaSystemPermissionState_V1_f_platform, V0 => "windows");
crate::named_wire_record!(N_34_N_26_T_CuaSystemPermissionState_V1_f_helper {
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::named_wire_record!(N_26_T_CuaSystemPermissionState_V1 {
    #[serde(rename = "platform", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_platform: N_34_N_26_T_CuaSystemPermissionState_V1_f_platform,
    #[serde(rename = "sessionLocked", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionLocked: Nullable<bool>,
    #[serde(rename = "captureAvailable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_captureAvailable: bool,
    #[serde(rename = "elevated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_elevated: bool,
    #[serde(rename = "helper", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_helper: N_34_N_26_T_CuaSystemPermissionState_V1_f_helper,
});
crate::tagged_wire_union!(T_CuaSystemPermissionState, "platform",
    V0(N_26_T_CuaSystemPermissionState_V0) => ["darwin"],
    V1(N_26_T_CuaSystemPermissionState_V1) => ["windows"],
);
impl T_CuaSystemPermissionState {
    pub fn from_darwin(f_accessibility: bool, f_screenRecording: bool, f_helper: T_CuaPermissionProcess, f_parent: T_CuaPermissionProcess, f_launchApplication: MaybeMissing<N_34_N_26_T_CuaSystemPermissionState_V0_f_launchApplication>) -> Self { Self::V0(N_26_T_CuaSystemPermissionState_V0 { f_platform: N_34_N_26_T_CuaSystemPermissionState_V0_f_platform::V0, f_accessibility, f_screenRecording, f_helper, f_parent, f_launchApplication }) }
    pub fn from_windows(f_sessionLocked: Nullable<bool>, f_captureAvailable: bool, f_elevated: bool, f_helper: N_34_N_26_T_CuaSystemPermissionState_V1_f_helper) -> Self { Self::V1(N_26_T_CuaSystemPermissionState_V1 { f_platform: N_34_N_26_T_CuaSystemPermissionState_V1_f_platform::V0, f_sessionLocked, f_captureAvailable, f_elevated, f_helper }) }
}
crate::named_wire_record!(T_CuaApplicationState {
    #[serde(rename = "allowedApps", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowedApps: Vec<crate::wire_records::port_application_types_874635f810d0::T_CuaApplicationGrant>,
    #[serde(rename = "blockedApps", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_blockedApps: Vec<crate::wire_records::port_application_types_874635f810d0::T_CuaApplicationGrant>,
    #[serde(rename = "persistentAvailable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_persistentAvailable: bool,
});
pub use crate::wire_records::port_application_types_874635f810d0::T_CuaApplicationGrant as T_CuaApplicationGrant;
pub use crate::brands::port_application_types_874635f810d0::T_CuaApplicationId as T_CuaApplicationId;
