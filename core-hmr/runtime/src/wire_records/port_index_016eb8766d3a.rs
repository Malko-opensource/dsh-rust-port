#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SessionMessageErrorCode, V0 => "SESSION_MESSAGE_SELF", V1 => "SESSION_MESSAGE_ARCHIVED", V2 => "SESSION_MESSAGE_SUBAGENT_OWNED");
