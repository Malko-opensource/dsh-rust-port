#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SourceSessionAccessRefusal {
    #[serde(rename = "tool-unavailable")] V_tool_unavailable,
    #[serde(rename = "register-refused")] V_register_refused,
}
impl T_SourceSessionAccessRefusal {
    pub const ALL: &'static [Self] = &[Self::V_tool_unavailable, Self::V_register_refused];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_tool_unavailable => "tool-unavailable",
            Self::V_register_refused => "register-refused",
        }
    }
}
