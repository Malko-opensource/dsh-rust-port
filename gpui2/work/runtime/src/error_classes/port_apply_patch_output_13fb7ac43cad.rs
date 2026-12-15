#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_PatchToolError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/fs/tool-fs/src/apply-patch-output.ts", "PatchToolError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| PatchToolError(&args[0], &args[1], cause)),
);
pub enum Tag_PatchToolError {}
impl ClassTag for Tag_PatchToolError { fn constructor() -> &'static NativeErrorConstructor { &C_PatchToolError } }
pub type T_PatchToolError<'a> = ClassInstance<'a, Tag_PatchToolError>;
pub fn PatchToolError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_PatchToolError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("PatchToolError"))),
        ],
    )
}
