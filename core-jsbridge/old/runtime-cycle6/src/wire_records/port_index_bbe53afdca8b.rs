#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "backend", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_backend: WireText,
    #[serde(rename = "routes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_routes: MaybeMissing<crate::wire::WireMap<WireText>>,
});
pub use crate::wire_records::port_error_cbbeb96a4408::T_DomainErrorCode as T_DomainErrorCode;
pub use crate::wire_records::port_error_cbbeb96a4408::T_InvalidRecordDetail as T_InvalidRecordDetail;
