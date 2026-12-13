pub(super) fn present<T>(value: &crate::wire::MaybeMissing<T>) -> Option<&T> {
    match value { crate::wire::MaybeMissing::Missing => None, crate::wire::MaybeMissing::Present(v) => Some(v) }
}
