#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CordisRuntimeSourceKind {
    #[serde(rename = "host")] V_host,
    #[serde(rename = "client")] V_client,
}
impl T_CordisRuntimeSourceKind {
    pub const ALL: &'static [Self] = &[Self::V_host, Self::V_client];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_host => "host",
            Self::V_client => "client",
        }
    }
}
