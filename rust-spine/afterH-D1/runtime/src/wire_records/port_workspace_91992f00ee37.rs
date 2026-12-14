#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_27_T_WorkspaceTextFileSnapshot_f_kind, V0 => "text");
crate::named_wire_record!(T_WorkspaceTextFileSnapshot {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_T_WorkspaceTextFileSnapshot_f_kind,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
});
crate::wire_choices!(N_29_T_WorkspaceBinaryFileSnapshot_f_kind, V0 => "binary");
crate::named_wire_record!(T_WorkspaceBinaryFileSnapshot {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_T_WorkspaceBinaryFileSnapshot_f_kind,
    #[serde(rename = "base64", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_base64: WireText,
});
crate::wire_choices!(N_26_T_WorkspaceSymlinkSnapshot_f_kind, V0 => "symlink");
crate::named_wire_record!(T_WorkspaceSymlinkSnapshot {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_T_WorkspaceSymlinkSnapshot_f_kind,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: WireText,
});
crate::wire_choices!(N_33_T_WorkspaceEmptyDirectorySnapshot_f_kind, V0 => "empty-directory");
crate::named_wire_record!(T_WorkspaceEmptyDirectorySnapshot {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_33_T_WorkspaceEmptyDirectorySnapshot_f_kind,
});
crate::tagged_wire_union!(T_WorkspaceSnapshotEntry, "kind",
    V0(T_WorkspaceTextFileSnapshot) => ["text"],
    V1(T_WorkspaceBinaryFileSnapshot) => ["binary"],
    V2(T_WorkspaceSymlinkSnapshot) => ["symlink"],
    V3(T_WorkspaceEmptyDirectorySnapshot) => ["empty-directory"],
);
crate::named_wire_record!(T_CaptureWorkspaceSnapshotOptions {
    #[serde(rename = "ignoredRootEntries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ignoredRootEntries: MaybeMissing<Vec<WireText>>,
});
