//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_state_d68b4652d7fa::C_name as C_name;
pub use crate::wire_records::port_config_8c91567298d7::T_Config as T_Config;
pub use crate::wire_records::port_files_4b104e93cafb::T_InstructionFile as T_InstructionFile;
pub use crate::wire_records::port_files_4b104e93cafb::T_LoadedInstructionFile as T_LoadedInstructionFile;
pub use crate::wire_records::port_render_152c338722fa::T_RenderedAgentInstructions as T_RenderedAgentInstructions;
pub use crate::wire_records::port_render_152c338722fa::T_TruncatedInstruction as T_TruncatedInstruction;
pub(crate) mod imports {
    pub use crate::scalar_functions::port_render_152c338722fa::f_instructionCandidateGroup as f_instructionCandidateGroup;
}
