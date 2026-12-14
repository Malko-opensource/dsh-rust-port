#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxResultsPerSession", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxResultsPerSession: WireNumber,
});
pub use crate::wire_records::port_types_276d2f0177db::T_SessionToolResultRequest as T_SessionToolResultRequest;
pub use crate::wire_records::port_types_276d2f0177db::T_SessionToolResultValue as T_SessionToolResultValue;
