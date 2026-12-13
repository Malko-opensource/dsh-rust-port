//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_53482b71149f::C_name as C_name;
pub use crate::wire_records::port_index_53482b71149f::T_Config as T_Config;
pub(crate) mod imports {
    pub fn C_COPY(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/connector/tencent-docs/src/locales.ts").expect("generated module")["COPY"].clone()
    }
}
