#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_error_c57c1281ccb2::T_BrowserSessionErrorCode as BrowserSessionErrorCode;
// Initial code values for the comparison catalog. The public array is allocated in its module realm.
pub const BROWSER_SESSION_ERROR_CODES: &[&str] = &["BROWSER_FOREIGN_SESSION", "BROWSER_LOCKED", "BROWSER_OWNER_NOT_LIVE", "BROWSER_CLOSED", "BROWSER_CLEANUP_FAILED"];
pub(crate) fn init_BROWSER_SESSION_ERROR_CODES() -> crate::data_values::Value { super::constructor_identity::string_array(BROWSER_SESSION_ERROR_CODES) }
pub static C_BrowserSessionError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/browser-use-runtime/src/error.ts", "BrowserSessionError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| BrowserSessionError(&args[0], &args[1], cause)),
);
pub enum Tag_BrowserSessionError {}
impl ClassTag for Tag_BrowserSessionError { fn constructor() -> &'static NativeErrorConstructor { &C_BrowserSessionError } }
pub type T_BrowserSessionError<'a> = ClassInstance<'a, Tag_BrowserSessionError>;
pub fn BrowserSessionError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_BrowserSessionError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("BrowserSessionError"))),
        ],
    )
}
