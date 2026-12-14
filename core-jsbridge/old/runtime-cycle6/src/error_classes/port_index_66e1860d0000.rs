#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_index_66e1860d0000::T_DeepSeekAuthErrorCode as DeepSeekAuthErrorCode;
pub static C_DeepSeekAuthError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/account/deepseek-auth/src/index.ts", "DeepSeekAuthError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| DeepSeekAuthError(&args[0], &args[1], cause)),
);
pub enum Tag_DeepSeekAuthError {}
impl ClassTag for Tag_DeepSeekAuthError { fn constructor() -> &'static NativeErrorConstructor { &C_DeepSeekAuthError } }
pub type T_DeepSeekAuthError<'a> = ClassInstance<'a, Tag_DeepSeekAuthError>;
pub fn DeepSeekAuthError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_DeepSeekAuthError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("DeepSeekAuthError"))),
        ],
    )
}
