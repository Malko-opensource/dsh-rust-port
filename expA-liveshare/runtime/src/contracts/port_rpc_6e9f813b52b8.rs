#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ConnectionFetchMethod {
    #[serde(rename = "GET")] V_GET,
    #[serde(rename = "HEAD")] V_HEAD,
    #[serde(rename = "POST")] V_POST,
}
impl T_ConnectionFetchMethod {
    pub const ALL: &'static [Self] = &[Self::V_GET, Self::V_HEAD, Self::V_POST];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_GET => "GET",
            Self::V_HEAD => "HEAD",
            Self::V_POST => "POST",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ConnectionRequestBodyMode {
    #[serde(rename = "buffered")] V_buffered,
    #[serde(rename = "streaming")] V_streaming,
}
impl T_ConnectionRequestBodyMode {
    pub const ALL: &'static [Self] = &[Self::V_buffered, Self::V_streaming];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_buffered => "buffered",
            Self::V_streaming => "streaming",
        }
    }
}
