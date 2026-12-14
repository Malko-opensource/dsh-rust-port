#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_RuntimeOperation, V0 => "evaluate", V1 => "get-properties", V2 => "call-function", V3 => "await-promise", V4 => "release-object", V5 => "release-object-group", V6 => "global-lexical-scope-names");
crate::wire_choices!(T_ConsoleOperation, V0 => "events", V1 => "exceptions", V2 => "clear");
crate::wire_choices!(T_SourceOperation, V0 => "catalog", V1 => "content", V2 => "source-map");
crate::wire_choices!(T_DebuggerOperation, V0 => "breakpoint", V1 => "pause", V2 => "resume", V3 => "step", V4 => "call-frame");
crate::named_wire_record!(T_InspectorRealmCapabilities {
    #[serde(rename = "runtime", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runtime: Vec<T_RuntimeOperation>,
    #[serde(rename = "console", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_console: Vec<T_ConsoleOperation>,
    #[serde(rename = "sources", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sources: Vec<T_SourceOperation>,
    #[serde(rename = "debugger", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_debugger: Vec<T_DebuggerOperation>,
});
