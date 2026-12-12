#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TypertFace {
    #[serde(rename = "host")] V_host,
    #[serde(rename = "client")] V_client,
}
impl T_TypertFace {
    pub const ALL: &'static [Self] = &[Self::V_host, Self::V_client];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_host => "host",
            Self::V_client => "client",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_KeywordTypeName {
    #[serde(rename = "any")] V_any,
    #[serde(rename = "bigint")] V_bigint,
    #[serde(rename = "boolean")] V_boolean,
    #[serde(rename = "never")] V_never,
    #[serde(rename = "number")] V_number,
    #[serde(rename = "object")] V_object,
    #[serde(rename = "string")] V_string,
    #[serde(rename = "symbol")] V_symbol,
    #[serde(rename = "undefined")] V_undefined,
    #[serde(rename = "unknown")] V_unknown,
    #[serde(rename = "void")] V_void,
}
impl T_KeywordTypeName {
    pub const ALL: &'static [Self] = &[Self::V_any, Self::V_bigint, Self::V_boolean, Self::V_never, Self::V_number, Self::V_object, Self::V_string, Self::V_symbol, Self::V_undefined, Self::V_unknown, Self::V_void];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_any => "any",
            Self::V_bigint => "bigint",
            Self::V_boolean => "boolean",
            Self::V_never => "never",
            Self::V_number => "number",
            Self::V_object => "object",
            Self::V_string => "string",
            Self::V_symbol => "symbol",
            Self::V_undefined => "undefined",
            Self::V_unknown => "unknown",
            Self::V_void => "void",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TypeOperatorName {
    #[serde(rename = "keyof")] V_keyof,
    #[serde(rename = "readonly")] V_readonly,
    #[serde(rename = "unique")] V_unique,
}
impl T_TypeOperatorName {
    pub const ALL: &'static [Self] = &[Self::V_keyof, Self::V_readonly, Self::V_unique];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_keyof => "keyof",
            Self::V_readonly => "readonly",
            Self::V_unique => "unique",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_MemberVisibility {
    #[serde(rename = "public")] V_public,
    #[serde(rename = "protected")] V_protected,
    #[serde(rename = "private")] V_private,
}
impl T_MemberVisibility {
    pub const ALL: &'static [Self] = &[Self::V_public, Self::V_protected, Self::V_private];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_public => "public",
            Self::V_protected => "protected",
            Self::V_private => "private",
        }
    }
}
