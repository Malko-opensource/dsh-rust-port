#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PermissionPolicy {
    #[serde(rename = "allow")] V_allow,
    #[serde(rename = "reject")] V_reject,
}
impl T_PermissionPolicy {
    pub const ALL: &'static [Self] = &[Self::V_allow, Self::V_reject];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_allow => "allow",
            Self::V_reject => "reject",
        }
    }
}
