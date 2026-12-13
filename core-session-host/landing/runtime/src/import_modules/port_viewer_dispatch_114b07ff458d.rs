//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::predicate_consumers::port_viewer_dispatch_114b07ff458d::f_requestedRpcId as f_requestedRpcId;
pub(crate) mod imports {
    pub fn C_STREAM_BATCH_MAX(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/liveshare/src/read-budgets.ts").expect("generated module")["STREAM_BATCH_MAX"].clone()
    }
    pub fn C_STREAM_BATCH_WINDOW_MS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/liveshare/src/read-budgets.ts").expect("generated module")["STREAM_BATCH_WINDOW_MS"].clone()
    }
    pub fn C_STREAM_POLL_HOLD_MS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/liveshare/src/read-budgets.ts").expect("generated module")["STREAM_POLL_HOLD_MS"].clone()
    }
    pub fn C_STREAM_POLL_SLACK_MS(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
        realm.load("packages/experimental/liveshare/src/read-budgets.ts").expect("generated module")["STREAM_POLL_SLACK_MS"].clone()
    }
    pub use crate::native_predicates::port_wire_json_6811d2ddbe83::f_isRecord as f_isRecord;
}
