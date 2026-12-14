//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_classes::port_types_d7466113a74f::C_WebError as C_WebError;
pub use crate::error_classes::port_types_d7466113a74f::WebError as f_WebError;
pub use crate::wire_records::port_types_d7466113a74f::T_WebSearchRequest as T_WebSearchRequest;
pub use crate::wire_records::port_types_d7466113a74f::T_WebSearchResult as T_WebSearchResult;
pub use crate::wire_records::port_types_d7466113a74f::T_WebSearchSource as T_WebSearchSource;
pub use crate::wire_records::port_types_d7466113a74f::T_WebFetchRequest as T_WebFetchRequest;
pub use crate::wire_records::port_types_d7466113a74f::T_WebFetchResult as T_WebFetchResult;
pub use crate::wire_records::port_types_d7466113a74f::T_WebFetchBody as T_WebFetchBody;
pub use crate::error_classes::port_types_d7466113a74f::T_WebError as T_WebError;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_index_9fc3a0eae0d5::C_HarnessError as C_HarnessError;
    pub use crate::error_classes::port_index_9fc3a0eae0d5::HarnessError as f_HarnessError;
}
