#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_types_abcc7d84842f::T_FsErrorCode as FsErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const FS_ERROR_CODES: &[&str] = &["FS_NOT_FOUND", "FS_NOT_DIRECTORY", "FS_NOT_TEXT", "FS_NOT_REGULAR_FILE", "FS_TOO_LARGE", "FS_PERMISSION_DENIED", "FS_SANDBOX_DENIED", "FS_IO_ERROR", "FS_STALE_VERSION", "FS_NOT_OBSERVED", "FS_AMBIGUOUS_EDIT", "FS_EDIT_NOT_FOUND", "FS_ABORTED", "FS_PATCH_MISMATCH", "FS_SAME_TARGET", "FS_ALREADY_EXISTS"];
pub(crate) fn init_FS_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(FS_ERROR_CODES) }
pub static C_FsError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/fs/fs/src/types.ts", "FsError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| FsError(&args[0], &args[1], cause)),
);
pub enum Tag_FsError {}
impl ClassTag for Tag_FsError { fn constructor() -> &'static NativeErrorConstructor { &C_FsError } }
pub type T_FsError<'a> = ClassInstance<'a, Tag_FsError>;
pub fn FsError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_FsError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("FsError"))),
        ],
    )
}
