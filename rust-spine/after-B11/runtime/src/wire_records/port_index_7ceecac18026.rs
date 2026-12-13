#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_MockLlmBehavior = crate::contracts::port_index_7ceecac18026::T_MockLlmBehavior;
crate::wire_choices!(T_MockLlmRequestOutcome, V0 => "completed", V1 => "reset", V2 => "stalled", V3 => "client_closed", V4 => "server_error");
