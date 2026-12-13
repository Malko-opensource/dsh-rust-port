//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_SANDBOX_ESCALATION_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/sandbox/sandbox/src/escalation.ts", "SANDBOX_ESCALATION_ERROR_CODES", crate::error_classes::port_escalation_c790d1278552::init_SANDBOX_ESCALATION_ERROR_CODES)
}
pub use crate::error_classes::port_escalation_c790d1278552::C_SandboxEscalationError as C_SandboxEscalationError;
pub use crate::error_classes::port_escalation_c790d1278552::SandboxEscalationError as f_SandboxEscalationError;
pub use crate::scalar_functions::port_escalation_c790d1278552::f_escalationHintMarker as f_escalationHintMarker;
pub use crate::record_functions::port_escalation_c790d1278552::f_sandboxDenialMarker as f_sandboxDenialMarker;
pub use crate::scalar_functions::port_escalation_c790d1278552::f_sandboxPermissionsDescription as f_sandboxPermissionsDescription;
pub use crate::scalar_declarations::port_index_445cce11aec6::C_SANDBOX_UNAVAILABLE as C_SANDBOX_UNAVAILABLE;
pub fn C_SANDBOX_PREPARATION_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/sandbox/sandbox/src/index.ts", "SANDBOX_PREPARATION_ERROR_CODES", crate::error_classes::port_index_445cce11aec6::init_SANDBOX_PREPARATION_ERROR_CODES)
}
pub use crate::error_classes::port_index_445cce11aec6::C_SandboxPreparationError as C_SandboxPreparationError;
pub use crate::error_classes::port_index_445cce11aec6::SandboxPreparationError as f_SandboxPreparationError;
pub use crate::error_classes::port_escalation_c790d1278552::T_SandboxEscalationError as T_SandboxEscalationError;
pub use crate::contracts::port_escalation_c790d1278552::T_EscalationOutcome as T_EscalationOutcome;
pub use crate::wire_records::port_escalation_c790d1278552::T_EscalationRequest as T_EscalationRequest;
pub use crate::contracts::port_escalation_c790d1278552::T_SandboxEscalationErrorCode as T_SandboxEscalationErrorCode;
pub use crate::contracts::port_index_445cce11aec6::T_SandboxMode as T_SandboxMode;
pub use crate::wire_records::port_index_445cce11aec6::T_SandboxExecutionPolicy as T_SandboxExecutionPolicy;
pub use crate::contracts::port_index_445cce11aec6::T_SandboxEnforcement as T_SandboxEnforcement;
pub use crate::wire_records::port_index_445cce11aec6::T_RunnerFailureRule as T_RunnerFailureRule;
pub use crate::wire_records::port_index_445cce11aec6::T_ConfinedArgv as T_ConfinedArgv;
pub use crate::contracts::port_index_445cce11aec6::T_SandboxPreparationErrorCode as T_SandboxPreparationErrorCode;
pub use crate::error_classes::port_index_445cce11aec6::T_SandboxPreparationError as T_SandboxPreparationError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
