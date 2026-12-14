#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_AcpModelConfigError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/acp/acp/src/model-control.ts", "AcpModelConfigError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 1).then(|| AcpModelConfigError(&args[0])),
);
pub enum Tag_AcpModelConfigError {}
impl ClassTag for Tag_AcpModelConfigError { fn constructor() -> &'static NativeErrorConstructor { &C_AcpModelConfigError } }
pub type T_AcpModelConfigError<'a> = ClassInstance<'a, Tag_AcpModelConfigError>;
pub fn AcpModelConfigError(p0: &WireText) -> NativeError {
    NativeError::registered(
        &C_AcpModelConfigError, false,
        p0.clone(), None,
        [
            ("name", Some(WireText::from("AcpModelConfigError"))),
        ],
    )
}
