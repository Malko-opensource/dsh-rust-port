#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ToolRegistryUnavailableError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/core/tools/src/registry.ts", "ToolRegistryUnavailableError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, _cause| (args.len() == 0).then(|| ToolRegistryUnavailableError()),
);
pub enum Tag_ToolRegistryUnavailableError {}
impl ClassTag for Tag_ToolRegistryUnavailableError { fn constructor() -> &'static NativeErrorConstructor { &C_ToolRegistryUnavailableError } }
pub type T_ToolRegistryUnavailableError<'a> = ClassInstance<'a, Tag_ToolRegistryUnavailableError>;
pub fn ToolRegistryUnavailableError() -> NativeError {
    NativeError::registered(
        &C_ToolRegistryUnavailableError, true,
        WireText::from("The selected tool registry is unavailable. Load a native or PTC tool registry in this composition before running the agent."), None,
        [
            ("code", Some(WireText::from("TOOL_REGISTRY_UNAVAILABLE"))),
            ("name", Some(WireText::from("ToolRegistryUnavailableError"))),
        ],
    )
}
