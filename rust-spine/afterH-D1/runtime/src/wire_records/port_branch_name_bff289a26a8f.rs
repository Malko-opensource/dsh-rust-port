#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_BranchNameProblem, V0 => "empty", V1 => "space", V2 => "character", V3 => "leading-dash", V4 => "leading-slash", V5 => "trailing-slash", V6 => "double-slash", V7 => "double-dot", V8 => "trailing-dot", V9 => "at", V10 => "at-brace", V11 => "dot-segment", V12 => "lock-segment");
