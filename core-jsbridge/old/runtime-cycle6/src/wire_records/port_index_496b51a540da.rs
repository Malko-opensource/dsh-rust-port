#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "outputMaxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outputMaxBytes: WireNumber,
    #[serde(rename = "maxFiles", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFiles: WireNumber,
    #[serde(rename = "maxFileBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFileBytes: WireNumber,
    #[serde(rename = "diffTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_diffTimeoutMs: WireNumber,
});
pub use crate::wire_records::port_types_ab6d29b79d4f::T_WorkspaceChangedFile as T_WorkspaceChangedFile;
pub use crate::wire_records::port_types_ab6d29b79d4f::T_WorkspaceChangesSummary as T_WorkspaceChangesSummary;
pub use crate::wire_records::port_types_ab6d29b79d4f::T_WorkspaceDiffHunk as T_WorkspaceDiffHunk;
pub use crate::wire_records::port_types_ab6d29b79d4f::T_WorkspaceFileDiff as T_WorkspaceFileDiff;
