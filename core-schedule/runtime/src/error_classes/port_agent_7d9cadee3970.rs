#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_agent_7d9cadee3970::T_AgentTerminalErrorCode as AgentTerminalErrorCode;
pub static C_AgentTerminalError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/api/terminal-controller/src/agent.ts", "AgentTerminalError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| AgentTerminalError(&args[0], &args[1])),
);
pub enum Tag_AgentTerminalError {}
impl ClassTag for Tag_AgentTerminalError { fn constructor() -> &'static NativeErrorConstructor { &C_AgentTerminalError } }
pub type T_AgentTerminalError<'a> = ClassInstance<'a, Tag_AgentTerminalError>;
pub fn AgentTerminalError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_AgentTerminalError, false,
        p1.clone(), None,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("AgentTerminalError"))),
        ],
    )
}
