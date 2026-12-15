//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_898c02e62a19::C_name as C_name;
pub use crate::wire_records::port_index_898c02e62a19::T_Config as T_Config;
pub(crate) mod imports {
    pub fn C_AX_TRAVERSAL_MAX(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/cua-macos/src/ax-limits.ts").expect("generated module")["AX_TRAVERSAL_MAX"].clone()
    }
}
