#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_JsonSchemaType {
    #[serde(rename = "object")] V_object,
    #[serde(rename = "array")] V_array,
    #[serde(rename = "string")] V_string,
    #[serde(rename = "number")] V_number,
    #[serde(rename = "integer")] V_integer,
    #[serde(rename = "boolean")] V_boolean,
    #[serde(rename = "null")] V_null,
}
impl T_JsonSchemaType {
    pub const ALL: &'static [Self] = &[Self::V_object, Self::V_array, Self::V_string, Self::V_number, Self::V_integer, Self::V_boolean, Self::V_null];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_object => "object",
            Self::V_array => "array",
            Self::V_string => "string",
            Self::V_number => "number",
            Self::V_integer => "integer",
            Self::V_boolean => "boolean",
            Self::V_null => "null",
        }
    }
}
