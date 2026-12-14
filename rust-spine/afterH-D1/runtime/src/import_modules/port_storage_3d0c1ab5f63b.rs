//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub(crate) mod imports {
    pub use crate::error_classes::port_errors_9433e41f428d::C_SessionPersistenceNotFoundError as C_SessionPersistenceNotFoundError;
    pub use crate::error_classes::port_errors_9433e41f428d::SessionPersistenceNotFoundError as f_SessionPersistenceNotFoundError;
    pub use crate::error_module_facades::port_error_3df723df62b1::C_TranslationError as C_TranslationError;
    pub use crate::error_classes::port_error_3df723df62b1::TranslationError as f_TranslationError;
}
pub(crate) fn f_required() -> crate::error_classes::NativeError {
    imports::f_TranslationError(&crate::wire::WireText(vec![84, 82, 65, 78, 83, 76, 65, 84, 73, 79, 78, 95, 83, 69, 83, 83, 73, 79, 78, 95, 82, 69, 81, 85, 73, 82, 69, 68]), &crate::wire::WireText(vec![84, 114, 97, 110, 115, 108, 97, 116, 105, 111, 110, 32, 114, 101, 113, 117, 105, 114, 101, 115, 32, 97, 110, 32, 101, 120, 105, 115, 116, 105, 110, 103, 32, 100, 117, 114, 97, 98, 108, 101, 32, 83, 101, 115, 115, 105, 111, 110]))
}
pub(crate) fn f_invalid() -> crate::error_classes::NativeError {
    imports::f_TranslationError(&crate::wire::WireText(vec![84, 82, 65, 78, 83, 76, 65, 84, 73, 79, 78, 95, 83, 84, 79, 82, 65, 71, 69, 95, 69, 82, 82, 79, 82]), &crate::wire::WireText(vec![83, 116, 111, 114, 101, 100, 32, 116, 114, 97, 110, 115, 108, 97, 116, 105, 111, 110, 32, 114, 101, 99, 111, 114, 100, 115, 32, 97, 114, 101, 32, 105, 110, 118, 97, 108, 105, 100, 32, 111, 114, 32, 117, 110, 97, 118, 97, 105, 108, 97, 98, 108, 101]))
}
