#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ModUnansweredError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/claude-code-mods/src/host-ops.ts", "ModUnansweredError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, _cause| (args.len() == 1).then(|| ModUnansweredError(&args[0])),
);
pub enum Tag_ModUnansweredError {}
impl ClassTag for Tag_ModUnansweredError { fn constructor() -> &'static NativeErrorConstructor { &C_ModUnansweredError } }
pub type T_ModUnansweredError<'a> = ClassInstance<'a, Tag_ModUnansweredError>;
pub fn ModUnansweredError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_ModUnansweredError, true,
        p0.clone(), None,
        [
            ("code", Some(WireText::from("MOD_UNANSWERED"))),
            ("name", Some(WireText::from("ModUnansweredError"))),
        ],
    )
}
