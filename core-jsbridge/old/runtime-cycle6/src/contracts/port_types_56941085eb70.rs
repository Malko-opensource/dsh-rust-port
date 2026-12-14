#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionFormatRecovery {
    #[serde(rename = "strict")] V_strict,
    #[serde(rename = "recoverable")] V_recoverable,
}
impl T_SessionFormatRecovery {
    pub const ALL: &'static [Self] = &[Self::V_strict, Self::V_recoverable];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_strict => "strict",
            Self::V_recoverable => "recoverable",
        }
    }
}
