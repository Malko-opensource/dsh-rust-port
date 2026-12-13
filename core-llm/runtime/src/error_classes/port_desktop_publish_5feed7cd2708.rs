#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_DesktopPublishError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "apps/desktop-publisher/src/desktop-publish.ts", "DesktopPublishError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| DesktopPublishError(&args[0], &args[1])),
);
pub enum Tag_DesktopPublishError {}
impl ClassTag for Tag_DesktopPublishError { fn constructor() -> &'static NativeErrorConstructor { &C_DesktopPublishError } }
pub type T_DesktopPublishError<'a> = ClassInstance<'a, Tag_DesktopPublishError>;
pub fn DesktopPublishError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_DesktopPublishError, false,
        p1.clone(), None,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("DesktopPublishError"))),
        ],
    )
}
