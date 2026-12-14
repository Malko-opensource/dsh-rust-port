#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_index_289f2c51b6fd::T_PtcRuntimeErrorCode as PtcRuntimeErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const PTC_RUNTIME_ERROR_CODES: &[&str] = &["PTC_RUNTIME_UNAVAILABLE", "PTC_RUNTIME_CONFLICT", "PTC_RUNTIME_INVALID_ARGUMENT"];
pub(crate) fn init_PTC_RUNTIME_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(PTC_RUNTIME_ERROR_CODES) }
pub static C_PtcRuntimeError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/ptc-runtime/ptc-runtime/src/index.ts", "PtcRuntimeError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| PtcRuntimeError(&args[0], &args[1], cause)),
);
pub enum Tag_PtcRuntimeError {}
impl ClassTag for Tag_PtcRuntimeError { fn constructor() -> &'static NativeErrorConstructor { &C_PtcRuntimeError } }
pub type T_PtcRuntimeError<'a> = ClassInstance<'a, Tag_PtcRuntimeError>;
pub fn PtcRuntimeError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_PtcRuntimeError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("PtcRuntimeError"))),
        ],
    )
}
