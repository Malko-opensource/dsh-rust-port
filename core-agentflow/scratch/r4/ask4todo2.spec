<<<<
    let count = |status: &str| todos.iter().filter(|(_, s)| s == status).count();
    tool_text(format!(
        "Updated todo list: {} pending, {} in progress, {} completed.",
        count("pending"),
        count("in_progress"),
        count("completed")
    ))
}
====
    let count = |status: &str| todos.iter().filter(|(_, s)| s == status).count();
    let value = json!({
        "todos": todo_json(&todos),
        "counts": {"pending": count("pending"), "inProgress": count("in_progress"), "completed": count("completed")},
    });
    super::tool_success(
        format!(
            "Updated todo list: {} pending, {} in progress, {} completed.",
            count("pending"),
            count("in_progress"),
            count("completed")
        ),
        value,
    )
}
>>>>
