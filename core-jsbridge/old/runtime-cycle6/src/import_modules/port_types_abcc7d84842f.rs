//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::brands::port_types_abcc7d84842f::f_FsTargetKey as f_FsTargetKey;
pub use crate::brands::port_types_abcc7d84842f::f_FsVersion as f_FsVersion;
pub fn C_FS_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
    realm.literal("packages/fs/fs/src/types.ts", "FS_ERROR_CODES", crate::error_classes::port_types_abcc7d84842f::init_FS_ERROR_CODES)
}
pub use crate::error_classes::port_types_abcc7d84842f::C_FsError as C_FsError;
pub use crate::error_classes::port_types_abcc7d84842f::FsError as f_FsError;
pub use crate::brands::port_types_abcc7d84842f::T_FsTargetKey as T_FsTargetKey;
pub use crate::brands::port_types_abcc7d84842f::T_FsVersion as T_FsVersion;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsObservation as T_FsObservation;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsTarget as T_FsTarget;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsInfo as T_FsInfo;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsPathInfo as T_FsPathInfo;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsDirEntry as T_FsDirEntry;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsWriteIntent as T_FsWriteIntent;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsWriteOutcome as T_FsWriteOutcome;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsWriteBytesOutcome as T_FsWriteBytesOutcome;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsEditRequest as T_FsEditRequest;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsEditOutcome as T_FsEditOutcome;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsDeleteOutcome as T_FsDeleteOutcome;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsMoveSourceFailure as T_FsMoveSourceFailure;
pub use crate::wire_records::port_types_abcc7d84842f::T_FsMoveOutcome as T_FsMoveOutcome;
pub use crate::contracts::port_types_abcc7d84842f::T_FsErrorCode as T_FsErrorCode;
pub use crate::error_classes::port_types_abcc7d84842f::T_FsError as T_FsError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
