#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SidebarAnalyticsEntry {
    #[serde(rename = "new_session")] V_new_session,
    #[serde(rename = "plugin")] V_plugin,
    #[serde(rename = "cron")] V_cron,
    #[serde(rename = "more")] V_more,
}
impl T_SidebarAnalyticsEntry {
    pub const ALL: &'static [Self] = &[Self::V_new_session, Self::V_plugin, Self::V_cron, Self::V_more];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_new_session => "new_session",
            Self::V_plugin => "plugin",
            Self::V_cron => "cron",
            Self::V_more => "more",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SidebarAnalyticsPosition {
    #[serde(rename = "sidebar")] V_sidebar,
    #[serde(rename = "sidebar_more")] V_sidebar_more,
    #[serde(rename = "titlebar")] V_titlebar,
}
impl T_SidebarAnalyticsPosition {
    pub const ALL: &'static [Self] = &[Self::V_sidebar, Self::V_sidebar_more, Self::V_titlebar];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_sidebar => "sidebar",
            Self::V_sidebar_more => "sidebar_more",
            Self::V_titlebar => "titlebar",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_EntryAnalyticsRegion {
    #[serde(rename = "sidebar")] V_sidebar,
    #[serde(rename = "conversation")] V_conversation,
    #[serde(rename = "rightbar")] V_rightbar,
}
impl T_EntryAnalyticsRegion {
    pub const ALL: &'static [Self] = &[Self::V_sidebar, Self::V_conversation, Self::V_rightbar];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_sidebar => "sidebar",
            Self::V_conversation => "conversation",
            Self::V_rightbar => "rightbar",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_AnalyticsPreset {
    #[serde(rename = "creator")] V_creator,
    #[serde(rename = "ptc")] V_ptc,
    #[serde(rename = "minimal")] V_minimal,
    #[serde(rename = "standard")] V_standard,
}
impl T_AnalyticsPreset {
    pub const ALL: &'static [Self] = &[Self::V_creator, Self::V_ptc, Self::V_minimal, Self::V_standard];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_creator => "creator",
            Self::V_ptc => "ptc",
            Self::V_minimal => "minimal",
            Self::V_standard => "standard",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OnboardingPage {
    #[serde(rename = "onboarding_welcome")] V_onboarding_welcome,
    #[serde(rename = "onboarding_recharge")] V_onboarding_recharge,
    #[serde(rename = "onboarding_use_case")] V_onboarding_use_case,
    #[serde(rename = "onboarding_process")] V_onboarding_process,
}
impl T_OnboardingPage {
    pub const ALL: &'static [Self] = &[Self::V_onboarding_welcome, Self::V_onboarding_recharge, Self::V_onboarding_use_case, Self::V_onboarding_process];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_onboarding_welcome => "onboarding_welcome",
            Self::V_onboarding_recharge => "onboarding_recharge",
            Self::V_onboarding_use_case => "onboarding_use_case",
            Self::V_onboarding_process => "onboarding_process",
        }
    }
}
