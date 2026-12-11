#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ConnectionFetchMethod, V0 => "GET", V1 => "HEAD", V2 => "POST");
crate::wire_choices!(T_ConnectionRequestBodyMode, V0 => "buffered", V1 => "streaming");
