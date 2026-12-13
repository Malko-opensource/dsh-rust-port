//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_apply_patch_output_13fb7ac43cad::C_PatchToolError as C_PatchToolError;
pub use crate::error_classes::port_apply_patch_output_13fb7ac43cad::PatchToolError as f_PatchToolError;
pub use crate::error_classes::port_apply_patch_output_13fb7ac43cad::T_PatchToolError as T_PatchToolError;
pub(crate) mod imports {
    pub use crate::error_classes::port_types_abcc7d84842f::C_FsError as C_FsError;
    pub use crate::error_classes::port_types_abcc7d84842f::FsError as f_FsError;
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
