//! The proxy policy of `@deepseek-ai/dsh-http-proxy` (policy.ts) that the
//! original installs process-wide from the launch environment: the Streamable
//! HTTP transport routes through it, and a stdio child inherits the
//! normalized `http_proxy`/`https_proxy`/`no_proxy` names it publishes.
//!
//! Known difference: the policy is resolved per connection from the
//! launch environment instead of once per process, and its diagnostics
//! (SOCKS or invalid proxy URLs) are not reported.

/// `ProxyPolicy` with `source: 'env'` (a direct policy is `None`).
#[derive(Clone, Debug, PartialEq)]
pub struct Policy {
    pub http: Option<String>,
    pub https: Option<String>,
    pub no_proxy: String,
}

const LOOPBACK_NO_PROXY: &[&str] = &["localhost", "127.0.0.1", "::1", "[::1]"];

/// JavaScript `\s`.
fn js_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
        || ('\u{2000}'..='\u{200a}').contains(&c)
}

/// `text.split(/[,\s]+/)` without the empty pieces.
fn list_entries(text: &str) -> Vec<&str> {
    text.split(|c: char| c == ',' || js_space(c)).filter(|entry| !entry.is_empty()).collect()
}

fn read_env(lookup: &dyn Fn(&str) -> Option<String>, lower: &str) -> Option<String> {
    [lower.to_owned(), lower.to_uppercase()]
        .iter()
        .filter_map(|name| lookup(name))
        .map(|value| super::js_trim(&value).to_owned())
        .find(|value| !value.is_empty())
}

enum Candidate {
    Accepted(String),
    Rejected,
    Absent,
}

fn accept(value: Option<String>) -> Candidate {
    let Some(value) = value else { return Candidate::Absent };
    match url::Url::parse(&value) {
        Ok(parsed) if matches!(parsed.scheme(), "http" | "https") => Candidate::Accepted(value),
        _ => Candidate::Rejected,
    }
}

fn scheme(own: Candidate, fallbacks: &[Option<String>]) -> Option<String> {
    match own {
        Candidate::Accepted(value) => Some(value),
        Candidate::Rejected => None,
        Candidate::Absent => fallbacks.iter().flatten().next().cloned(),
    }
}

fn with_loopback(no_proxy: Option<String>) -> String {
    let text = no_proxy.unwrap_or_default();
    let entries: Vec<&str> = list_entries(&text);
    if entries.contains(&"*") {
        return "*".into();
    }
    let present: Vec<String> = entries.iter().map(|entry| entry.to_lowercase()).collect();
    let mut out: Vec<String> = entries.iter().map(|entry| (*entry).to_owned()).collect();
    out.extend(LOOPBACK_NO_PROXY.iter().filter(|entry| !present.contains(&(**entry).to_owned())).map(|entry| (*entry).to_owned()));
    out.join(",")
}

/// `resolveProxyPolicy(env)`.
pub fn resolve(lookup: &dyn Fn(&str) -> Option<String>) -> Option<Policy> {
    let all = match accept(read_env(lookup, "all_proxy")) {
        Candidate::Accepted(value) => Some(value),
        _ => None,
    };
    let http = scheme(accept(read_env(lookup, "http_proxy")), &[all.clone()]);
    let https = scheme(accept(read_env(lookup, "https_proxy")), &[all, http.clone()]);
    if http.is_none() && https.is_none() {
        return None;
    }
    Some(Policy {
        http,
        https,
        no_proxy: with_loopback(read_env(lookup, "no_proxy")),
    })
}

/// `.replace(/^\[|\]$/g, '').replace(/\.$/, '').toLowerCase()`.
fn bare_host(host: &str) -> String {
    let host = host.strip_prefix('[').unwrap_or(host);
    let host = host.strip_suffix(']').unwrap_or(host);
    host.strip_suffix('.').unwrap_or(host).to_lowercase()
}

