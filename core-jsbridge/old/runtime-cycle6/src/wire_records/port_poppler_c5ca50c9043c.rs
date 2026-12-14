#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PopplerExecutables {
    #[serde(rename = "pdftoppm", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pdftoppm: WireText,
    #[serde(rename = "pdfinfo", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pdfinfo: WireText,
});
