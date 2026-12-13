#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_index_a3ca681f490c::T_CompactionTrigger as CompactionTrigger;
pub use crate::contracts::port_index_a3ca681f490c::T_ManualCompactionErrorCode as ManualCompactionErrorCode;
pub static C_ManualCompactionError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/compaction/compaction/src/index.ts", "ManualCompactionError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| ManualCompactionError(&args[0], &args[1], cause)),
);
pub enum Tag_ManualCompactionError {}
impl ClassTag for Tag_ManualCompactionError { fn constructor() -> &'static NativeErrorConstructor { &C_ManualCompactionError } }
pub type T_ManualCompactionError<'a> = ClassInstance<'a, Tag_ManualCompactionError>;
pub fn ManualCompactionError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_ManualCompactionError, false,
        p1.clone(), p2,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("ManualCompactionError"))),
        ],
    )
}
