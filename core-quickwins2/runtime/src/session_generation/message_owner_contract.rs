// Generated from the released Session message validators and their slot selectors.
fn physical_source_slot(name: &str) -> Option<Slot> {
    match name {
        "user/message" => Some(Slot::Data),
        "system/message" | "assistant/message" | "tool/result" => Some(Slot::One("message")),
        "agent/inbox/spliced" => Some(Slot::Many("inserted")),
        "session/title-llm-request" => Some(Slot::Many("messages")),
        _ => None,
    }
}
fn logical_source_slot(name: &str) -> Option<Slot> {
    match name {
        "user/message" => Some(Slot::Data),
        "developer/message" | "system/message" | "assistant/message" | "tool/result" => Some(Slot::One("message")),
        "agent/inbox/spliced" => Some(Slot::Many("inserted")),
        "session/title-llm-request" => Some(Slot::Many("messages")),
        _ => None,
    }
}
fn participates(name: &str) -> bool { matches!(name, "user/message" | "system/message" | "assistant/message" | "tool/result" | "agent/inbox/spliced" | "session/title-llm-request" | "developer/message" | "compaction/summary" | "assistant/attempt" | "request/header") }
const BAD_SOURCE: &str = "format v4 message requires a producer-owned source kind";
fn change_role(item: &str) -> String { format!("format v4 {} requires developer role", item) }
fn change_name(item: &str) -> String { format!("format v4 {} requires a nonempty toolName", item) }
const INLINE_TOOL: &str = "format v4 tool-addition must omit inline tool definitions";
const ORDINARY_ROLE: &str = "format v4 developer/message and developer role must occur together";
const BAD_DEVELOPER: &str = "format v4 developer message requires id, role, content, and a producer-owned source";
const DEVELOPER_DATA: &str = "format v4 developer/message data must be an object";
const DEVELOPER_MESSAGE: &str = "format v4 developer/message requires turn, step, and a developer message";
fn positive_coordinate(item: &str) -> String { format!("developer/message {} must be positive", item) }
const UNEXPECTED_HEADER: &str = "format v4 developer/message must omit headerSeq without tool additions";
const STREAM_CHANGE: &str = "format v4 tool-change blocks require developer role";
const DEFER_LOADING: &str = "format v4 tool deferLoading must be true when present";
const ONE_MESSAGE: &str = " requires a message";
const MESSAGE_ARRAY: &str = " requires message array";
const MESSAGE_OBJECTS: &str = " requires message objects";
const COORDINATES: &[&str] = &["turn", "step"];
