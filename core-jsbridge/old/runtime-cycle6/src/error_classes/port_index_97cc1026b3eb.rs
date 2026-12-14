#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_CreationRecommendationError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/extensions/creation-recommendations/src/index.ts", "CreationRecommendationError", &super::port_index_9fc3a0eae0d5::C_HarnessError,
    |args, cause| (args.len() == 2).then(|| CreationRecommendationError(&args[0], &args[1], cause)),
);
pub enum Tag_CreationRecommendationError {}
impl ClassTag for Tag_CreationRecommendationError { fn constructor() -> &'static NativeErrorConstructor { &C_CreationRecommendationError } }
pub type T_CreationRecommendationError<'a> = ClassInstance<'a, Tag_CreationRecommendationError>;
pub fn CreationRecommendationError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_CreationRecommendationError, true,
        p0.clone(), p2,
        [
            ("code", Some(p1.clone())),
            ("name", Some(WireText::from("CreationRecommendationError"))),
        ],
    )
}
