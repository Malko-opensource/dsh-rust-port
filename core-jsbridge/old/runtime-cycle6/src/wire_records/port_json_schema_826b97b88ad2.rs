#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_shape_union!(N_18_T_JsonSchemaScalar_present, Text(WireText), Number(WireNumber), Bool(bool));
pub type T_JsonSchemaScalar = Nullable<N_18_T_JsonSchemaScalar_present>;
crate::wire_choices!(T_JsonSchemaType, V0 => "object", V1 => "array", V2 => "string", V3 => "number", V4 => "integer", V5 => "boolean", V6 => "null");
