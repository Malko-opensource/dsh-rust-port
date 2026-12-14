#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_guard_ac63fff0d692::T_PluginToolErrorCode as PluginToolErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const PLUGIN_TOOL_ERROR_CODES: &[&str] = &["PLUGIN_TOOL_FAILED", "PLUGIN_TOOL_INVALID_RESULT"];
pub(crate) fn init_PLUGIN_TOOL_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(PLUGIN_TOOL_ERROR_CODES) }
pub static C_PluginToolError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/extensions/cordis-host-runner/src/guard.ts", "PluginToolError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| PluginToolError(&args[0], &args[1], cause)),
);
pub enum Tag_PluginToolError {}
impl ClassTag for Tag_PluginToolError { fn constructor() -> &'static NativeErrorConstructor { &C_PluginToolError } }
pub type T_PluginToolError<'a> = ClassInstance<'a, Tag_PluginToolError>;
pub fn PluginToolError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_PluginToolError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("PluginToolError"))),
        ],
    )
}
