#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CliCommandExecutorOptions {
    #[serde(rename = "program", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_program: WireText,
    #[serde(rename = "executable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_executable: WireText,
    #[serde(rename = "commandTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commandTimeoutMs: WireNumber,
});
crate::named_wire_record!(T_CliCommandResult {
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: Nullable<WireNumber>,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
});
