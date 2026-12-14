//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_STAGEHAND_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/experimental/browser-use-stagehand-native/src/error.ts", "STAGEHAND_ERROR_CODES", crate::error_classes::port_error_0773ec3d6000::init_STAGEHAND_ERROR_CODES)
}
pub use crate::error_classes::port_error_0773ec3d6000::C_StagehandError as C_StagehandError;
pub use crate::error_classes::port_error_0773ec3d6000::StagehandError as f_StagehandError;
pub use crate::error_classes::port_error_0773ec3d6000::C_StagehandDrainError as C_StagehandDrainError;
pub use crate::error_classes::port_error_0773ec3d6000::StagehandDrainError as f_StagehandDrainError;
pub use crate::contracts::port_error_0773ec3d6000::T_StagehandErrorCode as T_StagehandErrorCode;
pub use crate::error_classes::port_error_0773ec3d6000::T_StagehandError as T_StagehandError;
pub use crate::error_classes::port_error_0773ec3d6000::T_StagehandDrainError as T_StagehandDrainError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
