#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_SpeechTranscriptionError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/speech-to-text/src/failure.ts", "SpeechTranscriptionError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() == 2).then(|| SpeechTranscriptionError(&args[0], &args[1], cause)),
);
pub enum Tag_SpeechTranscriptionError {}
impl ClassTag for Tag_SpeechTranscriptionError { fn constructor() -> &'static NativeErrorConstructor { &C_SpeechTranscriptionError } }
pub type T_SpeechTranscriptionError<'a> = ClassInstance<'a, Tag_SpeechTranscriptionError>;
pub fn SpeechTranscriptionError(p0: &WireText, p1: &WireText, p2: Option<NativeCause>) -> NativeError {
    NativeError::registered(
        &C_SpeechTranscriptionError, false,
        p1.clone(), p2,
        [
            ("code", Some(p0.clone())),
            ("name", Some(WireText::from("SpeechTranscriptionError"))),
        ],
    )
}
