#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "journalMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_journalMode: MaybeMissing<crate::wire_records::port_schema_c45e0b99136d::T_JournalMode>,
});
pub use crate::wire_records::port_schema_c45e0b99136d::T_JournalMode as T_JournalMode;
