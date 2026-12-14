#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_17_T_ShellStartFrame_f_t, V0 => "shell-start");
crate::named_wire_record!(T_ShellStartFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_17_T_ShellStartFrame_f_t,
    #[serde(rename = "script", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_script: MaybeMissing<WireText>,
    #[serde(rename = "argv", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_argv: Vec<WireText>,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: crate::wire::WireMap<WireText>,
    #[serde(rename = "stdin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdin: WireText,
});
crate::wire_choices!(N_18_T_ShellOutputFrame_f_t, V0 => "shell-out");
crate::wire_choices!(N_18_T_ShellOutputFrame_f_stream, V0 => "stdout", V1 => "stderr");
crate::named_wire_record!(T_ShellOutputFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_18_T_ShellOutputFrame_f_t,
    #[serde(rename = "stream", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stream: N_18_T_ShellOutputFrame_f_stream,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_16_T_ShellExitFrame_f_t, V0 => "shell-exit");
crate::named_wire_record!(T_ShellExitFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_16_T_ShellExitFrame_f_t,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireNumber,
});
crate::wire_choices!(N_18_T_ShellSignalFrame_f_t, V0 => "shell-signal");
crate::named_wire_record!(T_ShellSignalFrame {
    #[serde(rename = "t", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_t: N_18_T_ShellSignalFrame_f_t,
});
crate::wire_choices!(T_FilesystemOperation, V0 => "stat", V1 => "list", V2 => "readText", V3 => "writeText", V4 => "mkdir", V5 => "remove", V6 => "rename");
