#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_shape_union!(N_11_T_ModConfig_value, Text(WireText), Number(WireNumber), Bool(bool), Array(Vec<WireText>));
pub type T_ModConfig = crate::wire::WireMap<N_11_T_ModConfig_value>;
