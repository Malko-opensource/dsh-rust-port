#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_NativeError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/cua/src/native-client.ts", "NativeError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| NativeError(&args[0], &args[1], cause)),
);
pub enum Tag_NativeError {}
impl ClassTag for Tag_NativeError { fn constructor() -> &'static NativeErrorConstructor { &C_NativeError } }
pub type T_NativeError<'a> = ClassInstance<'a, Tag_NativeError>;
pub fn NativeError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_NativeError, true,
        join_text([p0.clone(), WireText::from(": "), p1.clone()]), p2,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("NativeError"))),
        ],
    )
}
