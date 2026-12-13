//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::native_predicates::port_state_fedb24ae241e::f_isStoredRecord as f_isStoredRecord;
pub use crate::predicate_consumers::port_state_fedb24ae241e::f_isStoredMessage as f_isStoredMessage;
pub use crate::wire_records::port_state_fedb24ae241e::T_StoredEvent as T_StoredEvent;
pub use crate::wire_records::port_state_fedb24ae241e::T_StoredChat as T_StoredChat;
pub(crate) mod imports {
    pub use crate::native_value_bodies::port_spec_f25c170baff1::f_domainTable as f_domainTable;
}
