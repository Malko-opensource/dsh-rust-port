#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_EnvironmentAuthMechanism {
    #[serde(rename = "transport")] V_transport,
}
impl T_EnvironmentAuthMechanism {
    pub const ALL: &'static [Self] = &[Self::V_transport];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_transport => "transport",
        }
    }
}
