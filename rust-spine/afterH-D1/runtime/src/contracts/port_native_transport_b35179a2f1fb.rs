#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WindowsTransport {
    #[serde(rename = "pipe")] V_pipe,
    #[serde(rename = "stdio")] V_stdio,
}
impl T_WindowsTransport {
    pub const ALL: &'static [Self] = &[Self::V_pipe, Self::V_stdio];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_pipe => "pipe",
            Self::V_stdio => "stdio",
        }
    }
}
