//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_PLUGIN_TOOL_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/extensions/cordis-host-runner/src/guard.ts", "PLUGIN_TOOL_ERROR_CODES", crate::error_classes::port_guard_ac63fff0d692::init_PLUGIN_TOOL_ERROR_CODES)
}
pub use crate::error_classes::port_guard_ac63fff0d692::C_PluginToolError as C_PluginToolError;
pub use crate::error_classes::port_guard_ac63fff0d692::PluginToolError as f_PluginToolError;
pub use crate::native_predicates::port_guard_ac63fff0d692::f_isPlugin as f_isPlugin;
pub use crate::native_value_bodies::port_guard_ac63fff0d692::f_pluginName as f_pluginName;
pub use crate::contracts::port_guard_ac63fff0d692::T_PluginToolErrorCode as T_PluginToolErrorCode;
pub use crate::error_classes::port_guard_ac63fff0d692::T_PluginToolError as T_PluginToolError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
