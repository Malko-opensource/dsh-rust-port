#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_RenderablePwshResult {
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: Nullable<WireNumber>,
    #[serde(rename = "signal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signal: Nullable<WireText>,
    #[serde(rename = "timedOut", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timedOut: bool,
    #[serde(rename = "stopped", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stopped: MaybeMissing<WireText>,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: crate::wire_records::port_types_f5a9ad9efdcf::T_CollectedOutput,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: crate::wire_records::port_types_f5a9ad9efdcf::T_CollectedOutput,
    #[serde(rename = "sandbox", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sandbox: MaybeMissing<crate::wire_records::port_types_572b2001c98a::T_ShellSandboxInfo>,
});
