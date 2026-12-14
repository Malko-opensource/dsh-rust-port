#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_NativeArchitecture {
    #[serde(rename = "arm64")] V_arm64,
    #[serde(rename = "x64")] V_x64,
}
impl T_NativeArchitecture {
    pub const ALL: &'static [Self] = &[Self::V_arm64, Self::V_x64];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_arm64 => "arm64",
            Self::V_x64 => "x64",
        }
    }
}
