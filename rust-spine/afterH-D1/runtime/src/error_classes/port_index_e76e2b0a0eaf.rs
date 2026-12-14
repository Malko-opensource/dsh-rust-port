#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_LspError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/lsp/lsp/src/index.ts", "LspError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| LspError(&args[0], &args[1], cause)),
);
pub enum Tag_LspError {}
impl ClassTag for Tag_LspError { fn constructor() -> &'static NativeErrorConstructor { &C_LspError } }
pub type T_LspError<'a> = ClassInstance<'a, Tag_LspError>;
pub fn LspError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_LspError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("LspError"))),
        ],
    )
}
