// Generated from Loader Entry.disabled and the Desktop profile provider.
pub(super) const PROFILE_SERVICE: &str = "profileContext";
pub(super) const PROFILE_NAME: &str = "desktop";
pub(super) fn disabled(frame: &Frame<'_>) -> Option<bool> {
    if frame.row.is_some_and(|row| truthy(row.get("group"))) {
        return Some(false);
    }
    let mut current = Some(frame);
    while let Some(entry) = current {
        if let Some(row) = entry.row {
            if frame.flag(row.get("disabled"))? {
                return Some(true);
            }
        }
        current = entry.parent;
    }
    Some(false)
}
