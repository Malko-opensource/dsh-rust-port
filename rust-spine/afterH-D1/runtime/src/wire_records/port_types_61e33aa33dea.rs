#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ShellDirent {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "directory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_directory: bool,
});
crate::named_wire_record!(T_ShellStats {
    #[serde(rename = "directory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_directory: bool,
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
    #[serde(rename = "mtimeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mtimeMs: WireNumber,
});
crate::named_wire_record!(T_ShellRunOutcome {
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: WireNumber,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
});
