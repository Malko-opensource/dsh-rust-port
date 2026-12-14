#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_FileLockError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/util/atomic-write/src/index.ts", "FileLockError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, _cause| (args.len() == 1).then(|| FileLockError(&args[0])),
);
pub enum Tag_FileLockError {}
impl ClassTag for Tag_FileLockError { fn constructor() -> &'static NativeErrorConstructor { &C_FileLockError } }
pub type T_FileLockError<'a> = ClassInstance<'a, Tag_FileLockError>;
pub fn FileLockError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_FileLockError, true,
        join_text([WireText::from("atomic-write: timed out waiting for the writer lock at "), p0.clone()]), None,
        [
            ("code", Some(WireText::from("FILE_LOCK_TIMEOUT"))),
            ("name", Some(WireText::from("FileLockError"))),
            ("lockPath", Some(p0.clone())),
        ],
    )
}
