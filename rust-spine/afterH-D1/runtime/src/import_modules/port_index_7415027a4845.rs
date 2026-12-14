//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::error_module_facades::port_error_3df723df62b1::C_TranslationError as C_TranslationError;
pub use crate::error_classes::port_error_3df723df62b1::TranslationError as f_TranslationError;
pub use crate::error_module_facades::port_error_3df723df62b1::T_TranslationError as T_TranslationError;
pub use crate::wire_records::port_index_7415027a4845::T_Config as T_Config;
pub use crate::contracts::port_types_1d894d2f058b::T_AnonymousTranslationProvider as T_AnonymousTranslationProvider;
pub use crate::contracts::port_types_1d894d2f058b::T_PaidTranslationProvider as T_PaidTranslationProvider;
pub use crate::contracts::port_types_1d894d2f058b::T_TranslationProvider as T_TranslationProvider;
pub use crate::wire_records::port_types_1d894d2f058b::T_TranslationRequest as T_TranslationRequest;
pub use crate::wire_records::port_types_1d894d2f058b::T_AnonymousTranslationSpec as T_AnonymousTranslationSpec;
pub use crate::wire_records::port_types_1d894d2f058b::T_TranslationIdentity as T_TranslationIdentity;
pub use crate::wire_records::port_types_1d894d2f058b::T_TranslationResultRecord as T_TranslationResultRecord;
pub use crate::contracts::port_types_1d894d2f058b::T_TranslationErrorCode as T_TranslationErrorCode;
pub(crate) mod imports {
    pub use crate::error_module_facades::port_error_3df723df62b1::C_TranslationError as C_TranslationError;
    pub use crate::error_classes::port_error_3df723df62b1::TranslationError as f_TranslationError;
}
