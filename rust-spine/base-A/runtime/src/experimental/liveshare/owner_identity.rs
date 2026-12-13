//! Port of `src/owner-identity.ts` and `src/owner-gateway/relay-refusal.ts`.

/// Error code for a creation request without a verified identity.
pub const OWNER_LOGIN_REQUIRED: &str = "owner-login-required";
/// Error code for a Relay that does not bind owner identity.
pub const RELAY_UPGRADE_REQUIRED: &str = "relay-upgrade-required";

/// Label a verified subject that carries no display name: the trailing `:` segment of the trimmed id.
pub fn identity_subject_label(subject_id: &str) -> String {
    let trimmed = subject_id.trim_matches(super::space_char);
    let tail = match trimmed.rfind(':') {
        Some(at) => &trimmed[at + 1..],
        None => trimmed,
    };
    if tail.is_empty() { trimmed } else { tail }.to_owned()
}

const RELAY_REFUSAL_STATUSES: [f64; 5] = [401.0, 403.0, 404.0, 410.0, 426.0];
/// Failed dials allowed without an intervening admission.
pub const RELAY_TRANSIENT_ATTEMPT_LIMIT: u32 = 20;
/// Maximum time from the first unadmitted dial, including handshakes and backoff delays.
pub const RELAY_TRANSIENT_WINDOW_MS: u64 = 3_600_000;

/// Read one handshake status as a decision about the registration it carried.
pub fn relay_refusal(status: Option<f64>) -> Option<String> {
    let status = status?;
    RELAY_REFUSAL_STATUSES
        .contains(&status)
        .then(|| format!("relay refused registration status={}", status as i64))
}
