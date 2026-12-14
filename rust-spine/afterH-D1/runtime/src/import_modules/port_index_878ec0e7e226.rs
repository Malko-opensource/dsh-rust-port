//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_error_7112e0dfffc3::C_TerminalError as C_TerminalError;
pub use crate::error_classes::port_error_7112e0dfffc3::TerminalError as f_TerminalError;
pub use crate::wire_records::port_index_878ec0e7e226::T_TerminalSessionId as T_TerminalSessionId;
pub use crate::wire_records::port_types_9acae1219813::T_TerminalReadRequest as T_TerminalReadRequest;
pub use crate::wire_records::port_types_9acae1219813::T_TerminalReadResult as T_TerminalReadResult;
pub use crate::wire_records::port_types_9acae1219813::T_TerminalSendRead as T_TerminalSendRead;
pub use crate::contracts::port_types_9acae1219813::T_TerminalSignal as T_TerminalSignal;
pub use crate::wire_records::port_types_9acae1219813::T_TerminalSignalResult as T_TerminalSignalResult;
pub use crate::wire_records::port_types_9acae1219813::T_TerminalSpawnRequest as T_TerminalSpawnRequest;
pub use crate::contracts::port_types_9acae1219813::T_TerminalWaitReason as T_TerminalWaitReason;
pub use crate::error_classes::port_error_7112e0dfffc3::T_TerminalError as T_TerminalError;
pub use crate::contracts::port_error_7112e0dfffc3::T_TerminalErrorCode as T_TerminalErrorCode;
pub(crate) mod imports {
    pub use crate::error_classes::port_error_7112e0dfffc3::C_TerminalError as C_TerminalError;
    pub use crate::error_classes::port_error_7112e0dfffc3::TerminalError as f_TerminalError;
}
