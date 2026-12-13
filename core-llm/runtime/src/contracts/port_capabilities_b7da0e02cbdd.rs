#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RuntimeOperation {
    #[serde(rename = "evaluate")] V_evaluate,
    #[serde(rename = "get-properties")] V_get_properties,
    #[serde(rename = "call-function")] V_call_function,
    #[serde(rename = "await-promise")] V_await_promise,
    #[serde(rename = "release-object")] V_release_object,
    #[serde(rename = "release-object-group")] V_release_object_group,
    #[serde(rename = "global-lexical-scope-names")] V_global_lexical_scope_names,
}
impl T_RuntimeOperation {
    pub const ALL: &'static [Self] = &[Self::V_evaluate, Self::V_get_properties, Self::V_call_function, Self::V_await_promise, Self::V_release_object, Self::V_release_object_group, Self::V_global_lexical_scope_names];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_evaluate => "evaluate",
            Self::V_get_properties => "get-properties",
            Self::V_call_function => "call-function",
            Self::V_await_promise => "await-promise",
            Self::V_release_object => "release-object",
            Self::V_release_object_group => "release-object-group",
            Self::V_global_lexical_scope_names => "global-lexical-scope-names",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ConsoleOperation {
    #[serde(rename = "events")] V_events,
    #[serde(rename = "exceptions")] V_exceptions,
    #[serde(rename = "clear")] V_clear,
}
impl T_ConsoleOperation {
    pub const ALL: &'static [Self] = &[Self::V_events, Self::V_exceptions, Self::V_clear];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_events => "events",
            Self::V_exceptions => "exceptions",
            Self::V_clear => "clear",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SourceOperation {
    #[serde(rename = "catalog")] V_catalog,
    #[serde(rename = "content")] V_content,
    #[serde(rename = "source-map")] V_source_map,
}
impl T_SourceOperation {
    pub const ALL: &'static [Self] = &[Self::V_catalog, Self::V_content, Self::V_source_map];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_catalog => "catalog",
            Self::V_content => "content",
            Self::V_source_map => "source-map",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DebuggerOperation {
    #[serde(rename = "breakpoint")] V_breakpoint,
    #[serde(rename = "pause")] V_pause,
    #[serde(rename = "resume")] V_resume,
    #[serde(rename = "step")] V_step,
    #[serde(rename = "call-frame")] V_call_frame,
}
impl T_DebuggerOperation {
    pub const ALL: &'static [Self] = &[Self::V_breakpoint, Self::V_pause, Self::V_resume, Self::V_step, Self::V_call_frame];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_breakpoint => "breakpoint",
            Self::V_pause => "pause",
            Self::V_resume => "resume",
            Self::V_step => "step",
            Self::V_call_frame => "call-frame",
        }
    }
}
