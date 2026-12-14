//! Canonical identities for change requests (`packages/experimental/forge/src/keys.ts`).
//!
//! Self-contained: no `crate::` paths.

/// `<forge>:<host>/<owner>/<name>#<number>` in lowercase; host, owner, and name compare
/// case-insensitively on the hosts this vocabulary serves.
pub fn change_request_key(forge: &str, host: &str, owner: &str, name: &str, number: u64) -> String {
    format!("{forge}:{host}/{owner}/{name}#{number}").to_lowercase()
}
