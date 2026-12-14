//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_storage_08e2370d786d::C_LIVE_WRITE_BATCH_MAX_DELAY_MS as C_LIVE_WRITE_BATCH_MAX_DELAY_MS;
pub(crate) mod imports {
    pub use crate::error_classes::port_errors_9433e41f428d::C_SessionAlreadyExistsError as C_SessionAlreadyExistsError;
    pub use crate::error_classes::port_errors_9433e41f428d::SessionAlreadyExistsError as f_SessionAlreadyExistsError;
    pub use crate::error_classes::port_errors_9433e41f428d::C_SessionAlreadyOwnedError as C_SessionAlreadyOwnedError;
    pub use crate::error_classes::port_errors_9433e41f428d::SessionAlreadyOwnedError as f_SessionAlreadyOwnedError;
    pub use crate::error_classes::port_errors_9433e41f428d::C_SessionHandleClosedError as C_SessionHandleClosedError;
    pub use crate::error_classes::port_errors_9433e41f428d::SessionHandleClosedError as f_SessionHandleClosedError;
    pub use crate::error_classes::port_errors_9433e41f428d::C_SessionPersistenceNotFoundError as C_SessionPersistenceNotFoundError;
    pub use crate::error_classes::port_errors_9433e41f428d::SessionPersistenceNotFoundError as f_SessionPersistenceNotFoundError;
    pub use crate::error_classes::port_errors_9433e41f428d::C_SessionReadOnlyError as C_SessionReadOnlyError;
    pub use crate::error_classes::port_errors_9433e41f428d::SessionReadOnlyError as f_SessionReadOnlyError;
}
