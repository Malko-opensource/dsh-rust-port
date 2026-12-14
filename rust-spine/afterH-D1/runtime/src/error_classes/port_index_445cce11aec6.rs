#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_index_445cce11aec6::T_SandboxMode as SandboxMode;
pub use crate::contracts::port_index_445cce11aec6::T_SandboxEnforcement as SandboxEnforcement;
pub use crate::contracts::port_index_445cce11aec6::T_SandboxPreparationErrorCode as SandboxPreparationErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const SANDBOX_PREPARATION_ERROR_CODES: &[&str] = &["SANDBOX_PREPARATION_FAILED", "SANDBOX_INVALID_TEMP_ROOT"];
pub(crate) fn init_SANDBOX_PREPARATION_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(SANDBOX_PREPARATION_ERROR_CODES) }
pub static C_SandboxPreparationError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/sandbox/sandbox/src/index.ts", "SandboxPreparationError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| SandboxPreparationError(&args[0], &args[1], cause)),
);
pub enum Tag_SandboxPreparationError {}
impl ClassTag for Tag_SandboxPreparationError { fn constructor() -> &'static NativeErrorConstructor { &C_SandboxPreparationError } }
pub type T_SandboxPreparationError<'a> = ClassInstance<'a, Tag_SandboxPreparationError>;
pub fn SandboxPreparationError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SandboxPreparationError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SandboxPreparationError"))),
        ],
    )
}
