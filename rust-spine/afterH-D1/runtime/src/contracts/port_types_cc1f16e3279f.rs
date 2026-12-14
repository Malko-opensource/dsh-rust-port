#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SdkRunStatus {
    #[serde(rename = "ok")] V_ok,
    #[serde(rename = "error")] V_error,
}
impl T_SdkRunStatus {
    pub const ALL: &'static [Self] = &[Self::V_ok, Self::V_error];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_ok => "ok",
            Self::V_error => "error",
        }
    }
}
