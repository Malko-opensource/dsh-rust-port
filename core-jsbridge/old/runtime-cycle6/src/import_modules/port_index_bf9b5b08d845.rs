//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_bf9b5b08d845::C_name as C_name;
pub use crate::wire_records::port_index_bf9b5b08d845::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_directory_105892b349c3::C_PROGRAM as C_PROGRAM;
    pub fn C_dictionaries(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/connector/tencent-meeting/src/locales.ts").expect("generated module")["dictionaries"].clone()
    }
    pub use crate::scalar_declarations::port_presentation_0441ac644d08::C_TENCENT_MEETING_PACKAGE as C_TENCENT_MEETING_PACKAGE;
}
