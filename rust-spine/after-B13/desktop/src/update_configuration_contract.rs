use ported_runtime::desktop_locale::DesktopMessages;
pub(super) const RELOAD: usize = 0;
pub(super) const REVEAL: usize = 1;
pub(super) fn copy(reason: &str, m: &DesktopMessages) -> (&'static str, &'static str, [&'static str; 3]) {
    let message = match reason {
        "read" => m.updateConfigurationRead,
        "format" => m.updateConfigurationFormat,
        "channel" => m.updateConfigurationChannel,
        "cleanup" => m.updateConfigurationCleanup,
        _ => m.updateConfigurationFailed,
    };
    (m.updateFailedTitle, message, [m.updateReloadSettings, m.updateShowSettingsFile, m.updateClose])
}
