#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DetailFailureReason, V0 => "too-large", V1 => "network", V2 => "denied", V3 => "git-unavailable", V4 => "invalid");
crate::wire_choices!(T_NpmFileSource, V0 => "jsdelivr", V1 => "unpkg", V2 => "npmmirror");
