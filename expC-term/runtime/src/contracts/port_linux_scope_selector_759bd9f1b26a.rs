#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LinuxProbeTrigger {
    #[serde(rename = "first")] V_first,
    #[serde(rename = "scope-not-started")] V_scope_not_started,
    #[serde(rename = "new-listener")] V_new_listener,
    #[serde(rename = "launcher-changed")] V_launcher_changed,
}
impl T_LinuxProbeTrigger {
    pub const ALL: &'static [Self] = &[Self::V_first, Self::V_scope_not_started, Self::V_new_listener, Self::V_launcher_changed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_first => "first",
            Self::V_scope_not_started => "scope-not-started",
            Self::V_new_listener => "new-listener",
            Self::V_launcher_changed => "launcher-changed",
        }
    }
}
