#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RuntimeRemoteObjectType {
    #[serde(rename = "object")] V_object,
    #[serde(rename = "function")] V_function,
    #[serde(rename = "undefined")] V_undefined,
    #[serde(rename = "string")] V_string,
    #[serde(rename = "number")] V_number,
    #[serde(rename = "boolean")] V_boolean,
    #[serde(rename = "symbol")] V_symbol,
    #[serde(rename = "bigint")] V_bigint,
}
impl T_RuntimeRemoteObjectType {
    pub const ALL: &'static [Self] = &[Self::V_object, Self::V_function, Self::V_undefined, Self::V_string, Self::V_number, Self::V_boolean, Self::V_symbol, Self::V_bigint];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_object => "object",
            Self::V_function => "function",
            Self::V_undefined => "undefined",
            Self::V_string => "string",
            Self::V_number => "number",
            Self::V_boolean => "boolean",
            Self::V_symbol => "symbol",
            Self::V_bigint => "bigint",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RuntimeRemoteObjectSubtype {
    #[serde(rename = "array")] V_array,
    #[serde(rename = "null")] V_null,
    #[serde(rename = "node")] V_node,
    #[serde(rename = "regexp")] V_regexp,
    #[serde(rename = "date")] V_date,
    #[serde(rename = "map")] V_map,
    #[serde(rename = "set")] V_set,
    #[serde(rename = "weakmap")] V_weakmap,
    #[serde(rename = "weakset")] V_weakset,
    #[serde(rename = "iterator")] V_iterator,
    #[serde(rename = "generator")] V_generator,
    #[serde(rename = "error")] V_error,
    #[serde(rename = "proxy")] V_proxy,
    #[serde(rename = "promise")] V_promise,
    #[serde(rename = "typedarray")] V_typedarray,
    #[serde(rename = "arraybuffer")] V_arraybuffer,
    #[serde(rename = "dataview")] V_dataview,
    #[serde(rename = "webassemblymemory")] V_webassemblymemory,
    #[serde(rename = "wasmvalue")] V_wasmvalue,
}
impl T_RuntimeRemoteObjectSubtype {
    pub const ALL: &'static [Self] = &[Self::V_array, Self::V_null, Self::V_node, Self::V_regexp, Self::V_date, Self::V_map, Self::V_set, Self::V_weakmap, Self::V_weakset, Self::V_iterator, Self::V_generator, Self::V_error, Self::V_proxy, Self::V_promise, Self::V_typedarray, Self::V_arraybuffer, Self::V_dataview, Self::V_webassemblymemory, Self::V_wasmvalue];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_array => "array",
            Self::V_null => "null",
            Self::V_node => "node",
            Self::V_regexp => "regexp",
            Self::V_date => "date",
            Self::V_map => "map",
            Self::V_set => "set",
            Self::V_weakmap => "weakmap",
            Self::V_weakset => "weakset",
            Self::V_iterator => "iterator",
            Self::V_generator => "generator",
            Self::V_error => "error",
            Self::V_proxy => "proxy",
            Self::V_promise => "promise",
            Self::V_typedarray => "typedarray",
            Self::V_arraybuffer => "arraybuffer",
            Self::V_dataview => "dataview",
            Self::V_webassemblymemory => "webassemblymemory",
            Self::V_wasmvalue => "wasmvalue",
        }
    }
}
