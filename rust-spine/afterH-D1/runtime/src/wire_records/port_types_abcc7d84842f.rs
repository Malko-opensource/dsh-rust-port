#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_FsTargetKey = crate::brands::port_types_abcc7d84842f::T_FsTargetKey;
pub type T_FsVersion = crate::brands::port_types_abcc7d84842f::T_FsVersion;
crate::wire_choices!(N_23_N_15_T_FsObservation_V0_f_kind, V0 => "present");
crate::named_wire_record!(N_15_T_FsObservation_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_N_15_T_FsObservation_V0_f_kind,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: T_FsVersion,
});
crate::wire_choices!(N_23_N_15_T_FsObservation_V1_f_kind, V0 => "absent");
crate::named_wire_record!(N_15_T_FsObservation_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_N_15_T_FsObservation_V1_f_kind,
});
crate::tagged_wire_union!(T_FsObservation, "kind",
    V0(N_15_T_FsObservation_V0) => ["present"],
    V1(N_15_T_FsObservation_V1) => ["absent"],
);
impl T_FsObservation {
    pub fn from_present(f_version: T_FsVersion) -> Self { Self::V0(N_15_T_FsObservation_V0 { f_kind: N_23_N_15_T_FsObservation_V0_f_kind::V0, f_version }) }
    pub fn from_absent() -> Self { Self::V1(N_15_T_FsObservation_V1 { f_kind: N_23_N_15_T_FsObservation_V1_f_kind::V0 }) }
}
crate::named_wire_record!(T_FsTarget {
    #[serde(rename = "targetKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetKey: T_FsTargetKey,
    #[serde(rename = "displayPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayPath: WireText,
});
crate::wire_choices!(N_8_T_FsInfo_f_type, V0 => "file", V1 => "directory", V2 => "other");
crate::named_wire_record!(T_FsInfo {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: T_FsVersion,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_8_T_FsInfo_f_type,
    #[serde(rename = "size", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_size: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_12_T_FsPathInfo_f_type, V0 => "file", V1 => "directory", V2 => "symlink", V3 => "other");
crate::named_wire_record!(T_FsPathInfo {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: T_FsVersion,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_12_T_FsPathInfo_f_type,
    #[serde(rename = "size", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_size: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_12_T_FsDirEntry_f_type, V0 => "file", V1 => "directory", V2 => "other");
crate::named_wire_record!(T_FsDirEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_12_T_FsDirEntry_f_type,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: T_FsTarget,
    #[serde(rename = "version", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_version: MaybeMissing<T_FsVersion>,
    #[serde(rename = "size", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_size: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_23_N_15_T_FsWriteIntent_V0_f_kind, V0 => "createIfAbsent");
crate::named_wire_record!(N_15_T_FsWriteIntent_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_N_15_T_FsWriteIntent_V0_f_kind,
});
crate::wire_choices!(N_23_N_15_T_FsWriteIntent_V1_f_kind, V0 => "replaceIfVersion");
crate::named_wire_record!(N_15_T_FsWriteIntent_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_N_15_T_FsWriteIntent_V1_f_kind,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: T_FsVersion,
});
crate::tagged_wire_union!(T_FsWriteIntent, "kind",
    V0(N_15_T_FsWriteIntent_V0) => ["createIfAbsent"],
    V1(N_15_T_FsWriteIntent_V1) => ["replaceIfVersion"],
);
impl T_FsWriteIntent {
    pub fn from_createIfAbsent() -> Self { Self::V0(N_15_T_FsWriteIntent_V0 { f_kind: N_23_N_15_T_FsWriteIntent_V0_f_kind::V0 }) }
    pub fn from_replaceIfVersion(f_version: T_FsVersion) -> Self { Self::V1(N_15_T_FsWriteIntent_V1 { f_kind: N_23_N_15_T_FsWriteIntent_V1_f_kind::V0, f_version }) }
}
crate::wire_choices!(N_16_T_FsWriteOutcome_f_operation, V0 => "create", V1 => "update");
crate::named_wire_record!(T_FsWriteOutcome {
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: N_16_T_FsWriteOutcome_f_operation,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: T_FsVersion,
    #[serde(rename = "before", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_before: Nullable<WireText>,
    #[serde(rename = "after", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_after: WireText,
});
crate::wire_choices!(N_21_T_FsWriteBytesOutcome_f_operation, V0 => "create", V1 => "update");
crate::named_wire_record!(T_FsWriteBytesOutcome {
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: N_21_T_FsWriteBytesOutcome_f_operation,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: T_FsVersion,
});
crate::named_wire_record!(T_FsEditRequest {
    #[serde(rename = "oldString", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldString: WireText,
    #[serde(rename = "newString", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newString: WireText,
    #[serde(rename = "replaceAll", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_replaceAll: bool,
});
crate::named_wire_record!(T_FsEditOutcome {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: T_FsVersion,
    #[serde(rename = "before", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_before: WireText,
    #[serde(rename = "after", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_after: WireText,
});
crate::named_wire_record!(T_FsDeleteOutcome {
    #[serde(rename = "before", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_before: Nullable<WireText>,
});
pub type T_FsErrorCode = crate::contracts::port_types_abcc7d84842f::T_FsErrorCode;
crate::named_wire_record!(T_FsMoveSourceFailure {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: T_FsErrorCode,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::named_wire_record!(N_15_T_FsMoveOutcome_V0 {
    #[serde(rename = "sourceBefore", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceBefore: Nullable<WireText>,
    #[serde(rename = "destination", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_destination: T_FsWriteOutcome,
    #[serde(rename = "sourceDeleted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceDeleted: True,
});
crate::named_wire_record!(N_15_T_FsMoveOutcome_V1 {
    #[serde(rename = "sourceBefore", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceBefore: Nullable<WireText>,
    #[serde(rename = "destination", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_destination: T_FsWriteOutcome,
    #[serde(rename = "sourceDeleted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceDeleted: False,
    #[serde(rename = "sourceFailure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceFailure: T_FsMoveSourceFailure,
});
crate::tagged_wire_union!(T_FsMoveOutcome, "sourceDeleted", bool;
    V0(N_15_T_FsMoveOutcome_V0) => [true],
    V1(N_15_T_FsMoveOutcome_V1) => [false],
);
impl T_FsMoveOutcome {
    pub fn from_true(f_sourceBefore: Nullable<WireText>, f_destination: T_FsWriteOutcome) -> Self { Self::V0(N_15_T_FsMoveOutcome_V0 { f_sourceBefore, f_destination, f_sourceDeleted: crate::wire::LiteralBool::<true> }) }
    pub fn from_false(f_sourceBefore: Nullable<WireText>, f_destination: T_FsWriteOutcome, f_sourceFailure: T_FsMoveSourceFailure) -> Self { Self::V1(N_15_T_FsMoveOutcome_V1 { f_sourceBefore, f_destination, f_sourceDeleted: crate::wire::LiteralBool::<false>, f_sourceFailure }) }
}
