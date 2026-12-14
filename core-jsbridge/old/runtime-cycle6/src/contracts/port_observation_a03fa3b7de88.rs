#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_InspectorSourceKind {
    #[serde(rename = "host")] V_host,
    #[serde(rename = "client")] V_client,
}
impl T_InspectorSourceKind {
    pub const ALL: &'static [Self] = &[Self::V_host, Self::V_client];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_host => "host",
            Self::V_client => "client",
        }
    }
}
