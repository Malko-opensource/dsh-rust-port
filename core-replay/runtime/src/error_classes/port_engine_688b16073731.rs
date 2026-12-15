#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_OpDenied: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/claude-code-mods/src/engine.ts", "OpDenied", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| OpDenied(&args[0])),
);
pub enum Tag_OpDenied {}
impl ClassTag for Tag_OpDenied { fn constructor() -> &'static NativeErrorConstructor { &C_OpDenied } }
pub type T_OpDenied<'a> = ClassInstance<'a, Tag_OpDenied>;
pub fn OpDenied(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_OpDenied, false,
        p0.clone(), None,
        [
            ("reason", Some(p0.clone())),
            ("name", Some(WireText::from("OpDenied"))),
        ],
    )
}
