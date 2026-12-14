#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PatchHunk {
    #[serde(rename = "lineNumber", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lineNumber: WireNumber,
    #[serde(rename = "context", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_context: MaybeMissing<WireText>,
    #[serde(rename = "oldLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldLines: Vec<WireText>,
    #[serde(rename = "newLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newLines: Vec<WireText>,
    #[serde(rename = "isEndOfFile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isEndOfFile: bool,
});
crate::wire_choices!(N_24_N_16_T_PatchOperation_V0_f_kind, V0 => "add");
crate::named_wire_record!(N_16_T_PatchOperation_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_PatchOperation_V0_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "lineNumber", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lineNumber: WireNumber,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
});
crate::wire_choices!(N_24_N_16_T_PatchOperation_V1_f_kind, V0 => "delete");
crate::named_wire_record!(N_16_T_PatchOperation_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_PatchOperation_V1_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "lineNumber", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lineNumber: WireNumber,
});
crate::wire_choices!(N_24_N_16_T_PatchOperation_V2_f_kind, V0 => "update");
crate::named_wire_record!(N_16_T_PatchOperation_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_PatchOperation_V2_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "lineNumber", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lineNumber: WireNumber,
    #[serde(rename = "moveTo", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_moveTo: MaybeMissing<WireText>,
    #[serde(rename = "hunks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hunks: Vec<T_PatchHunk>,
});
crate::tagged_wire_union!(T_PatchOperation, "kind",
    V0(N_16_T_PatchOperation_V0) => ["add"],
    V1(N_16_T_PatchOperation_V1) => ["delete"],
    V2(N_16_T_PatchOperation_V2) => ["update"],
);
impl T_PatchOperation {
    pub fn from_add(f_path: WireText, f_lineNumber: WireNumber, f_content: WireText) -> Self { Self::V0(N_16_T_PatchOperation_V0 { f_kind: N_24_N_16_T_PatchOperation_V0_f_kind::V0, f_path, f_lineNumber, f_content }) }
    pub fn from_delete(f_path: WireText, f_lineNumber: WireNumber) -> Self { Self::V1(N_16_T_PatchOperation_V1 { f_kind: N_24_N_16_T_PatchOperation_V1_f_kind::V0, f_path, f_lineNumber }) }
    pub fn from_update(f_path: WireText, f_lineNumber: WireNumber, f_moveTo: MaybeMissing<WireText>, f_hunks: Vec<T_PatchHunk>) -> Self { Self::V2(N_16_T_PatchOperation_V2 { f_kind: N_24_N_16_T_PatchOperation_V2_f_kind::V0, f_path, f_lineNumber, f_moveTo, f_hunks }) }
}
crate::wire_choices!(N_18_T_HunkApplyFailure_f_stage, V0 => "context", V1 => "oldLines");
crate::named_wire_record!(T_HunkApplyFailure {
    #[serde(rename = "hunkLineNumber", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hunkLineNumber: WireNumber,
    #[serde(rename = "stage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stage: N_18_T_HunkApplyFailure_f_stage,
    #[serde(rename = "searchStart", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_searchStart: WireNumber,
    #[serde(rename = "pattern", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pattern: Vec<WireText>,
});
crate::named_wire_record!(N_18_T_ApplyHunksResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "after", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_after: WireText,
});
crate::named_wire_record!(N_18_T_ApplyHunksResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: T_HunkApplyFailure,
});
crate::tagged_wire_union!(T_ApplyHunksResult, "ok", bool;
    V0(N_18_T_ApplyHunksResult_V0) => [true],
    V1(N_18_T_ApplyHunksResult_V1) => [false],
);
impl T_ApplyHunksResult {
    pub fn from_true(f_after: WireText) -> Self { Self::V0(N_18_T_ApplyHunksResult_V0 { f_ok: crate::wire::LiteralBool::<true>, f_after }) }
    pub fn from_false(f_failure: T_HunkApplyFailure) -> Self { Self::V1(N_18_T_ApplyHunksResult_V1 { f_ok: crate::wire::LiteralBool::<false>, f_failure }) }
}
