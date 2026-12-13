//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_functions::port_provider_5bc9de8a587c::C_LOCAL_FETCH_PROVIDER_ID as C_LOCAL_FETCH_PROVIDER_ID;
pub use crate::wire_records::port_provider_5bc9de8a587c::T_HttpFetchLimits as T_HttpFetchLimits;
pub(crate) mod imports {
    pub use crate::error_classes::port_types_d7466113a74f::C_WebError as C_WebError;
    pub use crate::error_classes::port_types_d7466113a74f::WebError as f_WebError;
}
