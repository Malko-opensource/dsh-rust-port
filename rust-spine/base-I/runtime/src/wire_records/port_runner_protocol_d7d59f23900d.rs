#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_20_T_LinuxLaunchRequest_f_control, V0 => "pipe");
crate::named_wire_record!(T_LinuxLaunchRequest {
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: crate::wire::WireMap<WireText>,
    #[serde(rename = "pipeFds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pipeFds: MaybeMissing<Vec<WireNumber>>,
    #[serde(rename = "control", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_control: MaybeMissing<N_20_T_LinuxLaunchRequest_f_control>,
});
crate::named_wire_record!(T_SerializedRunnerError {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "code", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_code: MaybeMissing<WireText>,
    #[serde(rename = "syscall", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_syscall: MaybeMissing<WireText>,
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
});
crate::wire_choices!(N_19_T_LinuxStartupError_f_type, V0 => "error");
crate::named_wire_record!(T_LinuxStartupError {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_19_T_LinuxStartupError_f_type,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: T_SerializedRunnerError,
});
crate::wire_choices!(N_21_T_WindowsStartRequest_f_type, V0 => "start");
crate::wire_choices!(N_21_T_WindowsStartRequest_f_control, V0 => "pipe");
crate::named_wire_record!(T_WindowsStartRequest {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_21_T_WindowsStartRequest_f_type,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: crate::wire::WireMap<WireText>,
    #[serde(rename = "control", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_control: MaybeMissing<N_21_T_WindowsStartRequest_f_control>,
});
crate::wire_choices!(N_25_T_WindowsTerminateRequest_f_type, V0 => "terminate");
crate::named_wire_record!(T_WindowsTerminateRequest {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_25_T_WindowsTerminateRequest_f_type,
});
crate::wire_choices!(N_29_N_21_T_WindowsRunnerResult_V0_f_type, V0 => "target-exit");
crate::named_wire_record!(N_21_T_WindowsRunnerResult_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_29_N_21_T_WindowsRunnerResult_V0_f_type,
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: WireNumber,
});
crate::wire_choices!(N_29_N_21_T_WindowsRunnerResult_V1_f_type, V0 => "error");
crate::named_wire_record!(N_21_T_WindowsRunnerResult_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_29_N_21_T_WindowsRunnerResult_V1_f_type,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: T_SerializedRunnerError,
});
crate::tagged_wire_union!(T_WindowsRunnerResult, "type",
    V0(N_21_T_WindowsRunnerResult_V0) => ["target-exit"],
    V1(N_21_T_WindowsRunnerResult_V1) => ["error"],
);
impl T_WindowsRunnerResult {
    pub fn from_error(f_error: T_SerializedRunnerError) -> Self { Self::V1(N_21_T_WindowsRunnerResult_V1 { f_type: N_29_N_21_T_WindowsRunnerResult_V1_f_type::V0, f_error }) }
}
crate::named_wire_record!(T_LinuxLaunchFiles {
    #[serde(rename = "directory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_directory: WireText,
    #[serde(rename = "requestPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestPath: WireText,
    #[serde(rename = "startupErrorPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startupErrorPath: WireText,
});
