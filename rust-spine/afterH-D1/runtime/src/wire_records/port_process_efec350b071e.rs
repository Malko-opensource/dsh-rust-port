#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CurrentTokenStdioFileDescriptors {
    #[serde(rename = "stdin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdin: WireNumber,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireNumber,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireNumber,
    #[serde(rename = "control", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_control: MaybeMissing<crate::wire::LiteralInteger<7>>,
});
crate::named_wire_record!(T_CurrentTokenProcessSpawnOptions {
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "applicationName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_applicationName: WireText,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: crate::wire::WireMap<WireText>,
    #[serde(rename = "stdio", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdio: T_CurrentTokenStdioFileDescriptors,
});
