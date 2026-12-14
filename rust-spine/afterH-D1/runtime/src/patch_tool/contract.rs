use crate::wire::WireText;
pub use crate::wire_records::port_types_abcc7d84842f::{T_FsTarget as Target,T_FsInfo as Info,T_FsPathInfo as PathInfo,T_FsVersion as Version,T_FsWriteIntent as WriteIntent,T_FsWriteOutcome as WriteOutcome,T_FsEditOutcome as EditOutcome,T_FsDeleteOutcome as DeleteOutcome};
pub use crate::wire_records::port_types_7c3258ac10f5::{T_PatchOperationRecord as Record,T_PatchFileChange as Change,T_PatchRefusal as Refusal,T_PatchFailure as Failure,T_PatchFailureCode as FailureCode,T_PatchOperationOutcome as Outcome,T_PatchExecutionReport as Report};
pub(super) use crate::wire_records::port_types_7c3258ac10f5::N_22_T_PatchOperationRecord_f_kind as RecordKind;
pub(super) const PREVIEW_LIMIT:usize=80;
pub(super) fn not_regular(path: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend("cannot modify \"".encode_utf16());
    out.extend_from_slice(&path.0);
    out.extend("\": not a regular file".encode_utf16());
    WireText(out)
}
pub(super) fn not_found(verb: &WireText, path: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend("cannot ".encode_utf16());
    out.extend_from_slice(&verb.0);
    out.extend(" \"".encode_utf16());
    out.extend_from_slice(&path.0);
    out.extend("\": not found".encode_utf16());
    WireText(out)
}
pub(super) fn source_stale(verb: &WireText, path: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend("cannot ".encode_utf16());
    out.extend_from_slice(&verb.0);
    out.extend(" \"".encode_utf16());
    out.extend_from_slice(&path.0);
    out.extend("\": file changed since it was read".encode_utf16());
    WireText(out)
}
pub(super) fn destination_unread(path: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend("cannot overwrite existing \"".encode_utf16());
    out.extend_from_slice(&path.0);
    out.extend("\" without reading it first".encode_utf16());
    WireText(out)
}
pub(super) fn destination_stale(path: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend("cannot write \"".encode_utf16());
    out.extend_from_slice(&path.0);
    out.extend("\": file changed since it was read".encode_utf16());
    WireText(out)
}
pub(super) fn binary(path: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend("cannot patch \"".encode_utf16());
    out.extend_from_slice(&path.0);
    out.extend("\": binary file".encode_utf16());
    WireText(out)
}
pub(super) fn same_target(path: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend("cannot move \"".encode_utf16());
    out.extend_from_slice(&path.0);
    out.extend("\" to itself".encode_utf16());
    WireText(out)
}
pub(super) fn link_source(verb: &WireText, path: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend("cannot ".encode_utf16());
    out.extend_from_slice(&verb.0);
    out.extend(" \"".encode_utf16());
    out.extend_from_slice(&path.0);
    out.extend("\": path is a symbolic link — operate on its target path instead".encode_utf16());
    WireText(out)
}
pub(super) fn mismatch(path: &WireText, line: &WireText, stage: &WireText, preview: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend("cannot patch \"".encode_utf16());
    out.extend_from_slice(&path.0);
    out.extend("\": hunk at patch line ".encode_utf16());
    out.extend_from_slice(&line.0);
    out.extend(" (".encode_utf16());
    out.extend_from_slice(&stage.0);
    out.extend(") does not match — ".encode_utf16());
    out.extend_from_slice(&preview.0);
    WireText(out)
}
pub(super) fn uncertain(message: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend_from_slice(&message.0);
    out.extend(" — re-read the affected files before retrying".encode_utf16());
    WireText(out)
}
pub(super) fn read_first(path: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend("cannot modify \"".encode_utf16());
    out.extend_from_slice(&path.0);
    out.extend("\": file has not been read — read the file, then retry".encode_utf16());
    WireText(out)
}
pub(super) fn read_again(message: &WireText) -> WireText {
    let mut out=Vec::new();
    out.extend_from_slice(&message.0);
    out.extend(" — re-read the file, then retry".encode_utf16());
    WireText(out)
}
