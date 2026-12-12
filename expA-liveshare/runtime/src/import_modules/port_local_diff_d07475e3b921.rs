//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_local_diff_d07475e3b921::C_DiffTooLarge as C_DiffTooLarge;
pub use crate::error_classes::port_local_diff_d07475e3b921::DiffTooLarge as f_DiffTooLarge;
pub use crate::error_classes::port_local_diff_d07475e3b921::C_FilterConfigError as C_FilterConfigError;
pub use crate::error_classes::port_local_diff_d07475e3b921::FilterConfigError as f_FilterConfigError;
pub use crate::error_classes::port_local_diff_d07475e3b921::C_NoForkPoint as C_NoForkPoint;
pub use crate::error_classes::port_local_diff_d07475e3b921::NoForkPoint as f_NoForkPoint;
pub use crate::error_classes::port_local_diff_d07475e3b921::C_BaseMissing as C_BaseMissing;
pub use crate::error_classes::port_local_diff_d07475e3b921::BaseMissing as f_BaseMissing;
pub use crate::error_classes::port_local_diff_d07475e3b921::C_HeadMissing as C_HeadMissing;
pub use crate::error_classes::port_local_diff_d07475e3b921::HeadMissing as f_HeadMissing;
pub use crate::error_classes::port_local_diff_d07475e3b921::C_CommitsMissing as C_CommitsMissing;
pub use crate::error_classes::port_local_diff_d07475e3b921::CommitsMissing as f_CommitsMissing;
pub use crate::error_classes::port_local_diff_d07475e3b921::C_CommitsNotLinear as C_CommitsNotLinear;
pub use crate::error_classes::port_local_diff_d07475e3b921::CommitsNotLinear as f_CommitsNotLinear;
pub use crate::wire_records::port_local_diff_d07475e3b921::T_DiffConfig as T_DiffConfig;
pub use crate::wire_records::port_local_diff_d07475e3b921::T_ForkPoint as T_ForkPoint;
pub use crate::error_classes::port_local_diff_d07475e3b921::T_DiffTooLarge as T_DiffTooLarge;
pub use crate::error_classes::port_local_diff_d07475e3b921::T_FilterConfigError as T_FilterConfigError;
pub use crate::error_classes::port_local_diff_d07475e3b921::T_NoForkPoint as T_NoForkPoint;
pub use crate::error_classes::port_local_diff_d07475e3b921::T_BaseMissing as T_BaseMissing;
pub use crate::error_classes::port_local_diff_d07475e3b921::T_HeadMissing as T_HeadMissing;
pub use crate::error_classes::port_local_diff_d07475e3b921::T_CommitsMissing as T_CommitsMissing;
pub use crate::error_classes::port_local_diff_d07475e3b921::T_CommitsNotLinear as T_CommitsNotLinear;
pub use crate::wire_records::port_local_diff_d07475e3b921::T_SessionHead as T_SessionHead;
pub(crate) mod imports {
    pub use crate::error_classes::port_types_abcc7d84842f::C_FsError as C_FsError;
    pub use crate::error_classes::port_types_abcc7d84842f::FsError as f_FsError;
    pub use crate::error_classes::port_git_67ab99bcec60::C_GitOutputTooLarge as C_GitOutputTooLarge;
    pub use crate::error_classes::port_git_67ab99bcec60::GitOutputTooLarge as f_GitOutputTooLarge;
    pub use crate::scalar_declarations::port_layers_3e0fc1ae7997::C_ATTRIBUTES_PATH as C_ATTRIBUTES_PATH;
}
