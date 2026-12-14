#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_CodexPermissionMode, V0 => "never", V1 => "approve-for-me", V2 => "dangerously-bypass-approvals-and-sandbox");
