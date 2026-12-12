//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_08a27acd4727::C_name as C_name;
pub use crate::wire_records::port_index_08a27acd4727::T_Config as T_Config;
pub(crate) mod imports {
    pub use crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS as C_MAX_TIMER_DELAY_MS;
    pub fn C_dictionaries(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/connector/dingtalk/src/locales.ts").expect("generated module")["dictionaries"].clone()
    }
    pub use crate::scalar_declarations::port_presentation_7ceb83ecaac4::C_DINGTALK_PACKAGE as C_DINGTALK_PACKAGE;
    pub use crate::scalar_declarations::port_release_2b447de8b2b8::C_PROGRAM as C_PROGRAM;
}
