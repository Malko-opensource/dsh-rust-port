#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionAccess {
    #[serde(rename = "read")] V_read,
    #[serde(rename = "write")] V_write,
}
impl T_SessionAccess {
    pub const ALL: &'static [Self] = &[Self::V_read, Self::V_write];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_read => "read",
            Self::V_write => "write",
        }
    }
}
