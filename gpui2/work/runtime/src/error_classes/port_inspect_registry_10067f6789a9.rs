#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_inspect_registry_10067f6789a9::T_InspectErrorCode as InspectErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const INSPECT_ERROR_CODES: &[&str] = &["INSPECT_PROVIDER_NOT_FOUND", "INSPECT_METHOD_NOT_FOUND", "INSPECT_TARGET_NOT_FOUND", "INSPECT_INVALID_INPUT", "INSPECT_INVALID_OUTPUT", "INSPECT_CLIENT_UNAVAILABLE", "INSPECT_TIMEOUT", "INSPECT_FAILED"];
pub(crate) fn init_INSPECT_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(INSPECT_ERROR_CODES) }
pub static C_InspectError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/extensions/cordis-host-runner/src/inspect-registry.ts", "InspectError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| InspectError(&args[0], &args[1], cause)),
);
pub enum Tag_InspectError {}
impl ClassTag for Tag_InspectError { fn constructor() -> &'static NativeErrorConstructor { &C_InspectError } }
pub type T_InspectError<'a> = ClassInstance<'a, Tag_InspectError>;
pub fn InspectError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_InspectError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("InspectError"))),
        ],
    )
}
