pub(super) const SWITCH: &str = "DSH_DESKTOP_OPEN_DEVTOOLS";
pub(super) fn enabled(value: Option<&std::ffi::OsStr>) -> bool {
    value != Some(std::ffi::OsStr::new("0"))
}
