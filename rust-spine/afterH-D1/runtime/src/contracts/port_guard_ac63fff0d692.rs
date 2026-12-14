#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PluginToolErrorCode {
    #[serde(rename = "PLUGIN_TOOL_FAILED")] V_PLUGIN_TOOL_FAILED,
    #[serde(rename = "PLUGIN_TOOL_INVALID_RESULT")] V_PLUGIN_TOOL_INVALID_RESULT,
}
impl T_PluginToolErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_PLUGIN_TOOL_FAILED, Self::V_PLUGIN_TOOL_INVALID_RESULT];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_PLUGIN_TOOL_FAILED => "PLUGIN_TOOL_FAILED",
            Self::V_PLUGIN_TOOL_INVALID_RESULT => "PLUGIN_TOOL_INVALID_RESULT",
        }
    }
}
