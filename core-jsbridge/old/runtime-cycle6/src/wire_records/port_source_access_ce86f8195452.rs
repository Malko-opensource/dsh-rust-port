#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_WriteAccessTrigger, V0 => "publish", V1 => "restore", V2 => "mode", V3 => "reader", V4 => "prompt");
