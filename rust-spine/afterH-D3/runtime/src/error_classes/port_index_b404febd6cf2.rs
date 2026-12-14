#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_index_b404febd6cf2::T_DirectoryPickerErrorCode as DirectoryPickerErrorCode;
pub static C_DirectoryPickerError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/host/directory-picker/src/index.ts", "DirectoryPickerError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 3).then(|| DirectoryPickerError(&args[0], &args[1], &args[2])),
);
pub enum Tag_DirectoryPickerError {}
impl ClassTag for Tag_DirectoryPickerError { fn constructor() -> &'static NativeErrorConstructor { &C_DirectoryPickerError } }
pub type T_DirectoryPickerError<'a> = ClassInstance<'a, Tag_DirectoryPickerError>;
pub fn DirectoryPickerError(p0: &WireText, p1: &WireText, p2: &WireText) -> NativeError {
    NativeError::registered(
        &C_DirectoryPickerError, false,
        p2.clone(), None,
        [
            ("code", Some(p0.clone())),
            ("path", Some(p1.clone())),
            ("name", Some(WireText::from("DirectoryPickerError"))),
        ],
    )
}
