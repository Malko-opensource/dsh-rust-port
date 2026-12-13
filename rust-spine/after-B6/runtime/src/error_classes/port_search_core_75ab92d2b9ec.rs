#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub use crate::contracts::port_search_core_75ab92d2b9ec::T_SearchErrorCode as SearchErrorCode;
pub static C_SearchError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/fs/tool-fs-search/src/search-core.ts", "SearchError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| SearchError(&args[0], &args[1], cause)),
);
pub enum Tag_SearchError {}
impl ClassTag for Tag_SearchError { fn constructor() -> &'static NativeErrorConstructor { &C_SearchError } }
pub type T_SearchError<'a> = ClassInstance<'a, Tag_SearchError>;
pub fn SearchError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SearchError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("SearchError"))),
        ],
    )
}
