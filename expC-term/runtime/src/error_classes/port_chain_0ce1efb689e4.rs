#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_RewriteRefusedError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/claude-code-mods/src/chain.ts", "RewriteRefusedError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| RewriteRefusedError(&args[0])),
);
pub enum Tag_RewriteRefusedError {}
impl ClassTag for Tag_RewriteRefusedError { fn constructor() -> &'static NativeErrorConstructor { &C_RewriteRefusedError } }
pub type T_RewriteRefusedError<'a> = ClassInstance<'a, Tag_RewriteRefusedError>;
pub fn RewriteRefusedError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_RewriteRefusedError, false,
        p0.clone(), None,
        [
            ("name", Some(WireText::from("RewriteRefusedError"))),
        ],
    )
}
