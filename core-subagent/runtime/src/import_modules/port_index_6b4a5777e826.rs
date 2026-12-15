//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::brands::port_brand_dd6afa013d00::f_CommandDefinitionId as f_CommandDefinitionId;
pub use crate::brands::port_brand_dd6afa013d00::f_CommandId as f_CommandId;
pub use crate::scalar_declarations::port_index_6b4a5777e826::C_name as C_name;
pub use crate::brands::port_brand_dd6afa013d00::T_CommandDefinitionId as T_CommandDefinitionId;
pub use crate::brands::port_brand_dd6afa013d00::T_CommandId as T_CommandId;
pub use crate::wire_records::port_index_6b4a5777e826::T_ParsedCommand as T_ParsedCommand;
pub use crate::wire_records::port_types_eb6a68602047::T_CommandSubmitAttachment as T_CommandSubmitAttachment;
pub use crate::wire_records::port_types_eb6a68602047::T_CommandInputDescriptor as T_CommandInputDescriptor;
pub use crate::wire_records::port_types_eb6a68602047::T_CommandResult as T_CommandResult;
pub use crate::wire_records::port_types_eb6a68602047::T_CommandExecution as T_CommandExecution;
pub use crate::wire_records::port_types_eb6a68602047::T_CommandDescriptor as T_CommandDescriptor;
pub use crate::wire_records::port_types_eb6a68602047::T_CommandSourceMap as T_CommandSourceMap;
pub(crate) mod imports {
    pub use crate::error_classes::port_error_713e480fd4f9::C_AttachmentError as C_AttachmentError;
    pub use crate::error_classes::port_error_713e480fd4f9::AttachmentError as f_AttachmentError;
}
