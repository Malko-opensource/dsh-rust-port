#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_2152d335995f::T_PluginManagerErrorCode as PluginManagerErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const PLUGIN_MANAGER_ERROR_CODES: &[&str] = &["PLUGIN_MANAGER_PROFILE_READ_FAILED", "PLUGIN_MANAGER_UNAVAILABLE"];
pub(crate) fn init_PLUGIN_MANAGER_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(PLUGIN_MANAGER_ERROR_CODES) }
pub static C_PluginManagerError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/boot/plugin-manager/src/error.ts", "PluginManagerError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| PluginManagerError(&args[0], &args[1], cause)),
);
pub enum Tag_PluginManagerError {}
impl ClassTag for Tag_PluginManagerError { fn constructor() -> &'static NativeErrorConstructor { &C_PluginManagerError } }
pub type T_PluginManagerError<'a> = ClassInstance<'a, Tag_PluginManagerError>;
pub fn PluginManagerError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_PluginManagerError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("PluginManagerError"))),
        ],
    )
}
