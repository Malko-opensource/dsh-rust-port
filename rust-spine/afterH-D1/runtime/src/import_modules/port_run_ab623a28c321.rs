//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_run_ab623a28c321::C_DEFAULT_DISPOSE_EOF_GRACE_MS as C_DEFAULT_DISPOSE_EOF_GRACE_MS;
pub use crate::scalar_declarations::port_run_ab623a28c321::C_DEFAULT_DISPOSE_GRACE_MS as C_DEFAULT_DISPOSE_GRACE_MS;
pub use crate::scalar_declarations::port_run_ab623a28c321::C_DEFAULT_SHUTDOWN_TIMEOUT_MS as C_DEFAULT_SHUTDOWN_TIMEOUT_MS;
pub(crate) mod imports {
    pub use crate::error_classes::port_client_dcf93315b355::C_SdkProtocolError as C_SdkProtocolError;
    pub use crate::error_classes::port_client_dcf93315b355::SdkProtocolError as f_SdkProtocolError;
    pub use crate::error_classes::port_client_dcf93315b355::C_TransportClosedError as C_TransportClosedError;
    pub use crate::error_classes::port_client_dcf93315b355::TransportClosedError as f_TransportClosedError;
}
