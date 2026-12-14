//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_runtime_dc6debb91e83::C_GOAL_CHANGE_VERSION as C_GOAL_CHANGE_VERSION;
pub use crate::error_classes::port_runtime_dc6debb91e83::C_GoalError as C_GoalError;
pub use crate::error_classes::port_runtime_dc6debb91e83::GoalError as f_GoalError;
pub use crate::native_value_bodies::port_fold_25c529fced2b::f_goalChangeRef as f_goalChangeRef;
pub use crate::error_classes::port_runtime_dc6debb91e83::T_GoalError as T_GoalError;
pub use crate::wire_records::port_index_a08e322071af::T_Config as T_Config;
pub use crate::wire_records::port_index_a08e322071af::T_ResolvedConfig as T_ResolvedConfig;
pub use crate::wire_records::port_types_74a68c3e5545::T_GoalRef as T_GoalRef;
pub use crate::wire_records::port_types_74a68c3e5545::T_CreateGoalRequest as T_CreateGoalRequest;
pub use crate::wire_records::port_types_74a68c3e5545::T_CreateGoalResult as T_CreateGoalResult;
pub use crate::wire_records::port_types_74a68c3e5545::T_EditGoalRequest as T_EditGoalRequest;
pub use crate::contracts::port_types_74a68c3e5545::T_GoalPhase as T_GoalPhase;
pub use crate::wire_records::port_types_74a68c3e5545::T_GoalBlockReason as T_GoalBlockReason;
pub use crate::wire_records::port_types_74a68c3e5545::T_GoalSnapshot as T_GoalSnapshot;
pub use crate::contracts::port_types_74a68c3e5545::T_GoalActivation as T_GoalActivation;
pub use crate::wire_records::port_types_74a68c3e5545::T_GoalActivationChanged as T_GoalActivationChanged;
pub use crate::wire_records::port_types_74a68c3e5545::T_GoalView as T_GoalView;
pub use crate::wire_records::port_types_74a68c3e5545::T_GoalProjection as T_GoalProjection;
pub use crate::wire_records::port_types_74a68c3e5545::T_GoalProjectionState as T_GoalProjectionState;
pub use crate::contracts::port_domain_0ade74854804::T_GoalOperation as T_GoalOperation;
pub use crate::wire_records::port_domain_0ade74854804::T_GoalClearChangeMeta as T_GoalClearChangeMeta;
pub use crate::wire_records::port_domain_0ade74854804::T_GoalMessageSource as T_GoalMessageSource;
pub use crate::wire_records::port_domain_0ade74854804::T_FoldedGoal as T_FoldedGoal;
pub use crate::wire_records::port_domain_0ade74854804::T_GoalChanged as T_GoalChanged;
pub use crate::contracts::port_domain_0ade74854804::T_GoalErrorCode as T_GoalErrorCode;
pub(crate) mod imports {
    pub use crate::native_value_bodies::port_fold_25c529fced2b::f_goalChangeRef as f_goalChangeRef;
    pub use crate::scalar_declarations::port_runtime_dc6debb91e83::C_GOAL_CHANGE_VERSION as C_GOAL_CHANGE_VERSION;
    pub use crate::error_classes::port_runtime_dc6debb91e83::C_GoalError as C_GoalError;
    pub use crate::error_classes::port_runtime_dc6debb91e83::GoalError as f_GoalError;
}
