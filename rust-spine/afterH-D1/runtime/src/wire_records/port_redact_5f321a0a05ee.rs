#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_RedactedSecret {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: Vec<WireText>,
    #[serde(rename = "set", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_set: bool,
});
