#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_LinuxProbeTrigger, V0 => "first", V1 => "scope-not-started", V2 => "new-listener", V3 => "launcher-changed");
