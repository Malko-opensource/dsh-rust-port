// Generated from the pinned workspace-files Remote errors and fs-local version template.

use crate::wire::WireText;

pub(crate) fn version(
    device: u64,
    inode: u64,
    size: u64,
    modified: i128,
    changed: i128,
) -> WireText {
    WireText::from(format!("{device}:{inode}:{size}:{modified}:{changed}").as_str())
}

pub(super) const PATH_REQUIRED: &str = "path is required";

pub(super) const RELATIVE_REQUIRED: &str = "path must be relative when baseFile is provided";

pub(super) const UNSAFE_END: &str = "offset plus length must stay a safe integer";

pub(super) const DEFAULT_MAX_LINES: f64 = 5000.0;

pub(super) const BINARY_SAMPLE_BYTES: usize = 8192;

pub(super) const PAGE_SEPARATOR: &str = "\n";

pub(super) const PAGE_JOIN: &str = "\n";

pub(super) fn page_cap(offset: u64, last: &str, path: &WireText, max_bytes: u64) -> WireText {
    let mut units = Vec::new();
    units.extend("lines ".encode_utf16());
    units.extend(offset.to_string().encode_utf16());
    units.extend("-".encode_utf16());
    units.extend(last.encode_utf16());
    units.extend(" of \"".encode_utf16());
    units.extend_from_slice(&path.0);
    units.extend("\" exceed the ".encode_utf16());
    units.extend(max_bytes.to_string().encode_utf16());
    units.extend(" byte cap".encode_utf16());
    WireText(units)
}

pub(super) fn page_limit(max_lines: &str) -> WireText {
    let mut units = Vec::new();
    units.extend("limit must be at most ".encode_utf16());
    units.extend(max_lines.encode_utf16());
    WireText(units)
}

pub(super) fn page_nul(path: &WireText) -> WireText {
    let mut units = Vec::new();
    units.extend("\"".encode_utf16());
    units.extend_from_slice(&path.0);
    units.extend("\" contains NUL bytes".encode_utf16());
    WireText(units)
}

pub(super) fn page_encoding(path: &WireText) -> WireText {
    let mut units = Vec::new();
    units.extend("\"".encode_utf16());
    units.extend_from_slice(&path.0);
    units.extend("\" is not UTF-8 text".encode_utf16());
    WireText(units)
}

pub(super) fn missing(path: &WireText) -> WireText {
    let mut units = Vec::new();
    units.extend("no entry at \"".encode_utf16());
    units.extend_from_slice(&path.0);
    units.extend("\"".encode_utf16());
    WireText(units)
}

pub(super) fn not_regular(path: &WireText, kind: &str) -> WireText {
    let mut units = Vec::new();
    units.extend("\"".encode_utf16());
    units.extend_from_slice(&path.0);
    units.extend("\" is a ".encode_utf16());
    units.extend(kind.encode_utf16());
    WireText(units)
}

pub(super) fn range_cap(length: u64, path: &WireText, limit: u64) -> WireText {
    let mut units = Vec::new();
    units.extend(length.to_string().encode_utf16());
    units.extend(" bytes of \"".encode_utf16());
    units.extend_from_slice(&path.0);
    units.extend("\" exceed the ".encode_utf16());
    units.extend(limit.to_string().encode_utf16());
    units.extend(" byte cap".encode_utf16());
    WireText(units)
}

pub(super) fn file_cap(path: &WireText, limit: u64) -> WireText {
    let mut units = Vec::new();
    units.extend("\"".encode_utf16());
    units.extend_from_slice(&path.0);
    units.extend("\" exceeds the ".encode_utf16());
    units.extend(limit.to_string().encode_utf16());
    units.extend(" byte full-file cap".encode_utf16());
    WireText(units)
}

pub(super) fn minimum(name: &str, min: u64) -> WireText {
    let mut units = Vec::new();
    units.extend(name.encode_utf16());
    units.extend(" must be a safe integer of at least ".encode_utf16());
    units.extend(min.to_string().encode_utf16());
    WireText(units)
}
