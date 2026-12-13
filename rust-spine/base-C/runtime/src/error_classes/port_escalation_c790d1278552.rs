#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_escalation_c790d1278552::T_SandboxEscalationErrorCode as SandboxEscalationErrorCode;
pub use crate::contracts::port_escalation_c790d1278552::T_EscalationOutcome as EscalationOutcome;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const SANDBOX_ESCALATION_ERROR_CODES: &[&str] = &["SANDBOX_ESCALATION_INVALID_ARGUMENT", "SANDBOX_ESCALATION_UNAVAILABLE", "SANDBOX_ESCALATION_REJECTED", "SANDBOX_ESCALATION_CANCELLED"];
pub(crate) fn init_SANDBOX_ESCALATION_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(SANDBOX_ESCALATION_ERROR_CODES) }
pub static C_SandboxEscalationError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/sandbox/sandbox/src/escalation.ts", "SandboxEscalationError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, _cause| (args.len() == 2).then(|| SandboxEscalationError(&args[0], &args[1])),
);
pub enum Tag_SandboxEscalationError {}
impl ClassTag for Tag_SandboxEscalationError { fn constructor() -> &'static NativeErrorConstructor { &C_SandboxEscalationError } }
pub type T_SandboxEscalationError<'a> = ClassInstance<'a, Tag_SandboxEscalationError>;
pub fn SandboxEscalationError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_SandboxEscalationError, true,
        p0.clone(), None,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SandboxEscalationError"))),
        ],
    )
}
