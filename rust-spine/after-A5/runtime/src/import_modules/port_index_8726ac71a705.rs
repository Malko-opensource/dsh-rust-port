//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_8726ac71a705::C_name as C_name;
pub use crate::wire_records::port_index_8726ac71a705::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_directory_8424a2b97411::C_PROGRAM as C_PROGRAM;
    pub fn C_dictionaries(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/connector/wecom/src/locales.ts").expect("generated module")["dictionaries"].clone()
    }
    pub use crate::scalar_declarations::port_presentation_a25fa38900b4::C_WECOM_PACKAGE as C_WECOM_PACKAGE;
}
