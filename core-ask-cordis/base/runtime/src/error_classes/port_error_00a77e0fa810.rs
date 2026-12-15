#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_00a77e0fa810::T_PluginMarketErrorCode as PluginMarketErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const PLUGIN_MARKET_ERROR_CODES: &[&str] = &["PLUGIN_MARKET_INDEX_NOT_FOUND", "PLUGIN_MARKET_INVALID_INDEX_URL", "PLUGIN_MARKET_FETCH_FAILED", "PLUGIN_MARKET_INVALID_INDEX", "PLUGIN_MARKET_PLUGIN_NOT_FOUND", "PLUGIN_MARKET_FAILED"];
pub(crate) fn init_PLUGIN_MARKET_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(PLUGIN_MARKET_ERROR_CODES) }
pub static C_PluginMarketError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/boot/plugin-market/src/error.ts", "PluginMarketError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| PluginMarketError(&args[0], &args[1], cause)),
);
pub enum Tag_PluginMarketError {}
impl ClassTag for Tag_PluginMarketError { fn constructor() -> &'static NativeErrorConstructor { &C_PluginMarketError } }
pub type T_PluginMarketError<'a> = ClassInstance<'a, Tag_PluginMarketError>;
pub fn PluginMarketError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_PluginMarketError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("PluginMarketError"))),
        ],
    )
}
