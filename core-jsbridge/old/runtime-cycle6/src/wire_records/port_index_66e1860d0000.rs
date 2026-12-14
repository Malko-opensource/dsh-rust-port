#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DeepSeekAuthErrorCode, V0 => "DUPLICATE_CONNECTION", V1 => "INVALID_CREDENTIAL", V2 => "UNRESOLVED_CONNECTION");
