pub(super) const BEGIN: &[u16] = &[42, 42, 42, 32, 66, 101, 103, 105, 110, 32, 80, 97, 116, 99, 104];
pub(super) const END: &[u16] = &[42, 42, 42, 32, 69, 110, 100, 32, 80, 97, 116, 99, 104];
pub(super) const EOF: &[u16] = &[42, 42, 42, 32, 69, 110, 100, 32, 111, 102, 32, 70, 105, 108, 101];
pub(super) const MOVE: &[u16] = &[42, 42, 42, 32, 77, 111, 118, 101, 32, 116, 111, 58, 32];
pub(super) const ADD: &[u16] = &[42, 42, 42, 32, 65, 100, 100, 32, 70, 105, 108, 101, 58, 32];
pub(super) const DELETE: &[u16] = &[42, 42, 42, 32, 68, 101, 108, 101, 116, 101, 32, 70, 105, 108, 101, 58, 32];
pub(super) const UPDATE: &[u16] = &[42, 42, 42, 32, 85, 112, 100, 97, 116, 101, 32, 70, 105, 108, 101, 58, 32];
pub use crate::wire_records::port_types_8472331fd03d::{T_PatchOperation as PatchOperation, T_PatchHunk as PatchHunk, T_ApplyHunksResult as ApplyHunksResult, T_HunkApplyFailure as HunkApplyFailure};
pub(super) use crate::wire_records::port_types_8472331fd03d::{N_16_T_PatchOperation_V2 as Update, N_18_T_HunkApplyFailure_f_stage as SearchStage};
pub(super) fn normalize_unit(unit:u16) -> u16 {
    match unit {
        8208..=8213 | 8722 => 45,
        8216..=8219 => 39,
        8220..=8223 => 34,
        160 | 8194..=8202 | 8239 | 8287 | 12288 => 32,
        other => other,
    }
}
