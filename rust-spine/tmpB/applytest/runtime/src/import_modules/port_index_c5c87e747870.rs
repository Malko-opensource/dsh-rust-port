//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_index_c5c87e747870::C_AuthorizationError as C_AuthorizationError;
pub use crate::error_classes::port_index_c5c87e747870::AuthorizationError as f_AuthorizationError;
pub use crate::wire_records::port_types_ce4368d107fe::T_AuthorizationEntry as T_AuthorizationEntry;
pub use crate::wire_records::port_types_ce4368d107fe::T_AuthorizationMethod as T_AuthorizationMethod;
pub use crate::wire_records::port_types_ce4368d107fe::T_AuthorizationNotice as T_AuthorizationNotice;
pub use crate::wire_records::port_types_ce4368d107fe::T_AuthorizationOutcome as T_AuthorizationOutcome;
pub use crate::wire_records::port_types_ce4368d107fe::T_AuthorizationPromptOption as T_AuthorizationPromptOption;
pub use crate::contracts::port_types_ce4368d107fe::T_AuthorizationSettlement as T_AuthorizationSettlement;
pub use crate::contracts::port_types_ce4368d107fe::T_AuthorizationStatus as T_AuthorizationStatus;
pub use crate::error_classes::port_index_c5c87e747870::T_AuthorizationError as T_AuthorizationError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
