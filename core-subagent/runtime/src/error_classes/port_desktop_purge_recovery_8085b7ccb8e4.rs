#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_DesktopPurgeExecutionError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "apps/desktop-publisher/src/desktop-purge-recovery.ts", "DesktopPurgeExecutionError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| DesktopPurgeExecutionError(&args[0])),
);
pub enum Tag_DesktopPurgeExecutionError {}
impl ClassTag for Tag_DesktopPurgeExecutionError { fn constructor() -> &'static NativeErrorConstructor { &C_DesktopPurgeExecutionError } }
pub type T_DesktopPurgeExecutionError<'a> = ClassInstance<'a, Tag_DesktopPurgeExecutionError>;
pub fn DesktopPurgeExecutionError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_DesktopPurgeExecutionError, false,
        join_text([WireText::from("website cache purge: "), p0.clone(), WireText::from("; inspect the task before manually rerunning")]), None,
        [
            ("status", Some(p0.clone())),
        ],
    )
}
