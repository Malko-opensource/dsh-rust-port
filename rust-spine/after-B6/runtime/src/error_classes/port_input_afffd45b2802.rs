#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_SpeechInputError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/speech-to-text-sensevoice/src/input.ts", "SpeechInputError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| SpeechInputError(args.first(), cause)),
);
pub enum Tag_SpeechInputError {}
impl ClassTag for Tag_SpeechInputError { fn constructor() -> &'static NativeErrorConstructor { &C_SpeechInputError } }
pub type T_SpeechInputError<'a> = ClassInstance<'a, Tag_SpeechInputError>;
pub fn SpeechInputError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_SpeechInputError, message, cause, [
    ])
}
