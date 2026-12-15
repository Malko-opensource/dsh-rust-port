#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_MarketIndexError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/util/plugin-market-index/src/index.ts", "MarketIndexError", &super::ERROR_CONSTRUCTOR,
    |args, _cause| (args.len() == 2).then(|| MarketIndexError(&args[0], &args[1])),
);
pub enum Tag_MarketIndexError {}
impl ClassTag for Tag_MarketIndexError { fn constructor() -> &'static NativeErrorConstructor { &C_MarketIndexError } }
pub type T_MarketIndexError<'a> = ClassInstance<'a, Tag_MarketIndexError>;
pub fn MarketIndexError(p0: &WireText, p1: &WireText) -> NativeError {
    NativeError::registered(
        &C_MarketIndexError, false,
        join_text([p0.clone(), WireText::from(" "), p1.clone()]), None,
        [
            ("path", Some(p0.clone())),
            ("reason", Some(p1.clone())),
            ("name", Some(WireText::from("MarketIndexError"))),
        ],
    )
}
