#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_SpeechSynthesisError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/text-to-speech/src/failure.ts", "SpeechSynthesisError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| SpeechSynthesisError(&args[0], &args[1], cause)),
);
pub enum Tag_SpeechSynthesisError {}
impl ClassTag for Tag_SpeechSynthesisError { fn constructor() -> &'static NativeErrorConstructor { &C_SpeechSynthesisError } }
pub type T_SpeechSynthesisError<'a> = ClassInstance<'a, Tag_SpeechSynthesisError>;
pub fn SpeechSynthesisError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SpeechSynthesisError, false,
        p1.clone(), p2,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("SpeechSynthesisError"))),
        ],
    )
}
