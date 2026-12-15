// Generated from the original patch loading, validation and anchoring functions.
pub(super) const OPTIONAL: &str = "patches";
pub(super) const REQUIRED: &str = "overlay";
pub(super) const RELATIVE_PREFIXES: &[&str] = &["./", "../"];
pub(super) fn optional_read_error(bin: &str, file: &str, detail: &str) -> String { format!("{}: failed to read patches {}: {}", bin, file, detail) }
pub(super) fn required_read_error(bin: &str, file: &str, detail: &str) -> String { format!("{}: failed to read overlay {}: {}", bin, file, detail) }
pub(super) fn yaml_error(bin: &str, label: &str, file: &str, detail: &str) -> String { format!("{}: failed to parse {} {}: {}", bin, label, file, detail) }
pub(super) fn list_error(bin: &str, label: &str, file: &str) -> String { format!("{}: {} {} must be a top-level YAML array of loader patch entries", bin, label, file) }
pub(super) fn entry_error(bin: &str, label: &str, index: usize, file: &str) -> String { format!("{}: {} entry {} in {} must be a mapping (a loader patch entry)", bin, label, index + 1, file) }
