#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WorkspaceChangedFile {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "display", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_display: WireText,
    #[serde(rename = "added", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_added: WireNumber,
    #[serde(rename = "deleted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deleted: WireNumber,
    #[serde(rename = "binary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_binary: MaybeMissing<True>,
    #[serde(rename = "oversized", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_oversized: MaybeMissing<True>,
});
crate::named_wire_record!(N_25_T_WorkspaceChangesSummary_f_snapshot {
    #[serde(rename = "before", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_before: WireText,
    #[serde(rename = "after", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_after: WireText,
});
crate::named_wire_record!(T_WorkspaceChangesSummary {
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: Vec<T_WorkspaceChangedFile>,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
    #[serde(rename = "added", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_added: WireNumber,
    #[serde(rename = "deleted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deleted: WireNumber,
    #[serde(rename = "snapshot", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_snapshot: MaybeMissing<N_25_T_WorkspaceChangesSummary_f_snapshot>,
});
crate::named_wire_record!(T_WorkspaceDiffHunk {
    #[serde(rename = "oldStart", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldStart: WireNumber,
    #[serde(rename = "oldLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldLines: WireNumber,
    #[serde(rename = "newStart", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newStart: WireNumber,
    #[serde(rename = "newLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newLines: WireNumber,
    #[serde(rename = "lines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lines: Vec<WireText>,
});
crate::wire_choices!(N_27_N_19_T_WorkspaceFileDiff_V0_f_kind, V0 => "text");
crate::named_wire_record!(N_19_T_WorkspaceFileDiff_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_WorkspaceFileDiff_V0_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "display", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_display: WireText,
    #[serde(rename = "before", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_before: bool,
    #[serde(rename = "after", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_after: bool,
    #[serde(rename = "hunks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hunks: Vec<T_WorkspaceDiffHunk>,
    #[serde(rename = "coarse", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_coarse: bool,
});
crate::wire_choices!(N_27_N_19_T_WorkspaceFileDiff_V1_f_kind, V0 => "binary");
crate::named_wire_record!(N_19_T_WorkspaceFileDiff_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_WorkspaceFileDiff_V1_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "display", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_display: WireText,
});
crate::wire_choices!(N_27_N_19_T_WorkspaceFileDiff_V2_f_kind, V0 => "oversized");
crate::named_wire_record!(N_19_T_WorkspaceFileDiff_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_WorkspaceFileDiff_V2_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "display", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_display: WireText,
});
crate::tagged_wire_union!(T_WorkspaceFileDiff, "kind",
    V0(N_19_T_WorkspaceFileDiff_V0) => ["text"],
    V1(N_19_T_WorkspaceFileDiff_V1) => ["binary"],
    V2(N_19_T_WorkspaceFileDiff_V2) => ["oversized"],
);
impl T_WorkspaceFileDiff {
    pub fn from_text(f_path: WireText, f_display: WireText, f_before: bool, f_after: bool, f_hunks: Vec<T_WorkspaceDiffHunk>, f_coarse: bool) -> Self { Self::V0(N_19_T_WorkspaceFileDiff_V0 { f_kind: N_27_N_19_T_WorkspaceFileDiff_V0_f_kind::V0, f_path, f_display, f_before, f_after, f_hunks, f_coarse }) }
    pub fn from_binary(f_path: WireText, f_display: WireText) -> Self { Self::V1(N_19_T_WorkspaceFileDiff_V1 { f_kind: N_27_N_19_T_WorkspaceFileDiff_V1_f_kind::V0, f_path, f_display }) }
    pub fn from_oversized(f_path: WireText, f_display: WireText) -> Self { Self::V2(N_19_T_WorkspaceFileDiff_V2 { f_kind: N_27_N_19_T_WorkspaceFileDiff_V2_f_kind::V0, f_path, f_display }) }
}
crate::named_wire_record!(T_SessionEvent_5072f3909347 {
    #[serde(rename = "turn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_turn: WireNumber,
});

pub fn event_SessionEvent_5072f3909347(payload: &T_SessionEvent_5072f3909347) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![119, 111, 114, 107, 115, 112, 97, 99, 101, 47, 99, 104, 97, 110, 103, 101, 115]), payload)
}
