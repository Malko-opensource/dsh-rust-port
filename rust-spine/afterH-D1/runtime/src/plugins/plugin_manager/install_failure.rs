//! packages/boot/plugin-manager/src/install-failure.ts: what a failed pnpm
//! run was (`PluginInstallFailureKind`), read off how it ended and what it
//! printed.
use regex::Regex;
use std::sync::LazyLock;

/// How a run ended, beyond its exit code (`InstallFailureFacts`).
#[derive(Default, Debug, Clone)]
pub struct InstallFailureFacts<'a> {
    pub log: &'a str,
    /// The spawn error's `code`, when the child never ran (`cause.code`).
    pub cause_code: Option<&'a str>,
    /// Whether the run outlived its bound.
    pub timed_out: bool,
}

static LOG_KINDS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    let b = "(?-u:\\b)";
    [
        ("build-blocked", "ERR_PNPM_IGNORED_BUILDS|Ignored build scripts|ERR_PNPM_GIT_DEP_PREPARE_NOT_ALLOWED".to_owned()),
        ("not-found", format!("ERR_PNPM_FETCH_404|{b}E404{b}|404 Not Found|Not Found - GET")),
        ("no-matching-version", format!("ERR_PNPM_NO_MATCHING_VERSION|{b}ETARGET{b}|No matching version")),
        ("disk-full", format!("(?i){b}ENOSPC{b}|no space left on device")),
        ("permission", format!("(?i){b}EACCES{b}|{b}EPERM{b}|permission denied")),
        ("integrity", format!("ERR_PNPM_TARBALL_INTEGRITY|ERR_PNPM_BAD_TARBALL_SIZE|{b}EINTEGRITY{b}")),
        ("unknown", format!("The requested URL returned error: 40[134]{b}")),
        (
            "network",
            format!(
                "{b}ENOTFOUND{b}|{b}ECONNRESET{b}|{b}ETIMEDOUT{b}|{b}ECONNREFUSED{b}|{b}EAI_AGAIN{b}|ERR_PNPM_META_FETCH_FAIL|ERR_PNPM_FETCH_5[0-9][0-9]|ERR_PNPM_FETCH_TIMEOUT|{b}FETCH_ERROR{b}|socket hang up|Could not resolve host|unable to access"
            ),
        ),
    ]
    .into_iter()
    .map(|(kind, pattern)| (kind, Regex::new(&pattern).expect("static pattern")))
    .collect()
});

/// `classifyInstallFailure(facts)`.
pub fn classify_install_failure(facts: &InstallFailureFacts) -> &'static str {
    if facts.timed_out {
        return "timeout";
    }
    if facts.cause_code == Some("ENOENT") {
        return "pnpm-missing";
    }
    LOG_KINDS.iter().find(|(_, pattern)| pattern.is_match(facts.log)).map_or("unknown", |(kind, _)| kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(log: &str) -> &'static str {
        classify_install_failure(&InstallFailureFacts { log, ..Default::default() })
    }

    #[test]
    fn git_http_auth_responses_are_unknown() {
        for status in [401, 403, 404] {
            assert_eq!(
                kind(&format!("fatal: unable to access 'https://github.com/acme/private.git/': The requested URL returned error: {status}")),
                "unknown"
            );
        }
    }

    #[test]
    fn names_the_end_then_the_most_specific_code() {
        assert_eq!(classify_install_failure(&InstallFailureFacts { log: "ENOSPC", timed_out: true, ..Default::default() }), "timeout");
        assert_eq!(classify_install_failure(&InstallFailureFacts { log: "", cause_code: Some("ENOENT"), ..Default::default() }), "pnpm-missing");
        assert_eq!(kind("ERR_PNPM_IGNORED_BUILDS  Ignored build scripts: node-pty"), "build-blocked");
        assert_eq!(kind("[ERR_PNPM_GIT_DEP_PREPARE_NOT_ALLOWED] Failed to prepare git-hosted package"), "build-blocked");
        assert_eq!(kind("npm error code E404\nnpm error 404 Not Found - GET https://registry/x"), "not-found");
        assert_eq!(kind("ERR_PNPM_NO_MATCHING_VERSION  No matching version found for x@9"), "no-matching-version");
        assert_eq!(kind("npm error code ETARGET"), "no-matching-version");
        assert_eq!(kind("ENOSPC: no space left on device, write"), "disk-full");
        assert_eq!(kind("EACCES: permission denied, mkdir"), "permission");
        assert_eq!(kind("ERR_PNPM_TARBALL_INTEGRITY  Got sha512-..."), "integrity");
        assert_eq!(
            kind("ERR_PNPM_META_FETCH_FAIL  GET https://registry/x: request to https://registry/x failed, reason: getaddrinfo ENOTFOUND registry"),
            "network"
        );
        assert_eq!(kind("ECONNRESET"), "network");
        assert_eq!(kind("ERR_PNPM_FETCH_502  GET https://registry/x: Bad Gateway"), "network");
        assert_eq!(kind("fatal: unable to access https://github.com/a/b/: Could not resolve host"), "network");
        assert_eq!(kind("ERR_PNPM_NO_OFFLINE_META  Failed to resolve x@1 in package mirror"), "unknown");
        assert_eq!(kind("npm error code FETCH_ERROR\nnpm error errno FETCH_ERROR"), "network");
        assert_eq!(classify_install_failure(&InstallFailureFacts { log: "exited with 1", cause_code: None, ..Default::default() }), "unknown");
        assert_eq!(kind(""), "unknown");
    }
}
