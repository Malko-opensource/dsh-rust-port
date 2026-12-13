pub(super) const SCHEME: &str = "dsh";
pub(super) const DEVELOPMENT_FLAG: &str = "DSH_DESKTOP_DEV_APP";
pub(super) const DEVELOPMENT_VALUE: &str = "1";
pub(super) fn activates(url: &str) -> bool { matches!(url, "dsh://open" | "dsh://open/") }
