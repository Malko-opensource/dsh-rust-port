<<<<
pub fn tool_error(message: &str) -> ToolOutcome {
    ToolOutcome {
        content: vec![json!({"type": "text", "text": format!("Error: {message}")})],
        is_error: true,
        meta: None,
    }
}
====
pub fn tool_error(message: &str) -> ToolOutcome {
    ToolOutcome::error(format!("Error: {message}"))
}
>>>>
<<<<
pub fn tool_text(text: String) -> ToolOutcome {
    ToolOutcome {
        content: vec![json!({"type": "text", "text": text})],
        is_error: false,
        meta: None,
    }
}
====
pub fn tool_text(text: String) -> ToolOutcome {
    // Built from the host constructor, so fields the host adds keep their
    // defaults.
    let mut outcome = ToolOutcome::error(text);
    outcome.is_error = false;
    outcome
}
>>>>
