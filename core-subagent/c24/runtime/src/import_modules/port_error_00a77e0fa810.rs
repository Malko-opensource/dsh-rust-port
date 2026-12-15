//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_PLUGIN_MARKET_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/boot/plugin-market/src/error.ts", "PLUGIN_MARKET_ERROR_CODES", crate::error_classes::port_error_00a77e0fa810::init_PLUGIN_MARKET_ERROR_CODES)
}
pub use crate::error_classes::port_error_00a77e0fa810::C_PluginMarketError as C_PluginMarketError;
pub use crate::error_classes::port_error_00a77e0fa810::PluginMarketError as f_PluginMarketError;
pub use crate::contracts::port_error_00a77e0fa810::T_PluginMarketErrorCode as T_PluginMarketErrorCode;
pub use crate::error_classes::port_error_00a77e0fa810::T_PluginMarketError as T_PluginMarketError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
