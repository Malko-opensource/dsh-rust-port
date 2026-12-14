#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CuaSystemPermission {
    #[serde(rename = "accessibility")] V_accessibility,
    #[serde(rename = "screenRecording")] V_screenRecording,
}
impl T_CuaSystemPermission {
    pub const ALL: &'static [Self] = &[Self::V_accessibility, Self::V_screenRecording];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_accessibility => "accessibility",
            Self::V_screenRecording => "screenRecording",
        }
    }
}
