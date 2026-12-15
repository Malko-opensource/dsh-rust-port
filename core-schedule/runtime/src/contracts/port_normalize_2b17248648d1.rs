#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CwdPathMode {
    #[serde(rename = "canonical")] V_canonical,
    #[serde(rename = "native")] V_native,
}
impl T_CwdPathMode {
    pub const ALL: &'static [Self] = &[Self::V_canonical, Self::V_native];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_canonical => "canonical",
            Self::V_native => "native",
        }
    }
}
