#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_StreamedImmutableObject {
    #[serde(rename = "sha256", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sha256: WireText,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
});
