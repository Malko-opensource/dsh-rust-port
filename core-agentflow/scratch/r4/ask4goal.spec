<<<<
                    return tool_error(&args_error(&violations));
====
                    return super::args_failure(&violations);
>>>>
<<<<
                        Ok(value) => tool_text(value.to_string()),
                        Err(error) => tool_error(&error.message),
====
                        Ok(value) => super::tool_success(value.to_string(), value),
                        Err(error) => super::tool_failure(&error),
>>>>
