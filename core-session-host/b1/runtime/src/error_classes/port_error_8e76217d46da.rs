#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_8e76217d46da::T_SkillErrorCode as SkillErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const SKILL_ERROR_CODES: &[&str] = &["SKILL_NOT_FOUND", "SKILL_NOT_MODEL_INVOCABLE", "SKILL_INVALID_DEFINITION", "SKILL_READ_FAILED"];
pub(crate) fn init_SKILL_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(SKILL_ERROR_CODES) }
pub static C_SkillError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/skill/skill/src/error.ts", "SkillError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| SkillError(&args[0], &args[1], cause)),
);
pub enum Tag_SkillError {}
impl ClassTag for Tag_SkillError { fn constructor() -> &'static NativeErrorConstructor { &C_SkillError } }
pub type T_SkillError<'a> = ClassInstance<'a, Tag_SkillError>;
pub fn SkillError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SkillError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SkillError"))),
        ],
    )
}
