#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_McpAccountKind, V0 => "connect", V1 => "sign-out", V2 => "retry");
