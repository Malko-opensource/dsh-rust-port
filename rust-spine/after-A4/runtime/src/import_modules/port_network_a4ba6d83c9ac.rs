//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub fn C_NETWORK_TOPICS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/inspector/src/shared/bridge/messages/network.ts").expect("generated module")["FETCH_TOPICS"].clone()
}
pub use crate::wire_records::port_network_a4ba6d83c9ac::T_FetchCaptureOptions as T_FetchCaptureOptions;
pub(crate) mod imports {
    pub fn C_FETCH_TOPICS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/inspector/src/shared/bridge/messages/network.ts").expect("generated module")["FETCH_TOPICS"].clone()
    }
}
