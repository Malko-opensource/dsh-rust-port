#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_WebError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/web/web/src/types.ts", "WebError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| WebError(&args[0], &args[1], cause)),
);
pub enum Tag_WebError {}
impl ClassTag for Tag_WebError { fn constructor() -> &'static NativeErrorConstructor { &C_WebError } }
pub type T_WebError<'a> = ClassInstance<'a, Tag_WebError>;
pub fn WebError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_WebError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("WebError"))),
        ],
    )
}
