#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_shape_union!(T_EncodedSeq, Number(WireNumber), Array((WireNumber, WireNumber,)));
