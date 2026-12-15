use super::{FsCode, FsIssue, ListenerKind, Observation, Version, WireText, WriteIntent};
pub(crate) fn observed_version(value: &Observation) -> Option<&Version> {
    match value {
        Observation::V0(entry) => Some(&entry.f_version),
        Observation::V1(_) => None,
    }
}
pub(crate) fn write_guard(value: &WriteIntent) -> Option<&Version> {
    match value {
        WriteIntent::V1(entry) => Some(&entry.f_version),
        WriteIntent::V0(_) => None,
    }
}
pub const PLUGIN_NAME: &str = "fs-observation-policy";
pub const TEARDOWN_LABEL: &str = "fs-observation-policy observed-state teardown";
pub const LISTENERS: &[(&str, ListenerKind)] = &[
    ("fs/write-intent", ListenerKind::Write),
    ("fs/edit-intent", ListenerKind::Edit),
    ("fs/delete-intent", ListenerKind::Delete),
    ("fs/observed", ListenerKind::Observed),
];
pub(super) fn unseen(verb: &str, path: &WireText) -> FsIssue {
    let mut out = Vec::new();
    out.extend(verb.encode_utf16());
    out.extend_from_slice(&[32, 114, 101, 113, 117, 105, 114, 101, 115, 32, 114, 101, 97, 100, 105, 110, 103, 32, 34]);
    out.extend_from_slice(&path.0);
    out.extend_from_slice(&[34, 32, 102, 105, 114, 115, 116]);
    FsIssue::new(FsCode::V_FS_NOT_OBSERVED, WireText(out))
}
pub(super) fn absent(verb: &str, path: &WireText) -> FsIssue {
    let mut out = Vec::new();
    out.extend_from_slice(&[99, 97, 110, 110, 111, 116, 32]);
    out.extend(verb.encode_utf16());
    out.extend_from_slice(&[32, 34]);
    out.extend_from_slice(&path.0);
    out.extend_from_slice(&[34, 58, 32, 110, 111, 116, 32, 102, 111, 117, 110, 100]);
    FsIssue::new(FsCode::V_FS_NOT_FOUND, WireText(out))
}
