//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_3ede261ad6b1::C_name as C_name;
pub use crate::error_module_facades::port_error_2075a32353ae::T_OfficeToolErrorCode as T_OfficeToolErrorCode;
pub use crate::wire_records::port_index_3ede261ad6b1::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::error_classes::port_error_713e480fd4f9::C_AttachmentError as C_AttachmentError;
    pub use crate::error_classes::port_error_713e480fd4f9::AttachmentError as f_AttachmentError;
    pub use crate::error_classes::port_types_abcc7d84842f::C_FsError as C_FsError;
    pub use crate::error_classes::port_types_abcc7d84842f::FsError as f_FsError;
    pub use crate::error_classes::port_error_876482762cf7::C_SubagentError as C_SubagentError;
    pub use crate::error_classes::port_error_876482762cf7::SubagentError as f_SubagentError;
    pub use crate::error_module_facades::port_errors_c0d2458ab633::C_OfficeKitError as C_OfficeKitError;
    pub use crate::error_classes::port_errors_c0d2458ab633::OfficeKitError as f_OfficeKitError;
    pub use crate::error_module_facades::port_error_2075a32353ae::C_OFFICE_KIT_FAILURE_CODES as C_OFFICE_KIT_FAILURE_CODES;
    pub use crate::error_module_facades::port_error_2075a32353ae::C_OfficeToolError as C_OfficeToolError;
    pub use crate::error_classes::port_error_2075a32353ae::OfficeToolError as f_OfficeToolError;
}
