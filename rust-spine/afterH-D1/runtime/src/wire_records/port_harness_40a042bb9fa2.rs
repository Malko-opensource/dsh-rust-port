#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_18_T_PermissionAnswer_f_kind, V0 => "allow_once", V1 => "allow_always", V2 => "reject_once", V3 => "reject_always");
crate::named_wire_record!(T_PermissionAnswer {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_18_T_PermissionAnswer_f_kind,
});
crate::named_wire_record!(T_HarvestedLog {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "parentSession", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_parentSession: MaybeMissing<WireText>,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
});
crate::named_wire_record!(T_RunResult {
    #[serde(rename = "rawStdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rawStdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
    #[serde(rename = "sessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionId: MaybeMissing<WireText>,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "cwdAliases", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwdAliases: Vec<WireText>,
    #[serde(rename = "initialWorkspace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_initialWorkspace: Vec<crate::wire_records::port_workspace_91992f00ee37::T_WorkspaceSnapshotEntry>,
    #[serde(rename = "finalWorkspace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_finalWorkspace: Vec<crate::wire_records::port_workspace_91992f00ee37::T_WorkspaceSnapshotEntry>,
    #[serde(rename = "sessionLogs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionLogs: Vec<T_HarvestedLog>,
});
pub use crate::wire_records::port_launcher_3b7b9e9c040a::T_AgentUnderTest as T_AgentUnderTest;
