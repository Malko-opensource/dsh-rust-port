//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/skill/tool-workspace-dependencies/src/error.ts", "WORKSPACE_DEPENDENCY_ERROR_CODES", crate::error_classes::port_error_78d2b4473c8e::init_WORKSPACE_DEPENDENCY_ERROR_CODES);
}
pub fn C_WORKSPACE_DEPENDENCY_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/skill/tool-workspace-dependencies/src/error.ts", "WORKSPACE_DEPENDENCY_ERROR_CODES", crate::error_classes::port_error_78d2b4473c8e::init_WORKSPACE_DEPENDENCY_ERROR_CODES)
}
pub use crate::contracts::port_error_78d2b4473c8e::T_WorkspaceDependencyErrorCode as T_WorkspaceDependencyErrorCode;
pub use crate::error_classes::port_error_78d2b4473c8e::C_WorkspaceDependencyError as C_WorkspaceDependencyError;
pub use crate::error_classes::port_error_78d2b4473c8e::WorkspaceDependencyError as f_WorkspaceDependencyError;
pub use crate::error_classes::port_error_78d2b4473c8e::T_WorkspaceDependencyError as T_WorkspaceDependencyError;
