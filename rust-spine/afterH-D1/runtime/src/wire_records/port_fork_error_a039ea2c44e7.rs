#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SessionForkErrorCode, V0 => "SESSION_NOT_FOUND", V1 => "SESSION_NOT_LIVE", V2 => "SESSION_ALREADY_EXISTS", V3 => "INVALID_BOUNDARY");
