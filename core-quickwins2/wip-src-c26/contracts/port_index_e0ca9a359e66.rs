#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WebAuthPolicy {
    #[serde(rename = "anonymous")] V_anonymous,
    #[serde(rename = "required")] V_required,
    #[serde(rename = "deny")] V_deny,
}
impl T_WebAuthPolicy {
    pub const ALL: &'static [Self] = &[Self::V_anonymous, Self::V_required, Self::V_deny];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_anonymous => "anonymous",
            Self::V_required => "required",
            Self::V_deny => "deny",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WebRouteKind {
    #[serde(rename = "exact")] V_exact,
    #[serde(rename = "prefix")] V_prefix,
}
impl T_WebRouteKind {
    pub const ALL: &'static [Self] = &[Self::V_exact, Self::V_prefix];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_exact => "exact",
            Self::V_prefix => "prefix",
        }
    }
}
