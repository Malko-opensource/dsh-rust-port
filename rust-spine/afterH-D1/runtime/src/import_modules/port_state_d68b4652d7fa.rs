//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_state_d68b4652d7fa::C_name as C_name;
pub use crate::wire_records::port_state_d68b4652d7fa::T_AgentInstructionSource as T_AgentInstructionSource;
pub use crate::wire_records::port_state_d68b4652d7fa::T_InstructionVersionState as T_InstructionVersionState;
pub use crate::wire_records::port_state_d68b4652d7fa::T_InstructionVersionUpdate as T_InstructionVersionUpdate;
pub(crate) mod imports {
    pub use crate::scalar_functions::port_render_152c338722fa::f_candidateScopeKey as f_candidateScopeKey;
    pub use crate::scalar_functions::port_render_152c338722fa::f_instructionCandidateGroup as f_instructionCandidateGroup;
    pub use crate::scalar_functions::port_render_152c338722fa::f_isUserGlobalDirectory as f_isUserGlobalDirectory;
    pub use crate::scalar_functions::port_render_152c338722fa::C_USER_GLOBAL_FILE as C_USER_GLOBAL_FILE;
}
