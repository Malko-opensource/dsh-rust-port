#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_RuntimeRemoteObjectType, V0 => "object", V1 => "function", V2 => "undefined", V3 => "string", V4 => "number", V5 => "boolean", V6 => "symbol", V7 => "bigint");
crate::wire_choices!(T_RuntimeRemoteObjectSubtype, V0 => "array", V1 => "null", V2 => "node", V3 => "regexp", V4 => "date", V5 => "map", V6 => "set", V7 => "weakmap", V8 => "weakset", V9 => "iterator", V10 => "generator", V11 => "error", V12 => "proxy", V13 => "promise", V14 => "typedarray", V15 => "arraybuffer", V16 => "dataview", V17 => "webassemblymemory", V18 => "wasmvalue");
