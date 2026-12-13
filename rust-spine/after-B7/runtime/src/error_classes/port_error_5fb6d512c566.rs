#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_TeamError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/team/agent-team/src/error.ts", "TeamError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| TeamError(&args[0], &args[1], cause)),
);
pub enum Tag_TeamError {}
impl ClassTag for Tag_TeamError { fn constructor() -> &'static NativeErrorConstructor { &C_TeamError } }
pub type T_TeamError<'a> = ClassInstance<'a, Tag_TeamError>;
pub fn TeamError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_TeamError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("TeamError"))),
        ],
    )
}
