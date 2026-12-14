#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_AnalysisMode {
    #[serde(rename = "check")] V_check,
    #[serde(rename = "write")] V_write,
}
impl T_AnalysisMode {
    pub const ALL: &'static [Self] = &[Self::V_check, Self::V_write];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_check => "check",
            Self::V_write => "write",
        }
    }
}
