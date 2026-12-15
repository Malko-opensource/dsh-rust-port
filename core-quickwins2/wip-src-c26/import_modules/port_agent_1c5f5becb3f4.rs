//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_agent_1c5f5becb3f4::C_ApiSessionNotFound as C_ApiSessionNotFound;
pub use crate::error_classes::port_agent_1c5f5becb3f4::ApiSessionNotFound as f_ApiSessionNotFound;
pub use crate::error_classes::port_agent_1c5f5becb3f4::C_ApiSessionSubagentOwnership as C_ApiSessionSubagentOwnership;
pub use crate::error_classes::port_agent_1c5f5becb3f4::ApiSessionSubagentOwnership as f_ApiSessionSubagentOwnership;
pub use crate::error_classes::port_agent_1c5f5becb3f4::C_ApiSessionPresetConflict as C_ApiSessionPresetConflict;
pub use crate::error_classes::port_agent_1c5f5becb3f4::ApiSessionPresetConflict as f_ApiSessionPresetConflict;
pub use crate::native_predicates::port_agent_1c5f5becb3f4::f_hasApiSessionSubagentOwner as f_hasApiSessionSubagentOwner;
pub use crate::error_classes::port_agent_1c5f5becb3f4::T_ApiSessionNotFound as T_ApiSessionNotFound;
pub use crate::error_classes::port_agent_1c5f5becb3f4::T_ApiSessionSubagentOwnership as T_ApiSessionSubagentOwnership;
pub use crate::error_classes::port_agent_1c5f5becb3f4::T_ApiSessionPresetConflict as T_ApiSessionPresetConflict;
pub(crate) mod imports {
    pub use crate::error_classes::port_config_d269ecbeb651::C_SessionQueryError as C_SessionQueryError;
    pub use crate::error_classes::port_config_d269ecbeb651::SessionQueryError as f_SessionQueryError;
}
