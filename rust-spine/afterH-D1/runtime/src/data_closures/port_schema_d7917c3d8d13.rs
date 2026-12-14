//! Pinned ECMAScript data module. Mutable exports belong to the caller's module realm.
#![allow(non_snake_case, unused_imports)]
use crate::data_values::{Declaration as D, Modules, Value};
pub static DECLARATIONS: crate::data_values::Declarations = &[
    ("@allocation:0", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Chat key (bot|chatId) or bare chat id; omit to use your home chat."))])),
    ("chatParameter", false, false, D::Ref("@allocation:0")),
    ("@allocation:2", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Message key (bot|id) or the per-chat seq number shown as #12."))])),
    ("@allocation:3", false, false, D::Object(&[("chat", D::Ref("chatParameter"))])),
    ("@allocation:4", false, false, D::Object(&[("message", D::Ref("@allocation:2")), ("chat", D::Ref("chatParameter"))])),
    ("imReadParameters", true, false, D::Ref("@allocation:4")),
    ("@allocation:6", false, false, D::Object(&[("chat", D::Ref("chatParameter"))])),
    ("@allocation:7", false, false, D::Object(&[("type", D::Text("integer")), ("description", D::Text("Only messages with a lower seq than this cursor."))])),
    ("@allocation:8", false, false, D::Object(&[("type", D::Text("integer")), ("description", D::Text("Only messages with a higher seq than this cursor."))])),
    ("@allocation:9", false, false, D::Object(&[("type", D::Text("integer")), ("description", D::Text("Page size, within the operator-configured history limit."))])),
    ("@allocation:10", false, false, D::Object(&[("chat", D::Ref("chatParameter")), ("before", D::Ref("@allocation:7")), ("after", D::Ref("@allocation:8")), ("limit", D::Ref("@allocation:9"))])),
    ("imHistoryParameters", true, false, D::Ref("@allocation:10")),
    ("@allocation:12", false, false, D::Object(&[("chat", D::Ref("chatParameter"))])),
    ("@allocation:13", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Keep only members whose name carries this text; use it instead of paging a large chat by hand."))])),
    ("@allocation:14", false, false, D::Object(&[("chat", D::Ref("chatParameter")), ("query", D::Ref("@allocation:13"))])),
    ("imMembersParameters", true, false, D::Ref("@allocation:14")),
    ("@allocation:16", false, false, D::Object(&[("chat", D::Ref("chatParameter"))])),
    ("@allocation:17", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Complete markdown to publish as one message."))])),
    ("@allocation:18", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Thread id to publish into; omit to answer in the thread this session answered last, or the chat itself when none."))])),
    ("@allocation:19", false, false, D::Object(&[("chat", D::Ref("chatParameter")), ("text", D::Ref("@allocation:17")), ("thread", D::Ref("@allocation:18"))])),
    ("imSendParameters", true, false, D::Ref("@allocation:19")),
    ("@allocation:21", false, false, D::Object(&[("chat", D::Ref("chatParameter"))])),
    ("@allocation:22", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Message to answer, by key (bot|id) or seq."))])),
    ("@allocation:23", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Complete markdown reply."))])),
    ("@allocation:24", false, false, D::Object(&[("type", D::Text("boolean")), ("description", D::Text("Also answer inside that message thread."))])),
    ("@allocation:25", false, false, D::Object(&[("chat", D::Ref("chatParameter")), ("message", D::Ref("@allocation:22")), ("text", D::Ref("@allocation:23")), ("thread", D::Ref("@allocation:24"))])),
    ("imReplyParameters", true, false, D::Ref("@allocation:25")),
    ("@allocation:27", false, false, D::Object(&[("chat", D::Ref("chatParameter"))])),
    ("@allocation:28", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Local path of the file to publish."))])),
    ("@allocation:29", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Message to answer, by key or seq; omit to publish in the thread this session answered last, or the chat itself when none."))])),
    ("@allocation:30", false, false, D::Object(&[("chat", D::Ref("chatParameter")), ("path", D::Ref("@allocation:28")), ("quote", D::Ref("@allocation:29"))])),
    ("imSendFileParameters", true, false, D::Ref("@allocation:30")),
    ("@allocation:32", false, false, D::Object(&[("chat", D::Ref("chatParameter"))])),
    ("@allocation:33", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Stable media id such as 12.1 from [图片 #12.1]."))])),
    ("@allocation:34", false, false, D::Object(&[("chat", D::Ref("chatParameter")), ("id", D::Ref("@allocation:33"))])),
    ("imReadImageParameters", true, false, D::Ref("@allocation:34")),
    ("@allocation:36", false, false, D::Object(&[("chat", D::Ref("chatParameter"))])),
    ("@allocation:37", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Stable media id such as 12.2 from [文件 #12.2 report.pdf]."))])),
    ("@allocation:38", false, false, D::Object(&[("chat", D::Ref("chatParameter")), ("id", D::Ref("@allocation:37"))])),
    ("imReadFileParameters", true, false, D::Ref("@allocation:38")),
    ("@allocation:40", false, false, D::Object(&[("type", D::Text("string")), ("const", D::Text("error")), ("required", D::Bool(true))])),
    ("@allocation:41", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("ImError code: configuration, ownership, access, unavailable, capacity, persistence or conflict."))])),
    ("@allocation:42", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true))])),
    ("@allocation:43", false, false, D::Object(&[("status", D::Ref("@allocation:40")), ("code", D::Ref("@allocation:41")), ("message", D::Ref("@allocation:42"))])),
    ("@allocation:44", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:43"))])),
    ("errorValue", true, false, D::Ref("@allocation:44")),
    ("@allocation:46", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Platform user id the mention addresses."))])),
    ("@allocation:47", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Display name the platform showed for it."))])),
    ("@allocation:48", false, false, D::Object(&[("id", D::Ref("@allocation:46")), ("name", D::Ref("@allocation:47"))])),
    ("@allocation:49", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:48"))])),
    ("mentionValue", true, false, D::Ref("@allocation:49")),
    ("@allocation:51", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Global message key (bot|id)."))])),
    ("@allocation:52", false, false, D::Object(&[("type", D::Text("integer")), ("required", D::Bool(true)), ("description", D::Text("Per-chat sequence number, shown as #seq."))])),
    ("@allocation:53", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true))])),
    ("@allocation:54", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Sender display name or platform user id."))])),
    ("@allocation:55", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true))])),
    ("@allocation:56", false, false, D::Object(&[("type", D::Text("boolean")), ("required", D::Bool(true))])),
    ("@allocation:57", false, false, D::Object(&[("type", D::Text("integer")), ("required", D::Bool(true))])),
    ("@allocation:58", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true))])),
    ("@allocation:59", false, false, D::Object(&[("type", D::Text("array")), ("items", D::Ref("mentionValue")), ("required", D::Bool(true)), ("description", D::Text("People this message mentions; a mention of the bot itself is not listed."))])),
    ("@allocation:60", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Quoted message key."))])),
    ("@allocation:61", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Thread the message belongs to."))])),
    ("@allocation:62", false, false, D::Object(&[("type", D::Text("string"))])),
    ("@allocation:63", false, false, D::Object(&[("type", D::Text("array")), ("items", D::Ref("@allocation:62")), ("required", D::Bool(true)), ("description", D::Text("Media labels of the message, e.g. [图片 #12.1]."))])),
    ("@allocation:64", false, false, D::Object(&[("key", D::Ref("@allocation:51")), ("seq", D::Ref("@allocation:52")), ("chat", D::Ref("@allocation:53")), ("sender", D::Ref("@allocation:54")), ("senderId", D::Ref("@allocation:55")), ("self", D::Ref("@allocation:56")), ("time", D::Ref("@allocation:57")), ("text", D::Ref("@allocation:58")), ("mentions", D::Ref("@allocation:59")), ("quote", D::Ref("@allocation:60")), ("thread", D::Ref("@allocation:61")), ("media", D::Ref("@allocation:63"))])),
    ("@allocation:65", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:64"))])),
    ("messageValue", true, false, D::Ref("@allocation:65")),
    ("@allocation:67", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:64")), ("required", D::Bool(true))])),
    ("@allocation:68", false, false, D::Object(&[("message", D::Ref("@allocation:67"))])),
    ("@allocation:69", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:68"))])),
    ("@allocation:70", false, false, D::Array(&[D::Ref("@allocation:69"), D::Ref("errorValue")])),
    ("@allocation:71", false, false, D::Object(&[("oneOf", D::Ref("@allocation:70"))])),
    ("imReadOutput", true, false, D::Ref("@allocation:71")),
    ("@allocation:73", false, false, D::Object(&[("type", D::Text("array")), ("items", D::Ref("messageValue")), ("required", D::Bool(true))])),
    ("@allocation:74", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true))])),
    ("@allocation:75", false, false, D::Object(&[("type", D::Text("integer")), ("required", D::Bool(true)), ("description", D::Text("Messages this page holds."))])),
    ("@allocation:76", false, false, D::Object(&[("messages", D::Ref("@allocation:73")), ("chat", D::Ref("@allocation:74")), ("total", D::Ref("@allocation:75"))])),
    ("@allocation:77", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:76"))])),
    ("@allocation:78", false, false, D::Array(&[D::Ref("@allocation:77"), D::Ref("errorValue")])),
    ("@allocation:79", false, false, D::Object(&[("oneOf", D::Ref("@allocation:78"))])),
    ("imHistoryOutput", true, false, D::Ref("@allocation:79")),
    ("@allocation:81", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true))])),
    ("@allocation:82", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Platform user id a mention addresses."))])),
    ("@allocation:83", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Display name the platform shows for them."))])),
    ("@allocation:84", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Markdown that mentions this person; paste it into a message to notify them."))])),
    ("@allocation:85", false, false, D::Object(&[("id", D::Ref("@allocation:82")), ("name", D::Ref("@allocation:83")), ("mention", D::Ref("@allocation:84"))])),
    ("@allocation:86", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:85"))])),
    ("@allocation:87", false, false, D::Object(&[("type", D::Text("array")), ("required", D::Bool(true)), ("description", D::Text("Members in platform order, stopped at the configured bound.")), ("items", D::Ref("@allocation:86"))])),
    ("@allocation:88", false, false, D::Object(&[("type", D::Text("integer")), ("required", D::Bool(true)), ("description", D::Text("Members this answer holds."))])),
    ("@allocation:89", false, false, D::Object(&[("type", D::Text("boolean")), ("required", D::Bool(true)), ("description", D::Text("Whether the chat lists further members."))])),
    ("@allocation:90", false, false, D::Object(&[("chat", D::Ref("@allocation:81")), ("members", D::Ref("@allocation:87")), ("total", D::Ref("@allocation:88")), ("more", D::Ref("@allocation:89"))])),
    ("@allocation:91", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:90"))])),
    ("@allocation:92", false, false, D::Array(&[D::Ref("@allocation:91"), D::Ref("errorValue")])),
    ("@allocation:93", false, false, D::Object(&[("oneOf", D::Ref("@allocation:92"))])),
    ("imMembersOutput", true, false, D::Ref("@allocation:93")),
    ("@allocation:95", false, false, D::Array(&[D::Text("confirmed"), D::Text("failed"), D::Text("uncertain"), D::Text("partial")])),
    ("@allocation:96", false, false, D::Object(&[("type", D::Text("string")), ("enum", D::Ref("@allocation:95")), ("required", D::Bool(true))])),
    ("@allocation:97", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Stored key of the published message."))])),
    ("@allocation:98", false, false, D::Object(&[("type", D::Text("integer")), ("description", D::Text("Per-chat seq of the published message."))])),
    ("@allocation:99", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("One-line summary of what the platform could not render natively."))])),
    ("@allocation:100", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Why the publication failed, is partial, or is uncertain."))])),
    ("@allocation:101", false, false, D::Object(&[("status", D::Ref("@allocation:96")), ("message", D::Ref("@allocation:97")), ("seq", D::Ref("@allocation:98")), ("report", D::Ref("@allocation:99")), ("error", D::Ref("@allocation:100"))])),
    ("@allocation:102", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:101"))])),
    ("@allocation:103", false, false, D::Array(&[D::Ref("@allocation:102"), D::Ref("errorValue")])),
    ("@allocation:104", false, false, D::Object(&[("oneOf", D::Ref("@allocation:103"))])),
    ("imSendOutput", true, false, D::Ref("@allocation:104")),
    ("@allocation:106", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true))])),
    ("@allocation:107", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true))])),
    ("@allocation:108", false, false, D::Object(&[("type", D::Text("string")), ("const", D::Text("image")), ("required", D::Bool(true))])),
    ("@allocation:109", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(true)), ("required", D::Bool(true))])),
    ("@allocation:110", false, false, D::Object(&[("type", D::Ref("@allocation:108")), ("attachment", D::Ref("@allocation:109"))])),
    ("@allocation:111", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:110"))])),
    ("@allocation:112", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Why the media element was not admitted as an image."))])),
    ("@allocation:113", false, false, D::Object(&[("id", D::Ref("@allocation:106")), ("chat", D::Ref("@allocation:107")), ("image", D::Ref("@allocation:111")), ("skipped", D::Ref("@allocation:112"))])),
    ("@allocation:114", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:113"))])),
    ("@allocation:115", false, false, D::Array(&[D::Ref("@allocation:114"), D::Ref("errorValue")])),
    ("@allocation:116", false, false, D::Object(&[("oneOf", D::Ref("@allocation:115"))])),
    ("imReadImageOutput", true, false, D::Ref("@allocation:116")),
    ("@allocation:118", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true))])),
    ("@allocation:119", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true))])),
    ("@allocation:120", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Display name of the stored copy."))])),
    ("@allocation:121", false, false, D::Object(&[("type", D::Text("integer")), ("required", D::Bool(true)), ("description", D::Text("Exact byte length of the stored copy."))])),
    ("@allocation:122", false, false, D::Object(&[("type", D::Text("string")), ("required", D::Bool(true)), ("description", D::Text("Content digest of the stored copy."))])),
    ("@allocation:123", false, false, D::Object(&[("name", D::Ref("@allocation:120")), ("bytes", D::Ref("@allocation:121")), ("attachmentId", D::Ref("@allocation:122"))])),
    ("@allocation:124", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:123"))])),
    ("@allocation:125", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Path of the saved copy in your workspace; read it with your file tools."))])),
    ("@allocation:126", false, false, D::Object(&[("type", D::Text("string")), ("description", D::Text("Why the media element was not admitted as a file."))])),
    ("@allocation:127", false, false, D::Object(&[("id", D::Ref("@allocation:118")), ("chat", D::Ref("@allocation:119")), ("file", D::Ref("@allocation:124")), ("path", D::Ref("@allocation:125")), ("skipped", D::Ref("@allocation:126"))])),
    ("@allocation:128", false, false, D::Object(&[("type", D::Text("object")), ("additionalProperties", D::Bool(false)), ("properties", D::Ref("@allocation:127"))])),
    ("@allocation:129", false, false, D::Array(&[D::Ref("@allocation:128"), D::Ref("errorValue")])),
    ("@allocation:130", false, false, D::Object(&[("oneOf", D::Ref("@allocation:129"))])),
    ("imReadFileOutput", true, false, D::Ref("@allocation:130")),
];
pub fn C_imReadParameters(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imReadParameters"].clone()
}
pub fn C_imHistoryParameters(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imHistoryParameters"].clone()
}
pub fn C_imMembersParameters(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imMembersParameters"].clone()
}
pub fn C_imSendParameters(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imSendParameters"].clone()
}
pub fn C_imReplyParameters(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imReplyParameters"].clone()
}
pub fn C_imSendFileParameters(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imSendFileParameters"].clone()
}
pub fn C_imReadImageParameters(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imReadImageParameters"].clone()
}
pub fn C_imReadFileParameters(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imReadFileParameters"].clone()
}
pub fn C_errorValue(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["errorValue"].clone()
}
pub fn C_mentionValue(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["mentionValue"].clone()
}
pub fn C_messageValue(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["messageValue"].clone()
}
pub fn C_imReadOutput(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imReadOutput"].clone()
}
pub fn C_imHistoryOutput(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imHistoryOutput"].clone()
}
pub fn C_imMembersOutput(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imMembersOutput"].clone()
}
pub fn C_imSendOutput(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imSendOutput"].clone()
}
pub fn C_imReadImageOutput(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imReadImageOutput"].clone()
}
pub fn C_imReadFileOutput(realm: &mut Modules) -> Value {
    realm.load("packages/experimental/im/src/schema.ts").expect("generated data module")["imReadFileOutput"].clone()
}
pub use crate::wire_records::port_schema_d7917c3d8d13::T_ImReadInput as T_ImReadInput;
pub use crate::wire_records::port_schema_d7917c3d8d13::T_ImHistoryInput as T_ImHistoryInput;
pub use crate::wire_records::port_schema_d7917c3d8d13::T_ImMembersInput as T_ImMembersInput;
pub use crate::wire_records::port_schema_d7917c3d8d13::T_ImSendInput as T_ImSendInput;
pub use crate::wire_records::port_schema_d7917c3d8d13::T_ImReplyInput as T_ImReplyInput;
pub use crate::wire_records::port_schema_d7917c3d8d13::T_ImSendFileInput as T_ImSendFileInput;
pub use crate::wire_records::port_schema_d7917c3d8d13::T_ImReadImageInput as T_ImReadImageInput;
pub use crate::wire_records::port_schema_d7917c3d8d13::T_ImReadFileInput as T_ImReadFileInput;
