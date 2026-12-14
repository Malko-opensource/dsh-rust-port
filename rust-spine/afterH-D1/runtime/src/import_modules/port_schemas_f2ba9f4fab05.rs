//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_schemas_f2ba9f4fab05::C_MAX_BYTE_WRITE_BYTES as C_MAX_BYTE_WRITE_BYTES;
pub use crate::scalar_functions::port_schemas_f2ba9f4fab05::f_outputSnapshotFrameLimit as f_outputSnapshotFrameLimit;
pub use crate::brands::port_schemas_f2ba9f4fab05::T_SshProcessId as T_SshProcessId;
pub use crate::brands::port_schemas_f2ba9f4fab05::T_SshTextStreamId as T_SshTextStreamId;
pub(crate) mod imports {
    pub fn C_FS_ERROR_CODES(realm:&mut crate::error_classes::ErrorModuleBindings) -> crate::data_values::Value {
        realm.literal("packages/fs/fs/src/types.ts", "FS_ERROR_CODES", crate::error_classes::port_types_abcc7d84842f::init_FS_ERROR_CODES)
    }
    pub use crate::scalar_declarations::port_protocol_38d84a067340::C_SSH_PROTOCOL_VERSION as C_SSH_PROTOCOL_VERSION;
}
