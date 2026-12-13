#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_GlabOutput {
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: WireNumber,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
});
crate::named_wire_record!(T_GlabConfig {
    #[serde(rename = "glabCommand", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_glabCommand: WireText,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
});
