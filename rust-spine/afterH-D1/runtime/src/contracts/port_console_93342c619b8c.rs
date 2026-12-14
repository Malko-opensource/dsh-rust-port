#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RuntimeConsoleType {
    #[serde(rename = "log")] V_log,
    #[serde(rename = "debug")] V_debug,
    #[serde(rename = "info")] V_info,
    #[serde(rename = "error")] V_error,
    #[serde(rename = "warning")] V_warning,
    #[serde(rename = "dir")] V_dir,
    #[serde(rename = "dirxml")] V_dirxml,
    #[serde(rename = "table")] V_table,
    #[serde(rename = "trace")] V_trace,
    #[serde(rename = "clear")] V_clear,
    #[serde(rename = "startGroup")] V_startGroup,
    #[serde(rename = "startGroupCollapsed")] V_startGroupCollapsed,
    #[serde(rename = "endGroup")] V_endGroup,
    #[serde(rename = "assert")] V_assert,
    #[serde(rename = "profile")] V_profile,
    #[serde(rename = "profileEnd")] V_profileEnd,
    #[serde(rename = "count")] V_count,
    #[serde(rename = "timeEnd")] V_timeEnd,
}
impl T_RuntimeConsoleType {
    pub const ALL: &'static [Self] = &[Self::V_log, Self::V_debug, Self::V_info, Self::V_error, Self::V_warning, Self::V_dir, Self::V_dirxml, Self::V_table, Self::V_trace, Self::V_clear, Self::V_startGroup, Self::V_startGroupCollapsed, Self::V_endGroup, Self::V_assert, Self::V_profile, Self::V_profileEnd, Self::V_count, Self::V_timeEnd];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_log => "log",
            Self::V_debug => "debug",
            Self::V_info => "info",
            Self::V_error => "error",
            Self::V_warning => "warning",
            Self::V_dir => "dir",
            Self::V_dirxml => "dirxml",
            Self::V_table => "table",
            Self::V_trace => "trace",
            Self::V_clear => "clear",
            Self::V_startGroup => "startGroup",
            Self::V_startGroupCollapsed => "startGroupCollapsed",
            Self::V_endGroup => "endGroup",
            Self::V_assert => "assert",
            Self::V_profile => "profile",
            Self::V_profileEnd => "profileEnd",
            Self::V_count => "count",
            Self::V_timeEnd => "timeEnd",
        }
    }
}
