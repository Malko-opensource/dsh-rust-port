#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ConsentMode {
    #[serde(rename = "allow")] V_allow,
    #[serde(rename = "elicit")] V_elicit,
}
impl T_ConsentMode {
    pub const ALL: &'static [Self] = &[Self::V_allow, Self::V_elicit];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_allow => "allow",
            Self::V_elicit => "elicit",
        }
    }
}
