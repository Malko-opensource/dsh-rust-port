#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ApiSessionNotFound: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/api/session-controller/src/agent.ts", "ApiSessionNotFound", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| ApiSessionNotFound(args.first(), cause)),
);
pub enum Tag_ApiSessionNotFound {}
impl ClassTag for Tag_ApiSessionNotFound { fn constructor() -> &'static NativeErrorConstructor { &C_ApiSessionNotFound } }
pub type T_ApiSessionNotFound<'a> = ClassInstance<'a, Tag_ApiSessionNotFound>;
pub fn ApiSessionNotFound(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_ApiSessionNotFound, message, cause, [
    ])
}
pub static C_ApiSessionSubagentOwnership: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/api/session-controller/src/agent.ts", "ApiSessionSubagentOwnership", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| ApiSessionSubagentOwnership(&args[0])),
);
pub enum Tag_ApiSessionSubagentOwnership {}
impl ClassTag for Tag_ApiSessionSubagentOwnership { fn constructor() -> &'static NativeErrorConstructor { &C_ApiSessionSubagentOwnership } }
pub type T_ApiSessionSubagentOwnership<'a> = ClassInstance<'a, Tag_ApiSessionSubagentOwnership>;
pub fn ApiSessionSubagentOwnership(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_ApiSessionSubagentOwnership, false,
        join_text([WireText::from("session \""), p0.clone(), WireText::from("\" is a subagent session; use subagent delivery")]), None,
        [
            ("sessionId", Some(p0.clone())),
        ],
    )
}
pub static C_ApiSessionPresetConflict: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/api/session-controller/src/agent.ts", "ApiSessionPresetConflict", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| ApiSessionPresetConflict(&args[0], &args[1])),
);
pub enum Tag_ApiSessionPresetConflict {}
impl ClassTag for Tag_ApiSessionPresetConflict { fn constructor() -> &'static NativeErrorConstructor { &C_ApiSessionPresetConflict } }
pub type T_ApiSessionPresetConflict<'a> = ClassInstance<'a, Tag_ApiSessionPresetConflict>;
pub fn ApiSessionPresetConflict(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_ApiSessionPresetConflict, false,
        join_text([WireText::from("the deployment composes no agent preset roster, so session \""), p0.clone(), WireText::from("\" cannot run preset \""), p1.clone(), WireText::from("\"")]), None,
        [
            ("sessionId", Some(p0.clone())),
            ("requestedPreset", Some(p1.clone())),
        ],
    )
}
