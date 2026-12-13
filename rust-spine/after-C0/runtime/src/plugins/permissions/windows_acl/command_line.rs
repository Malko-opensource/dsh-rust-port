//! The Win32 command line (packages/subprocess/win32-process/src/process.ts
//! `quoteArg` / `buildCommandLine`): argv quoted for CommandLineToArgvW.

/// JavaScript's `\s` (with the `u` flag): WhiteSpace plus LineTerminator.
fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    )
}

/// Quote one argument according to CommandLineToArgvW parsing (`quoteArg`).
pub fn quote_arg(argument: &str) -> String {
    if argument.is_empty() {
        return "\"\"".into();
    }
    if !argument.chars().any(|c| js_space(c) || c == '"') {
        return argument.into();
    }
    let chars: Vec<char> = argument.chars().collect();
    let mut quoted = String::from('"');
    let mut index = 0;
    while index < chars.len() {
        let mut backslashes = 0;
        while index < chars.len() && chars[index] == '\\' {
            backslashes += 1;
            index += 1;
        }
        if index == chars.len() {
            quoted.push_str(&"\\".repeat(backslashes * 2));
        } else if chars[index] == '"' {
            quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
            quoted.push('"');
        } else {
            quoted.push_str(&"\\".repeat(backslashes));
            quoted.push(chars[index]);
        }
        index += 1;
    }
    quoted.push('"');
    quoted
}

/// The mutable command line accepted by CreateProcessAsUserW (`buildCommandLine`).
pub fn build_command_line(program: &str, args: &[String]) -> String {
    std::iter::once(program)
        .chain(args.iter().map(String::as_str))
        .map(quote_arg)
        .collect::<Vec<_>>()
        .join(" ")
}
