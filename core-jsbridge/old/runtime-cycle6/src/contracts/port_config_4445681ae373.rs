#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionCommandAllow {
    #[serde(rename = "all")] V_all,
    #[serde(rename = "admins")] V_admins,
}
impl T_SessionCommandAllow {
    pub const ALL: &'static [Self] = &[Self::V_all, Self::V_admins];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_all => "all",
            Self::V_admins => "admins",
        }
    }
}
