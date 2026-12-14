#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CollectedOutput {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "spillPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_spillPath: MaybeMissing<WireText>,
});
crate::wire_choices!(N_21_T_SubprocessStdinMode_Text, V0 => "ignore", V1 => "pipe");
crate::named_wire_record!(N_21_T_SubprocessStdinMode_Object {
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
});
crate::wire_shape_union!(T_SubprocessStdinMode, Text(N_21_T_SubprocessStdinMode_Text), Object(N_21_T_SubprocessStdinMode_Object));
crate::named_wire_record!(N_19_T_SubprocessCollect_f_spill {
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
});
crate::named_wire_record!(T_SubprocessCollect {
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
    #[serde(rename = "spill", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_spill: MaybeMissing<N_19_T_SubprocessCollect_f_spill>,
});
crate::wire_choices!(N_22_T_SubprocessOutputMode_Text, V0 => "pipe", V1 => "inherit");
crate::wire_shape_union!(T_SubprocessOutputMode, Text(N_22_T_SubprocessOutputMode_Text), Object(T_SubprocessCollect));
crate::wire_choices!(N_17_T_SubprocessStdio_f_control, V0 => "pipe");
crate::named_wire_record!(T_SubprocessStdio {
    #[serde(rename = "stdin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdin: T_SubprocessStdinMode,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: T_SubprocessOutputMode,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: T_SubprocessOutputMode,
    #[serde(rename = "control", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_control: MaybeMissing<N_17_T_SubprocessStdio_f_control>,
});
crate::named_wire_record!(T_SubprocessOutputRead {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "nextOffset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nextOffset: WireNumber,
    #[serde(rename = "lossy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lossy: bool,
    #[serde(rename = "spillPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_spillPath: MaybeMissing<WireText>,
});
crate::wire_choices!(T_SubprocessTerminalSignal, V0 => "SIGINT", V1 => "SIGTERM", V2 => "SIGKILL", V3 => "SIGTSTP", V4 => "SIGHUP");
crate::wire_choices!(N_31_T_SubprocessTerminalEnvironment_f_platform, V0 => "posix", V1 => "windows");
crate::named_wire_record!(T_SubprocessTerminalEnvironment {
    #[serde(rename = "platform", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_platform: N_31_T_SubprocessTerminalEnvironment_f_platform,
    #[serde(rename = "defaultShell", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_defaultShell: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SubprocessTerminalForeground {
    #[serde(rename = "processGroupId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_processGroupId: WireNumber,
    #[serde(rename = "inputWaiting", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inputWaiting: bool,
});
crate::wire_choices!(N_28_T_SubprocessTerminalActivity_f_state, V0 => "idle", V1 => "busy", V2 => "unknown");
crate::named_wire_record!(T_SubprocessTerminalActivity {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_28_T_SubprocessTerminalActivity_f_state,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
});
