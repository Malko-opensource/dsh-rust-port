#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CodexPermissionMode {
    #[serde(rename = "never")] V_never,
    #[serde(rename = "approve-for-me")] V_approve_for_me,
    #[serde(rename = "dangerously-bypass-approvals-and-sandbox")] V_dangerously_bypass_approvals_and_sandbox,
}
impl T_CodexPermissionMode {
    pub const ALL: &'static [Self] = &[Self::V_never, Self::V_approve_for_me, Self::V_dangerously_bypass_approvals_and_sandbox];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_never => "never",
            Self::V_approve_for_me => "approve-for-me",
            Self::V_dangerously_bypass_approvals_and_sandbox => "dangerously-bypass-approvals-and-sandbox",
        }
    }
}
