#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_task_graph_f0af4548467c::T_TeamTaskGraphViolation as TeamTaskGraphViolation;
pub static C_TeamTaskGraphError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/team/agent-team/src/task-graph.ts", "TeamTaskGraphError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| TeamTaskGraphError(&args[0], &args[1])),
);
pub enum Tag_TeamTaskGraphError {}
impl ClassTag for Tag_TeamTaskGraphError { fn constructor() -> &'static NativeErrorConstructor { &C_TeamTaskGraphError } }
pub type T_TeamTaskGraphError<'a> = ClassInstance<'a, Tag_TeamTaskGraphError>;
pub fn TeamTaskGraphError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_TeamTaskGraphError, false,
        p0.clone(), None,
        [
            ("violation", Some(p1.clone())),
            ("name", Some(WireText::from("TeamTaskGraphError"))),
        ],
    )
}