/// `isLoopbackHost(hostname)`.
pub fn is_loopback_host(hostname: &str) -> bool {
    let host = bare_host(hostname);
    if host == "localhost" || host.ends_with(".localhost") || matches!(host.as_str(), "::1" | "::" | "0.0.0.0") {
        return true;
    }
    if let Some(rest) = host.strip_prefix("::ffff:") {
        if let Some((high, low)) = rest.split_once(':') {
            let hex = |part: &str| !part.is_empty() && part.len() <= 4 && part.chars().all(|c| c.is_ascii_hexdigit());
            if hex(high) && hex(low) {
                return u32::from_str_radix(high, 16).is_ok_and(|value| value >> 8 == 127);
            }
        }
    }
    let v4 = host.strip_prefix("::ffff:").unwrap_or(&host);
    let parts: Vec<&str> = v4.split('.').collect();
    parts.len() == 4
        && parts[0] == "127"
        && parts.iter().all(|part| {
            !part.is_empty() && part.len() <= 3 && part.chars().all(|c| c.is_ascii_digit()) && (part.len() == 1 || !part.starts_with('0')) && part.parse::<u16>().is_ok_and(|n| n <= 255)
        })
}

fn split_host_port(entry: &str) -> (String, Option<String>) {
    if let Some(rest) = entry.strip_prefix('[') {
        if let Some(close) = rest.find(']') {
            let host = rest[..close].to_owned();
            let after = &rest[close + 1..];
            return (host, after.strip_prefix(':').map(str::to_owned));
        }
    }
    match entry.find(':') {
        Some(colon) if !entry[colon + 1..].contains(':') => (entry[..colon].to_owned(), Some(entry[colon + 1..].to_owned())),
        _ => (entry.to_owned(), None),
    }
}

/// `bypassesProxy(noProxy, url)`.
pub fn bypasses(no_proxy: &str, url: &url::Url) -> bool {
    let host = bare_host(url.host_str().unwrap_or_default());
    let port = url.port_or_known_default().map(|port| port.to_string()).unwrap_or_default();
    for raw in list_entries(no_proxy) {
        let entry = raw.to_lowercase();
        if entry.is_empty() {
            continue;
        }
        if entry == "*" {
            return true;
        }
        let (entry_host, entry_port) = split_host_port(&entry);
        if entry_port.is_some_and(|entry_port| entry_port != port) {
            continue;
        }
        let candidate = entry_host.strip_prefix("*.").or_else(|| entry_host.strip_prefix('.')).unwrap_or(&entry_host);
        let candidate = candidate.strip_suffix('.').unwrap_or(candidate);
        if candidate.is_empty() {
            continue;
        }
        if host == candidate || host.ends_with(&format!(".{candidate}")) {
            return true;
        }
    }
    false
}

/// `proxyForUrl(policy, url)`.
pub fn proxy_for_url(policy: &Policy, url: &url::Url) -> Option<String> {
    let proxy = match url.scheme() {
        "https" => policy.https.clone(),
        "http" => policy.http.clone(),
        _ => None,
    }?;
    if is_loopback_host(url.host_str().unwrap_or_default()) || bypasses(&policy.no_proxy, url) {
        return None;
    }
    Some(proxy)
}

/// `isSupportedProxyUrl(value)`.
pub fn is_supported_proxy_url(value: &str) -> bool {
    url::Url::parse(value).is_ok_and(|parsed| matches!(parsed.scheme(), "http" | "https"))
}

/// `proxyEnvironmentForChild()`: the overlay `scrubbedParentEnv()` lays over
/// a child's environment while a proxy policy is active (`None` removes the
/// name). `inherited` reads what the user exported before the policy was
/// published (the process environment). A scheme the user named in either
/// casing keeps exactly the exported names; otherwise both casings carry the
/// resolved value; `NODE_USE_ENV_PROXY=1` makes a child Node honor them,
/// unless one of the http/https values is not an http(s) URL.
pub fn child_overlay(policy: &Policy, inherited: &dyn Fn(&str) -> Option<String>) -> Vec<(String, Option<String>)> {
    let mut overlay: Vec<(String, Option<String>)> = vec![("NODE_USE_ENV_PROXY".into(), Some("1".into()))];
    let fields: [(&[&str], Option<String>, bool); 3] = [
        (&["http_proxy", "HTTP_PROXY"], policy.http.clone(), true),
        (&["https_proxy", "HTTPS_PROXY"], policy.https.clone(), true),
        (&["no_proxy", "NO_PROXY"], Some(policy.no_proxy.clone()), false),
    ];
    for (names, resolved, scheme) in fields {
        let named = scheme && names.iter().any(|name| inherited(name).is_some());
        for name in names {
            overlay.push(((*name).to_owned(), if named { inherited(name) } else { resolved.clone() }));
        }
    }
    let unsupported = overlay
        .iter()
        .filter(|(name, _)| matches!(name.as_str(), "http_proxy" | "HTTP_PROXY" | "https_proxy" | "HTTPS_PROXY"))
        .any(|(_, value)| value.as_deref().is_some_and(|value| !is_supported_proxy_url(value)));
    if unsupported {
        overlay.remove(0);
    }
    overlay
}

