use super::Snapshot;
pub(super) const IDLE_TIMEOUT: &str = "DSH_DESKTOP_UPDATE_HTTP_IDLE_TIMEOUT_MS";
pub(super) const DEFAULT_TIMEOUT_MS: u64 = 60000;
pub(super) fn platform(os: &str) -> Option<&'static str> {
    match os {
        "macos" => Some("desktop-mac"),
        "windows" => Some("desktop-win"),
        _ => None,
    }
}
pub(super) fn headers<'a>(snapshot: &Snapshot, client_version: &'a str, bundled_version: &'a str, platform: &'a str, arch: &'a str, device_id: &'a str) -> [(&'static str, &'a str); 8] {
    [
        ("x-dsh-config-version", snapshot.config_version),
        ("x-client-update-channel", snapshot.channel),
        ("x-client-channel-source", snapshot.channel_source),
        ("x-client-version", client_version),
        ("x-client-bundled-dsh-version", bundled_version),
        ("x-client-platform", platform),
        ("x-client-arch", arch),
        ("x-client-device-id", device_id),
    ]
}
