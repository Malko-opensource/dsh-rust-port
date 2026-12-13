#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SimpleCommand {
    #[serde(rename = "assignments", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_assignments: Vec<WireText>,
    #[serde(rename = "executable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_executable: WireText,
    #[serde(rename = "words", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_words: Vec<WireText>,
    #[serde(rename = "standalone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_standalone: bool,
});
