use crate::browser_guest_contract::{LOOPBACK_HOSTS, NAVIGATION_SCHEMES};
#[cfg(any(windows, test))]
use crate::browser_guest_contract::{NETWORK_SCHEMES, RESOURCE_SCHEMES};
use tauri::Url;

#[derive(Clone)]
pub(crate) struct GuestPolicy {
    application: Url,
}

impl GuestPolicy {
    pub(crate) fn new(application: Url) -> Self {
        Self { application }
    }

    fn network_allowed(&self, url: &Url) -> bool {
        let Some(host) = url.host_str() else {
            return false;
        };
        // Dedicated Tauri origins belong only to the app, including its IPC transport.
        !matches!(host, "tauri.localhost" | "ipc.localhost")
            && !(url.port() == self.application.port()
                && (self.application.host_str() == Some(host) || LOOPBACK_HOSTS.contains(&host)))
            && url.username().is_empty()
            && url.password().is_none()
    }

    pub(crate) fn allows_navigation(&self, url: &Url) -> bool {
        NAVIGATION_SCHEMES.contains(&url.scheme()) && self.network_allowed(url)
    }

    #[cfg(any(windows, test))]
    pub(crate) fn allows_resource(&self, url: &Url) -> bool {
        RESOURCE_SCHEMES.contains(&url.scheme())
            || NETWORK_SCHEMES.contains(&url.scheme()) && self.network_allowed(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uses_distinct_navigation_and_resource_policies() {
        let parse = |url| Url::parse(url).unwrap();
        let policy = GuestPolicy::new(parse("http://localhost:4582"));
        assert!(policy.allows_navigation(&parse("https://example.test/")));
        for address in [
            "http://127.0.0.1:4582/",
            "ws://[::1]:4582/",
            "https://user@example.test/",
            "http://ipc.localhost/",
            "http://tauri.localhost:8000/",
            "file:///C:/example",
        ] {
            let url = parse(address);
            assert!(!policy.allows_navigation(&url));
            assert!(!policy.allows_resource(&url));
        }
        assert!(policy.allows_navigation(&parse("http://localhost:5173/")));
        for address in [
            "about:blank",
            "data:text/plain,ok",
            "wss://example.test/socket",
        ] {
            let url = parse(address);
            assert!(policy.allows_resource(&url));
            assert!(!policy.allows_navigation(&url));
        }
    }
}
