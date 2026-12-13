//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_d3364b12cc59::C_name as C_name;
pub use crate::wire_records::port_index_d3364b12cc59::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_cli_b1a29c71f43e::C_PROGRAM as C_PROGRAM;
    pub fn C_dictionaries(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/connector/feishu/src/locales.ts").expect("generated module")["dictionaries"].clone()
    }
    pub use crate::scalar_declarations::port_presentation_84d7cba65b5a::C_FEISHU_PACKAGE as C_FEISHU_PACKAGE;
}
