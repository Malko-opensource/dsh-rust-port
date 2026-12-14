//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_projection_87737ab7eb5c::C_CREATED_RECORD as C_CREATED_RECORD;
pub use crate::error_module_facades::port_error_02b61385c1c9::C_WorktreeError as C_WorktreeError;
pub use crate::error_classes::port_error_02b61385c1c9::WorktreeError as f_WorktreeError;
pub use crate::wire_records::port_types_8600227458c9::T_CreatedWorktree as T_CreatedWorktree;
pub use crate::contracts::port_types_8600227458c9::T_CreateWorktreePhase as T_CreateWorktreePhase;
pub use crate::wire_records::port_types_8600227458c9::T_CreateWorktreeRequest as T_CreateWorktreeRequest;
pub use crate::wire_records::port_types_8600227458c9::T_EnteredWorktree as T_EnteredWorktree;
pub use crate::wire_records::port_types_8600227458c9::T_EnterWorktreeRequest as T_EnterWorktreeRequest;
pub use crate::wire_records::port_types_8600227458c9::T_RestoredWorktree as T_RestoredWorktree;
pub use crate::wire_records::port_types_8600227458c9::T_RestoreWorktreeRequest as T_RestoreWorktreeRequest;
pub use crate::wire_records::port_types_8600227458c9::T_WorktreeCleanup as T_WorktreeCleanup;
pub use crate::wire_records::port_types_8600227458c9::T_WorktreeCreation as T_WorktreeCreation;
pub use crate::wire_records::port_projection_87737ab7eb5c::T_WorktreeProjectionState as T_WorktreeProjectionState;
pub use crate::error_module_facades::port_error_02b61385c1c9::T_WorktreeError as T_WorktreeError;
pub use crate::error_module_facades::port_error_02b61385c1c9::T_WorktreeErrorCode as T_WorktreeErrorCode;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
    pub use crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS as C_MAX_TIMER_DELAY_MS;
    pub use crate::error_module_facades::port_error_02b61385c1c9::C_WorktreeError as C_WorktreeError;
    pub use crate::error_classes::port_error_02b61385c1c9::WorktreeError as f_WorktreeError;
    pub fn C_PREPARE_DIRECTORY(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/worktree/src/directory.ts").expect("generated module")["PREPARE_DIRECTORY"].clone()
    }
    pub use crate::scalar_declarations::port_projection_87737ab7eb5c::C_CREATED_RECORD as C_CREATED_RECORD;
    pub use crate::scalar_declarations::port_projection_87737ab7eb5c::C_ENTERED_RECORD as C_ENTERED_RECORD;
}
