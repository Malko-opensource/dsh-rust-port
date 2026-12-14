#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_RuntimeConsoleType, V0 => "log", V1 => "debug", V2 => "info", V3 => "error", V4 => "warning", V5 => "dir", V6 => "dirxml", V7 => "table", V8 => "trace", V9 => "clear", V10 => "startGroup", V11 => "startGroupCollapsed", V12 => "endGroup", V13 => "assert", V14 => "profile", V15 => "profileEnd", V16 => "count", V17 => "timeEnd");
