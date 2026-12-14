//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_index_7008b81354f5::C_DEFAULT_SHUTDOWN_TIMEOUT_MILLIS as C_DEFAULT_SHUTDOWN_TIMEOUT_MILLIS;
pub(crate) mod imports {
    pub fn C_DEFAULT_RECORD_FORMAT(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/session/session-telemetry-otel/src/record-format.ts").expect("generated module")["DEFAULT_RECORD_FORMAT"].clone()
    }
    pub use crate::scalar_declarations::port_batch_8b10b48fd4f8::C_DEFAULT_BATCH_DELAY_MILLIS as C_DEFAULT_BATCH_DELAY_MILLIS;
    pub use crate::scalar_declarations::port_batch_8b10b48fd4f8::C_DEFAULT_MAX_BATCH_BYTES as C_DEFAULT_MAX_BATCH_BYTES;
    pub use crate::scalar_declarations::port_batch_8b10b48fd4f8::C_DEFAULT_MAX_BATCH_EVENTS as C_DEFAULT_MAX_BATCH_EVENTS;
}
