//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::predicate_consumers::port_translate_1feb81815636::f_supportsTransientOpen as f_supportsTransientOpen;
pub(crate) mod imports {
    pub use crate::error_classes::port_index_e76e2b0a0eaf::C_LspError as C_LspError;
    pub use crate::error_classes::port_index_e76e2b0a0eaf::LspError as f_LspError;
}
pub(crate) fn f_malformedResponse(p_message: &crate::wire::WireText) -> crate::error_classes::NativeError {
    imports::f_LspError(p_message, &crate::wire::WireText(vec![76, 83, 80, 95, 77, 65, 76, 70, 79, 82, 77, 69, 68, 95, 82, 69, 83, 80, 79, 78, 83, 69]), None)
}
