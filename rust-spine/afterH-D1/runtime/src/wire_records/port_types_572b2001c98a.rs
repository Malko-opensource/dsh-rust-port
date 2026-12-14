#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ShellSandboxInfo {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: crate::wire_records::port_index_445cce11aec6::T_SandboxMode,
    #[serde(rename = "denied", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_denied: bool,
    #[serde(rename = "enforcement", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enforcement: MaybeMissing<crate::wire_records::port_index_445cce11aec6::T_SandboxEnforcement>,
    #[serde(rename = "runnerFailed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_runnerFailed: MaybeMissing<bool>,
});
crate::wire_choices!(T_ShellExpiryPolicy, V0 => "kill", V1 => "none");
crate::wire_choices!(T_ShellProcessStatus, V0 => "running", V1 => "completed", V2 => "killed");
crate::named_wire_record!(T_ShellProcessRead {
    #[serde(rename = "delta", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_delta: WireText,
    #[serde(rename = "lossy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lossy: bool,
    #[serde(rename = "stdoutSpillPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stdoutSpillPath: MaybeMissing<WireText>,
    #[serde(rename = "stderrSpillPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stderrSpillPath: MaybeMissing<WireText>,
});
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_CollectedOutput as T_CollectedOutput;
pub use crate::wire_records::port_types_f5a9ad9efdcf::T_SubprocessOutputRead as T_SubprocessOutputRead;
