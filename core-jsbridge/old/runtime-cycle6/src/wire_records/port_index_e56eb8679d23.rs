#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ResolvedCredential {
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: WireText,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
});
pub use crate::wire_records::port_types_5604d20d437f::T_ApiKeyRecord as T_ApiKeyRecord;
pub use crate::wire_records::port_types_5604d20d437f::T_CredentialInfo as T_CredentialInfo;
pub use crate::brands::port_types_5604d20d437f::T_CredentialKey as T_CredentialKey;
pub use crate::brands::port_types_5604d20d437f::T_CredentialRef as T_CredentialRef;
