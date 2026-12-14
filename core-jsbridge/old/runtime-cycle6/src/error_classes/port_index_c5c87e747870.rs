#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_AuthorizationError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/credentials/authorization/src/index.ts", "AuthorizationError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| AuthorizationError(&args[0], &args[1], cause)),
);
pub enum Tag_AuthorizationError {}
impl ClassTag for Tag_AuthorizationError { fn constructor() -> &'static NativeErrorConstructor { &C_AuthorizationError } }
pub type T_AuthorizationError<'a> = ClassInstance<'a, Tag_AuthorizationError>;
pub fn AuthorizationError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_AuthorizationError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("AuthorizationError"))),
        ],
    )
}
