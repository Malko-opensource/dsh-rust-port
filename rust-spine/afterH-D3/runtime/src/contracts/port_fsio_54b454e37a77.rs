#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LineEndings {
    #[serde(rename = "LF")] V_LF,
    #[serde(rename = "CRLF")] V_CRLF,
}
impl T_LineEndings {
    pub const ALL: &'static [Self] = &[Self::V_LF, Self::V_CRLF];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_LF => "LF",
            Self::V_CRLF => "CRLF",
        }
    }
}
