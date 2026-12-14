// Generated from the workspace listing, fs-local and original list fixtures.

use crate::wire::WireText;

pub(super) const DEFAULT_MAX_ENTRIES: f64 = 2000.0;

pub(super) fn outside(path: &WireText) -> WireText {
    let mut units: Vec<u16> = "\"".encode_utf16().collect();
    units.extend_from_slice(&path.0);
    units.extend("\" is outside the workspace".encode_utf16());
    WireText(units)
}

pub(super) fn link_not_directory(path: &WireText) -> WireText {
    let mut units: Vec<u16> = "\"".encode_utf16().collect();
    units.extend_from_slice(&path.0);
    units.extend("\" does not resolve to a directory".encode_utf16());
    WireText(units)
}

#[cfg(test)]
#[rustfmt::skip]
pub(super) const ROOT_ENTRIES: &[(&str, &str, Option<u64>)] = &[
    (".hidden", "file", Some(0)),
    ("notes.txt", "file", Some(5)),
    ("src", "directory", None),
];

#[cfg(test)]
#[rustfmt::skip]
pub(super) const LINK_ENTRIES: &[(&str, &str, Option<u64>)] = &[
    ("dangling", "other", None),
    ("dir", "directory", None),
    ("real.txt", "file", Some(1)),
    ("to-dir", "directory", None),
    ("to-file", "file", Some(1)),
];
