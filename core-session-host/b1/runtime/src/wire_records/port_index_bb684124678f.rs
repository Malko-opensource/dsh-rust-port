#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_OpenAt, V0 => "startup", V1 => "first-search", V2 => "never");
pub use crate::wire_records::port_schema_2e0d759ada2f::T_JournalMode as T_JournalMode;
