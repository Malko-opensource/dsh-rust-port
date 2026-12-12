//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_5bd024c46633::C_CONFIGURED_AGENT_IDENTITIES_KEY as C_CONFIGURED_AGENT_IDENTITIES_KEY;
pub use crate::wire_records::port_index_5bd024c46633::T_LauncherAgentIdentity as T_LauncherAgentIdentity;
pub(crate) mod imports {
    pub use crate::error_classes::port_errors_9433e41f428d::C_SessionPersistenceNotFoundError as C_SessionPersistenceNotFoundError;
    pub use crate::error_classes::port_errors_9433e41f428d::SessionPersistenceNotFoundError as f_SessionPersistenceNotFoundError;
}
