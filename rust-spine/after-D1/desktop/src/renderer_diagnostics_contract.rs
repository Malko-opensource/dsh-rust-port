pub(super) const FOREIGN_FRAME: &str = "dsh desktop: rejected startup failure from a non-primary frame";
pub(super) const NON_TEXT: &str = "dsh desktop: startup failure must be text";
pub(super) fn console_line(source: &str, line: u64, message: &str) -> String { format!("{source}:{line} {message}") }
pub(super) fn load_error(url: &str, code: i32, description: &str) -> String { format!("Desktop page failed to load: {url} ({code}: {description})") }
pub(super) fn process_error(reason: &str) -> String { format!("Desktop renderer exited: {reason}") }
