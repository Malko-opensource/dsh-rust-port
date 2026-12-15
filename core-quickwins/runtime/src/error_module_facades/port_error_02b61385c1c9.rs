//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.
#![allow(non_snake_case, unused_imports)]
pub fn initialize(realm: &mut crate::error_classes::ErrorModuleBindings) {
    realm.literal("packages/experimental/worktree/src/error.ts", "WORKTREE_ERROR_CODES", crate::error_classes::port_error_02b61385c1c9::init_WORKTREE_ERROR_CODES);
}
pub fn C_WORKTREE_ERROR_CODES(realm: &mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    initialize(realm);
    realm.literal("packages/experimental/worktree/src/error.ts", "WORKTREE_ERROR_CODES", crate::error_classes::port_error_02b61385c1c9::init_WORKTREE_ERROR_CODES)
}
pub use crate::contracts::port_error_02b61385c1c9::T_WorktreeErrorCode as T_WorktreeErrorCode;
pub use crate::error_classes::port_error_02b61385c1c9::C_WorktreeError as C_WorktreeError;
pub use crate::error_classes::port_error_02b61385c1c9::WorktreeError as f_WorktreeError;
pub use crate::error_classes::port_error_02b61385c1c9::T_WorktreeError as T_WorktreeError;
