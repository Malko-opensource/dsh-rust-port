#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DesktopPolicyLoginResult, V0 => "returned", V1 => "cancelled", V2 => "failed");
