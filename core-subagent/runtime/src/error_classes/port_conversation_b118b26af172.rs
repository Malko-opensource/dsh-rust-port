#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]
use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};
pub static C_ExportConversationError: NativeErrorConstructor = NativeErrorConstructor::declared(
    "packages/experimental/deepseek-chat-import/src/conversation.ts", "ExportConversationError", &super::ERROR_CONSTRUCTOR,
    |args, cause| (args.len() <= 1).then(|| ExportConversationError(args.first(), cause)),
);
pub enum Tag_ExportConversationError {}
impl ClassTag for Tag_ExportConversationError { fn constructor() -> &'static NativeErrorConstructor { &C_ExportConversationError } }
pub type T_ExportConversationError<'a> = ClassInstance<'a, Tag_ExportConversationError>;
pub fn ExportConversationError(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {
    NativeError::inherited(&C_ExportConversationError, message, cause, [
        ("name", Some(WireText::from("ExportConversationError"))),
    ])
}
