//! The per-workspace and per-temp-directory write identities
//! (packages/sandbox/sandbox-windows-acl/src/workspace-sid.ts): deterministic
//! `S-1-4-x-y` SIDs derived from the canonical path, so one workspace's
//! standing ACE is reused across sessions and restarts.
use sha2::{Digest, Sha256};

fn subauthorities(digest: &[u8]) -> (u32, u32) {
    let word = |offset: usize| u32::from_le_bytes(digest[offset..offset + 4].try_into().unwrap());
    let modulus = (1u32 << 30) - 1;
    (word(0) % modulus + 1, word(4) % modulus + 1)
}

/// The workspace's write SID (`workspaceWriteSid`), from the canonical
/// workspace path.
pub fn workspace_write_sid(workspace_root: &str) -> String {
    let digest = Sha256::digest(workspace_root.as_bytes());
    let (first, second) = subauthorities(&digest);
    format!("S-1-4-{first}-{second}")
}

/// One private temp directory's write SID (`tempWriteSid`); the fixed third
/// subauthority separates it from every workspace SID.
pub fn temp_write_sid(temp_dir: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"temp\0");
    hasher.update(temp_dir.as_bytes());
    let (first, second) = subauthorities(&hasher.finalize());
    format!("S-1-4-{first}-{second}-1")
}
