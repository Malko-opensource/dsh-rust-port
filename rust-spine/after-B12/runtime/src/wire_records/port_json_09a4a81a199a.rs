#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_shape_union!(N_24_T_InspectorJsonPrimitive_present, Bool(bool), Number(WireNumber), Text(WireText));
pub type T_InspectorJsonPrimitive = Nullable<N_24_T_InspectorJsonPrimitive_present>;
pub type T_InspectorJsonValue = crate::wire_json::WireJson;
pub type T_InspectorJsonObject = crate::wire::WireMap<T_InspectorJsonValue>;
