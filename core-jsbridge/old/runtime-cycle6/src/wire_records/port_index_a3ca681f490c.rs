#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_CompactionTrigger, V0 => "pressure", V1 => "context-overflow");
crate::wire_choices!(T_ManualCompactionErrorCode, V0 => "busy", V1 => "cancelled", V2 => "changed", V3 => "summary", V4 => "commit", V5 => "persistence");
