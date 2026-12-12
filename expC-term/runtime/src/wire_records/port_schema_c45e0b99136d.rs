#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_JournalMode, V0 => "wal", V1 => "delete", V2 => "truncate", V3 => "persist");
