<<<<
    if !violations.is_empty() {
        return tool_error(&args_error(&violations));
    }
    let todos = match to_todo_list(&arguments["todos"], allow_parallel) {
        Ok(todos) => todos,
        Err(violations) => return tool_error(&args_error(&violations)),
    };
====
    if !violations.is_empty() {
        return super::args_failure(&violations);
    }
    let todos = match to_todo_list(&arguments["todos"], allow_parallel) {
        Ok(todos) => todos,
        Err(violations) => return super::args_failure(&violations),
    };
>>>>
