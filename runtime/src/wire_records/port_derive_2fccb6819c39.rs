#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_shape_union!(N_14_T_DerivedValue_present, Text(WireText), Number(WireNumber));
pub type T_DerivedValue = Nullable<N_14_T_DerivedValue_present>;
