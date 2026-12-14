#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_TeamTaskGraphViolation, V0 => "missing", V1 => "duplicate", V2 => "cycle");
