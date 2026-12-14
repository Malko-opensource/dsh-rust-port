#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_CollapseTiming {
    #[serde(rename = "completion")] V_completion,
    #[serde(rename = "next-input")] V_next_input,
}
impl T_CollapseTiming {
    pub const ALL: &'static [Self] = &[Self::V_completion, Self::V_next_input];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_completion => "completion",
            Self::V_next_input => "next-input",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FoldedReplies {
    #[serde(rename = "all")] V_all,
    #[serde(rename = "final")] V_final,
}
impl T_FoldedReplies {
    pub const ALL: &'static [Self] = &[Self::V_all, Self::V_final];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_all => "all",
            Self::V_final => "final",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TranscriptViewMode {
    #[serde(rename = "compact")] V_compact,
    #[serde(rename = "standard")] V_standard,
    #[serde(rename = "detailed")] V_detailed,
    #[serde(rename = "verbose")] V_verbose,
}
impl T_TranscriptViewMode {
    pub const ALL: &'static [Self] = &[Self::V_compact, Self::V_standard, Self::V_detailed, Self::V_verbose];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_compact => "compact",
            Self::V_standard => "standard",
            Self::V_detailed => "detailed",
            Self::V_verbose => "verbose",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PerformanceUsageMode {
    #[serde(rename = "compact")] V_compact,
    #[serde(rename = "detailed")] V_detailed,
}
impl T_PerformanceUsageMode {
    pub const ALL: &'static [Self] = &[Self::V_compact, Self::V_detailed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_compact => "compact",
            Self::V_detailed => "detailed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LinkOpening {
    #[serde(rename = "sidebar")] V_sidebar,
    #[serde(rename = "new-tab")] V_new_tab,
}
impl T_LinkOpening {
    pub const ALL: &'static [Self] = &[Self::V_sidebar, Self::V_new_tab];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_sidebar => "sidebar",
            Self::V_new_tab => "new-tab",
        }
    }
}
