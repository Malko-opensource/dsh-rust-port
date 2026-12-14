//! Port of `src/host/relay-url.ts`: canonical public Relay base URLs.

/// Normalize a public Relay base URL by removing query, hash, and trailing slashes.
pub fn normalize_relay_url(value: &str) -> Result<String, String> {
    if value.is_empty() {
        return Err("liveshare relayUrl must not be empty".into());
    }
    let mut url = url::Url::parse(value)
        .map_err(|_| "liveshare relayUrl must be an absolute URL".to_owned())?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err("liveshare relayUrl must use http or https".into());
    }
    if !url.username().is_empty() || url.password().is_some_and(|p| !p.is_empty()) {
        return Err("liveshare relayUrl must not include credentials".into());
    }
    url.set_query(None);
    url.set_fragment(None);
    let path = url.path().trim_end_matches('/').to_owned();
    url.set_path(&path);
    let href = url.as_str();
    Ok(href.strip_suffix('/').unwrap_or(href).to_owned())
}

/// Validated origin and trailing-slash-free base path of one Relay base URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelayEndpoint {
    pub origin: String,
    pub base_path: String,
}

/// Split one Relay base URL into its origin and base path.
pub fn relay_endpoint(relay: &str) -> Result<RelayEndpoint, String> {
    let normalized = normalize_relay_url(relay)?;
    let url = url::Url::parse(&normalized).map_err(|e| format!("TypeError: Invalid URL ({e})"))?;
    Ok(RelayEndpoint {
        origin: url.origin().ascii_serialization(),
        base_path: url.path().trim_end_matches('/').to_owned(),
    })
}
