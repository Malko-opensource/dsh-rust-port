#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_IndexInjectionPlacement {
    #[serde(rename = "head")] V_head,
    #[serde(rename = "body")] V_body,
}
impl T_IndexInjectionPlacement {
    pub const ALL: &'static [Self] = &[Self::V_head, Self::V_body];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_head => "head",
            Self::V_body => "body",
        }
    }
}
