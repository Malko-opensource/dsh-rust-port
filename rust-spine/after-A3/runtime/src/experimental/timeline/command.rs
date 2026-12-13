//! Port of `src/command.ts`: the `/timeline @file [--continue] [--copy]` command's input rules.
//! Registering the command, resolving the path through the filesystem service and reading the file
//! are host work; [`parse_command`] and [`import_reply`] carry the text decisions.

pub const COMMAND_NAME: &str = "timeline";
pub const COMMAND_DESCRIPTION: &str = "Open Timeline or import a task-tree checkpoint";
pub const COMMAND_HINT: &str = "@checkpoint.timeline.json [--continue] [--copy]";
pub const USAGE: &str =
    "Use /timeline @plan.timeline.json [--continue] [--copy]. Quote paths with spaces: @\"my plan.timeline.json\".";
pub const BUSY: &str =
    "Wait for the current turn to finish, or stop it before importing a task tree.";
pub const NO_FS: &str =
    "The filesystem is unavailable. Import the checkpoint with the Timeline file picker.";

/// What one command input asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandInput {
    /// Empty input: reply with the usage as success.
    Usage,
    /// Malformed input: reply with the usage as an error.
    Invalid,
    Import {
        path: String,
        continue_: bool,
        copy: bool,
    },
}

/// Parse the raw command input.
pub fn parse_command(raw: &str) -> CommandInput {
    let input = super::zod::js_trim(raw);
    if input.is_empty() {
        return CommandInput::Usage;
    }
    // /^@(?:"[^"\r\n]+"|[^\s"]+)(?=\s|$)/u
    let Some(rest) = input.strip_prefix('@') else {
        return CommandInput::Invalid;
    };
    let (reference_len, path) = if let Some(quoted) = rest.strip_prefix('"') {
        let Some(end) = quoted.find(['"', '\r', '\n']) else {
            return CommandInput::Invalid;
        };
        if end == 0 || !quoted[end..].starts_with('"') {
            return CommandInput::Invalid;
        }
        (1 + 1 + end + 1, quoted[..end].to_owned())
    } else {
        let end = rest
            .find(|c: char| c == '"' || super::zod::js_trim(&c.to_string()).is_empty())
            .unwrap_or(rest.len());
        if end == 0 {
            return CommandInput::Invalid;
        }
        (1 + end, rest[..end].to_owned())
    };
    let after = &input[reference_len..];
    if !(after.is_empty() || after.starts_with(crate::js_text::space_char)) {
        return CommandInput::Invalid;
    }
    let options: Vec<&str> = after
        .split(crate::js_text::space_char)
        .filter(|s| !s.is_empty())
        .collect();
    let unique: std::collections::HashSet<&&str> = options.iter().collect();
    if options.iter().any(|f| *f != "--continue" && *f != "--copy") || unique.len() != options.len()
    {
        return CommandInput::Invalid;
    }
    CommandInput::Import {
        path,
        continue_: options.contains(&"--continue"),
        copy: options.contains(&"--copy"),
    }
}

/// The success text after an import (`reused`, the tree id, and the continuation outcome).
pub fn import_reply(reused: bool, tree: &str, continue_: bool, notified: bool) -> String {
    let continued = if !continue_ {
        ""
    } else if notified {
        " Continuation requested."
    } else {
        " Check the conversation before requesting continuation again."
    };
    format!(
        "{} ({tree}).{continued}",
        if reused {
            "Opened the existing copy"
        } else {
            "Imported the task tree"
        }
    )
}