/// `inheritedProxyEnv`: the policy names as the process exported them.
pub fn process_lookup(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// A reqwest client that routes as the policy does (a direct policy
/// ignores the process's own proxy variables, as undici's fetch does).
pub fn http_client(policy: Option<Policy>) -> Result<reqwest::Client, reqwest::Error> {
    let builder = reqwest::Client::builder();
    match policy {
        None => builder.no_proxy().build(),
        Some(policy) => builder
            .proxy(reqwest::Proxy::custom(move |url| proxy_for_url(&policy, url)))
            .build(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| pairs.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned())
    }

    #[test]
    fn policy_resolves_and_routes_as_the_original() {
        assert_eq!(resolve(&env(&[])), None);
        let policy = resolve(&env(&[("HTTP_PROXY", "http://p:1"), ("NO_PROXY", "corp.example,.internal:8080")])).unwrap();
        assert_eq!(policy.https.as_deref(), Some("http://p:1"));
        assert_eq!(policy.no_proxy, "corp.example,.internal:8080,localhost,127.0.0.1,::1,[::1]");
        let route = |url: &str| proxy_for_url(&policy, &url::Url::parse(url).unwrap());
        assert_eq!(route("http://mcp-probe.invalid/mcp").as_deref(), Some("http://p:1"));
        assert_eq!(route("http://a.corp.example/"), None);
        assert_eq!(route("http://x.internal:8080/"), None);
        assert_eq!(route("http://x.internal:9090/").as_deref(), Some("http://p:1"));
        assert_eq!(route("http://127.0.0.7:3000/"), None);
        assert_eq!(resolve(&env(&[("https_proxy", "socks5://s:1")])), None);
        // JavaScript `\s` separates entries, and one trailing dot is removed.
        let spaced = resolve(&env(&[("HTTP_PROXY", "http://p:1"), ("NO_PROXY", "a.example\u{a0}b.example..")])).unwrap();
        let route = |url: &str| proxy_for_url(&spaced, &url::Url::parse(url).unwrap());
        assert_eq!(route("http://x.a.example/"), None);
        assert_eq!(route("http://b.example/").as_deref(), Some("http://p:1"));
    }

    #[test]
    fn child_overlay_follows_proxy_environment_for_child() {
        let policy = resolve(&env(&[("HTTPS_PROXY", "http://s:2"), ("http_proxy", "http://p:1")])).unwrap();
        let exported = env(&[("http_proxy", "http://p:1")]);
        let overlay = child_overlay(&policy, &exported);
        let get = |name: &str| overlay.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone());
        assert_eq!(get("NODE_USE_ENV_PROXY"), Some(Some("1".into())));
        assert_eq!(get("http_proxy"), Some(Some("http://p:1".into())));
        assert_eq!(get("HTTP_PROXY"), Some(None));
        assert_eq!(get("https_proxy"), Some(Some("http://s:2".into())));
        assert_eq!(get("HTTPS_PROXY"), Some(Some("http://s:2".into())));
        assert_eq!(get("NO_PROXY"), Some(Some("localhost,127.0.0.1,::1,[::1]".into())));
        let odd = child_overlay(&policy, &env(&[("http_proxy", "socks5://x:1")]));
        assert!(odd.iter().all(|(name, _)| name != "NODE_USE_ENV_PROXY"));
    }
}
