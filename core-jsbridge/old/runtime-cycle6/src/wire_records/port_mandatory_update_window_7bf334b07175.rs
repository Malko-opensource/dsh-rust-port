#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_MandatoryUpdateAction, V0 => "refresh", V1 => "download", V2 => "install", V3 => "later", V4 => "page", V5 => "copy");
