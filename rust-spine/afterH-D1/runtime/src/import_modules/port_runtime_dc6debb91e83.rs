//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_runtime_dc6debb91e83::C_GOAL_CHANGE_VERSION as C_GOAL_CHANGE_VERSION;
pub use crate::error_classes::port_runtime_dc6debb91e83::C_GoalError as C_GoalError;
pub use crate::error_classes::port_runtime_dc6debb91e83::GoalError as f_GoalError;
pub use crate::error_classes::port_runtime_dc6debb91e83::T_GoalError as T_GoalError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
