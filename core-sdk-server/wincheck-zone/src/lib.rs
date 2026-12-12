pub mod experimental { pub mod liveshare_protocol {
    #[path = "/Volumes/Backup/dsh-rust-port/runtime/src/experimental/liveshare_protocol/js_date.rs"]
    pub mod js_date;
} }
// Copied verbatim from sdk_cli/server.rs (cfg(windows) branch).
#[cfg(windows)]
pub fn process_time_zone() -> Option<String> {
    let tz = std::env::var("TZ").ok();
    crate::experimental::liveshare_protocol::js_date::windows_host_zone(tz.as_deref())
        .iana_name()
        .map(str::to_owned)
}
