//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_PLUGIN_MANAGER_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/boot/plugin-manager/src/error.ts", "PLUGIN_MANAGER_ERROR_CODES", crate::error_classes::port_error_2152d335995f::init_PLUGIN_MANAGER_ERROR_CODES)
}
pub use crate::error_classes::port_error_2152d335995f::C_PluginManagerError as C_PluginManagerError;
pub use crate::error_classes::port_error_2152d335995f::PluginManagerError as f_PluginManagerError;
pub use crate::contracts::port_error_2152d335995f::T_PluginManagerErrorCode as T_PluginManagerErrorCode;
pub use crate::error_classes::port_error_2152d335995f::T_PluginManagerError as T_PluginManagerError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
pub fn f_readProfileState<T>(read: impl FnOnce() -> Result<T, crate::native_callback_exception::CallbackException>) -> Result<T, crate::native_callback_exception::CallbackException> {
    match read() {
        Ok(value) => Ok(value),
        Err(error) => {
            let mut message = crate::wire::WireText(vec![112,108,117,103,105,110,45,109,97,110,97,103,101,114,58,32,102,97,105,108,101,100,32,116,111,32,114,101,97,100,32,116,104,101,32,112,114,111,102,105,108,101,58,32]);
            message.0.extend(error.template_message()?.0);
            Err(crate::native_callback_exception::CallbackException::from_native(crate::error_classes::port_error_2152d335995f::PluginManagerError(&message, &crate::wire::WireText(vec![80,76,85,71,73,78,95,77,65,78,65,71,69,82,95,80,82,79,70,73,76,69,95,82,69,65,68,95,70,65,73,76,69,68]), Some(error.into_cause()))))
        }
    }
}
