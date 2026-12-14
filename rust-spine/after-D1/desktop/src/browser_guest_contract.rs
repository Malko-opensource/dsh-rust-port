// Generated from the desktop guest registry.
pub const MAX_WORKSPACE_UNITS: usize = 4096;
pub const PARTITION_PREFIX: &str = "dsh-sidebar-browser-";
pub const NAVIGATION_SCHEMES: &[&str] = &["http", "https"];
#[cfg(any(windows, test))]
pub const NETWORK_SCHEMES: &[&str] = &["http", "https", "ws", "wss"];
#[cfg(any(windows, test))]
pub const RESOURCE_SCHEMES: &[&str] = &["about", "data", "blob"];
pub const LOOPBACK_HOSTS: &[&str] = &["localhost", "127.0.0.1", "[::1]"];
#[cfg(windows)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GuestRequest { Permission, ScreenCapture, Download }
#[cfg(windows)]
pub(crate) const GUEST_REQUESTS: &[GuestRequest] = &[GuestRequest::Permission, GuestRequest::ScreenCapture, GuestRequest::Download];
pub(crate) enum GuestOwnerEvent { Navigation { main_frame: bool, in_place: bool }, RendererGone, Destroyed }
impl GuestOwnerEvent {
    pub(crate) fn ends_leases(self) -> bool {
        match self {
            Self::Navigation { main_frame, in_place } => (main_frame && !in_place),
            Self::RendererGone => true,
            Self::Destroyed => true,
        }
    }
}
#[cfg(windows)]
pub const OPEN_REQUESTED: &str = "dsh-desktop:browser-open-requested";
