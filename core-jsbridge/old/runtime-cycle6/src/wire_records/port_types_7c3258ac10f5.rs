#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_22_T_PatchOperationRecord_f_kind, V0 => "add", V1 => "update", V2 => "delete", V3 => "move");
crate::named_wire_record!(T_PatchOperationRecord {
    #[serde(rename = "index", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_index: WireNumber,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_T_PatchOperationRecord_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "destination", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_destination: MaybeMissing<WireText>,
    #[serde(rename = "patchLine", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_patchLine: WireNumber,
});
crate::named_wire_record!(T_PatchFileChange {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "before", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_before: Nullable<WireText>,
    #[serde(rename = "after", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_after: Nullable<WireText>,
});
crate::wire_choices!(T_PatchFailureCode, V0 => "FS_NOT_FOUND", V1 => "FS_NOT_DIRECTORY", V2 => "FS_NOT_TEXT", V3 => "FS_NOT_REGULAR_FILE", V4 => "FS_TOO_LARGE", V5 => "FS_PERMISSION_DENIED", V6 => "FS_SANDBOX_DENIED", V7 => "FS_IO_ERROR", V8 => "FS_STALE_VERSION", V9 => "FS_NOT_OBSERVED", V10 => "FS_AMBIGUOUS_EDIT", V11 => "FS_EDIT_NOT_FOUND", V12 => "FS_ABORTED", V13 => "FS_PATCH_MISMATCH", V14 => "FS_SAME_TARGET", V15 => "FS_ALREADY_EXISTS", V16 => "PATCH_SYNTAX", V17 => "PATCH_SYMLINK_SOURCE");
crate::named_wire_record!(T_PatchFailure {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: T_PatchFailureCode,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "hunkLine", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_hunkLine: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_PatchRefusal {
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: T_PatchOperationRecord,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: T_PatchFailure,
});
crate::wire_choices!(N_31_N_23_T_PatchOperationOutcome_V0_f_status, V0 => "completed");
crate::named_wire_record!(N_23_T_PatchOperationOutcome_V0 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_31_N_23_T_PatchOperationOutcome_V0_f_status,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: T_PatchOperationRecord,
    #[serde(rename = "changes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_changes: Vec<T_PatchFileChange>,
});
crate::wire_choices!(N_31_N_23_T_PatchOperationOutcome_V1_f_status, V0 => "failed");
crate::named_wire_record!(N_23_T_PatchOperationOutcome_V1 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_31_N_23_T_PatchOperationOutcome_V1_f_status,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: T_PatchOperationRecord,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: T_PatchFailure,
    #[serde(rename = "changes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_changes: Vec<T_PatchFileChange>,
});
crate::wire_choices!(N_31_N_23_T_PatchOperationOutcome_V2_f_status, V0 => "unknown");
crate::named_wire_record!(N_23_T_PatchOperationOutcome_V2 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_31_N_23_T_PatchOperationOutcome_V2_f_status,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: T_PatchOperationRecord,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: T_PatchFailure,
});
crate::wire_choices!(N_31_N_23_T_PatchOperationOutcome_V3_f_status, V0 => "skipped");
crate::named_wire_record!(N_23_T_PatchOperationOutcome_V3 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_31_N_23_T_PatchOperationOutcome_V3_f_status,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: T_PatchOperationRecord,
});
crate::tagged_wire_union!(T_PatchOperationOutcome, "status",
    V0(N_23_T_PatchOperationOutcome_V0) => ["completed"],
    V1(N_23_T_PatchOperationOutcome_V1) => ["failed"],
    V2(N_23_T_PatchOperationOutcome_V2) => ["unknown"],
    V3(N_23_T_PatchOperationOutcome_V3) => ["skipped"],
);
impl T_PatchOperationOutcome {
    pub fn from_completed(f_operation: T_PatchOperationRecord, f_changes: Vec<T_PatchFileChange>) -> Self { Self::V0(N_23_T_PatchOperationOutcome_V0 { f_status: N_31_N_23_T_PatchOperationOutcome_V0_f_status::V0, f_operation, f_changes }) }
    pub fn from_failed(f_operation: T_PatchOperationRecord, f_failure: T_PatchFailure, f_changes: Vec<T_PatchFileChange>) -> Self { Self::V1(N_23_T_PatchOperationOutcome_V1 { f_status: N_31_N_23_T_PatchOperationOutcome_V1_f_status::V0, f_operation, f_failure, f_changes }) }
    pub fn from_unknown(f_operation: T_PatchOperationRecord, f_failure: T_PatchFailure) -> Self { Self::V2(N_23_T_PatchOperationOutcome_V2 { f_status: N_31_N_23_T_PatchOperationOutcome_V2_f_status::V0, f_operation, f_failure }) }
    pub fn from_skipped(f_operation: T_PatchOperationRecord) -> Self { Self::V3(N_23_T_PatchOperationOutcome_V3 { f_status: N_31_N_23_T_PatchOperationOutcome_V3_f_status::V0, f_operation }) }
}
crate::wire_choices!(N_30_N_22_T_PatchExecutionReport_V0_f_phase, V0 => "syntax");
crate::named_wire_record!(N_22_T_PatchExecutionReport_V0 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_30_N_22_T_PatchExecutionReport_V0_f_phase,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: T_PatchFailure,
});
crate::wire_choices!(N_30_N_22_T_PatchExecutionReport_V1_f_phase, V0 => "preflight");
crate::named_wire_record!(N_22_T_PatchExecutionReport_V1 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_30_N_22_T_PatchExecutionReport_V1_f_phase,
    #[serde(rename = "refusals", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_refusals: crate::wire::NonEmpty<T_PatchRefusal>,
});
crate::wire_choices!(N_30_N_22_T_PatchExecutionReport_V2_f_phase, V0 => "commit");
crate::named_wire_record!(N_22_T_PatchExecutionReport_V2 {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: N_30_N_22_T_PatchExecutionReport_V2_f_phase,
    #[serde(rename = "outcomes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcomes: Vec<T_PatchOperationOutcome>,
    #[serde(rename = "affectedPaths", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_affectedPaths: Vec<WireText>,
    #[serde(rename = "cancelled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cancelled: bool,
});
crate::tagged_wire_union!(T_PatchExecutionReport, "phase",
    V0(N_22_T_PatchExecutionReport_V0) => ["syntax"],
    V1(N_22_T_PatchExecutionReport_V1) => ["preflight"],
    V2(N_22_T_PatchExecutionReport_V2) => ["commit"],
);
impl T_PatchExecutionReport {
    pub fn from_syntax(f_failure: T_PatchFailure) -> Self { Self::V0(N_22_T_PatchExecutionReport_V0 { f_phase: N_30_N_22_T_PatchExecutionReport_V0_f_phase::V0, f_failure }) }
    pub fn from_preflight(f_refusals: crate::wire::NonEmpty<T_PatchRefusal>) -> Self { Self::V1(N_22_T_PatchExecutionReport_V1 { f_phase: N_30_N_22_T_PatchExecutionReport_V1_f_phase::V0, f_refusals }) }
    pub fn from_commit(f_outcomes: Vec<T_PatchOperationOutcome>, f_affectedPaths: Vec<WireText>, f_cancelled: bool) -> Self { Self::V2(N_22_T_PatchExecutionReport_V2 { f_phase: N_30_N_22_T_PatchExecutionReport_V2_f_phase::V0, f_outcomes, f_affectedPaths, f_cancelled }) }
}
crate::wire_choices!(N_26_N_18_T_PlannedOperation_V0_f_kind, V0 => "add");
crate::named_wire_record!(N_18_T_PlannedOperation_V0 {
    #[serde(rename = "record", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_record: T_PatchOperationRecord,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: crate::wire_records::port_types_abcc7d84842f::T_FsTarget,
    #[serde(rename = "rawPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rawPath: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_PlannedOperation_V0_f_kind,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
});
crate::wire_choices!(N_26_N_18_T_PlannedOperation_V1_f_kind, V0 => "update");
crate::named_wire_record!(N_18_T_PlannedOperation_V1 {
    #[serde(rename = "record", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_record: T_PatchOperationRecord,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: crate::wire_records::port_types_abcc7d84842f::T_FsTarget,
    #[serde(rename = "rawPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rawPath: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_PlannedOperation_V1_f_kind,
    #[serde(rename = "hunks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hunks: Vec<crate::wire_records::port_types_8472331fd03d::T_PatchHunk>,
});
crate::wire_choices!(N_26_N_18_T_PlannedOperation_V2_f_kind, V0 => "delete");
crate::named_wire_record!(N_18_T_PlannedOperation_V2 {
    #[serde(rename = "record", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_record: T_PatchOperationRecord,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: crate::wire_records::port_types_abcc7d84842f::T_FsTarget,
    #[serde(rename = "rawPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rawPath: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_PlannedOperation_V2_f_kind,
});
crate::wire_choices!(N_26_N_18_T_PlannedOperation_V3_f_kind, V0 => "move");
crate::named_wire_record!(N_18_T_PlannedOperation_V3 {
    #[serde(rename = "record", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_record: T_PatchOperationRecord,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: crate::wire_records::port_types_abcc7d84842f::T_FsTarget,
    #[serde(rename = "rawPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rawPath: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_PlannedOperation_V3_f_kind,
    #[serde(rename = "destination", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_destination: crate::wire_records::port_types_abcc7d84842f::T_FsTarget,
    #[serde(rename = "hunks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hunks: Vec<crate::wire_records::port_types_8472331fd03d::T_PatchHunk>,
});
crate::tagged_wire_union!(T_PlannedOperation, "kind",
    V0(N_18_T_PlannedOperation_V0) => ["add"],
    V1(N_18_T_PlannedOperation_V1) => ["update"],
    V2(N_18_T_PlannedOperation_V2) => ["delete"],
    V3(N_18_T_PlannedOperation_V3) => ["move"],
);
impl T_PlannedOperation {
    pub fn from_add(f_record: T_PatchOperationRecord, f_target: crate::wire_records::port_types_abcc7d84842f::T_FsTarget, f_rawPath: WireText, f_content: WireText) -> Self { Self::V0(N_18_T_PlannedOperation_V0 { f_record, f_target, f_rawPath, f_kind: N_26_N_18_T_PlannedOperation_V0_f_kind::V0, f_content }) }
    pub fn from_update(f_record: T_PatchOperationRecord, f_target: crate::wire_records::port_types_abcc7d84842f::T_FsTarget, f_rawPath: WireText, f_hunks: Vec<crate::wire_records::port_types_8472331fd03d::T_PatchHunk>) -> Self { Self::V1(N_18_T_PlannedOperation_V1 { f_record, f_target, f_rawPath, f_kind: N_26_N_18_T_PlannedOperation_V1_f_kind::V0, f_hunks }) }
    pub fn from_delete(f_record: T_PatchOperationRecord, f_target: crate::wire_records::port_types_abcc7d84842f::T_FsTarget, f_rawPath: WireText) -> Self { Self::V2(N_18_T_PlannedOperation_V2 { f_record, f_target, f_rawPath, f_kind: N_26_N_18_T_PlannedOperation_V2_f_kind::V0 }) }
    pub fn from_move(f_record: T_PatchOperationRecord, f_target: crate::wire_records::port_types_abcc7d84842f::T_FsTarget, f_rawPath: WireText, f_destination: crate::wire_records::port_types_abcc7d84842f::T_FsTarget, f_hunks: Vec<crate::wire_records::port_types_8472331fd03d::T_PatchHunk>) -> Self { Self::V3(N_18_T_PlannedOperation_V3 { f_record, f_target, f_rawPath, f_kind: N_26_N_18_T_PlannedOperation_V3_f_kind::V0, f_destination, f_hunks }) }
}
crate::named_wire_record!(T_PatchPlan {
    #[serde(rename = "operations", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operations: Vec<T_PlannedOperation>,
    #[serde(rename = "refusals", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_refusals: Vec<T_PatchRefusal>,
});
