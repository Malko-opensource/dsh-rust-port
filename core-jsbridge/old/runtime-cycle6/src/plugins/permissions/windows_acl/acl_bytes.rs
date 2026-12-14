//! Byte-level reads of ACLs and SIDs (the `hasExactEntry` / `hasForeignGrant`
//! / `sameSidAt` reads of packages/sandbox/sandbox-windows-acl/src/acl.ts and
//! ffi.ts), plus the per-path lock name. Portable: the Windows layer hands in
//! the bytes of a live ACL; tests hand in synthetic ones.
use super::abi;
use sha2::{Digest, Sha256};

fn u8_at(bytes: &[u8], offset: usize) -> Option<u8> {
    bytes.get(offset).copied()
}

fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(offset..offset + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(offset..offset + 4)?.try_into().ok()?))
}

/// Whether two in-memory SID records match: revision, authority, and every
/// sub-authority (`sameSidAt`). Out-of-range reads compare unequal.
pub fn same_sid_at(left: &[u8], left_offset: usize, right: &[u8], right_offset: usize) -> bool {
    let compare = || -> Option<bool> {
        if u8_at(left, left_offset)? != u8_at(right, right_offset)? {
            return Some(false);
        }
        let left_count = u8_at(left, left_offset + 1)?;
        let right_count = u8_at(right, right_offset + 1)?;
        if left_count != right_count || left_count > abi::SID_MAX_SUB_AUTHORITIES {
            return Some(false);
        }
        for index in 0..6 {
            if u8_at(left, left_offset + 2 + index)? != u8_at(right, right_offset + 2 + index)? {
                return Some(false);
            }
        }
        for index in 0..left_count as usize {
            if u32_at(left, left_offset + 8 + index * 4)? != u32_at(right, right_offset + 8 + index * 4)? {
                return Some(false);
            }
        }
        Some(true)
    };
    compare().unwrap_or(false)
}

/// The byte length a SID record declares (8 + 4 per sub-authority).
pub fn sid_length(sid: &[u8]) -> Option<usize> {
    let count = u8_at(sid, 1)?;
    (count <= abi::SID_MAX_SUB_AUTHORITIES).then_some(8 + 4 * count as usize)
}

/// Whether the ACL carries the EXACT entry `(type, inheritance, mask, SID)`
/// (`hasExactEntry`). A malformed ACL reads as "no exact entry", so the
/// caller falls back to the merge-apply path.
pub fn has_exact_entry(acl: &[u8], ace_type: u8, inheritance: u8, mask: u32, sid: &[u8]) -> bool {
    aces_prefix(acl, |entry| {
        entry.0 == ace_type && entry.1 == inheritance && entry.2 == mask && same_sid_at(acl, entry.3 + 8, sid, 0)
    })
    .unwrap_or(false)
}

/// Scan ACEs in order, stopping at the first match; an implausible ACE met
/// before a match reads as `None` (the original's early `return false`).
fn aces_prefix(acl: &[u8], matches: impl Fn(&(u8, u8, u32, usize)) -> bool) -> Option<bool> {
    let acl_size = u16_at(acl, 2)? as usize;
    let ace_count = u16_at(acl, 4)?;
    if !(8..=1_048_576).contains(&acl_size) {
        return None;
    }
    let mut offset = 8;
    for _ in 0..ace_count {
        let ace_size = u16_at(acl, offset + 2)? as usize;
        if ace_size < 8 || offset + ace_size > acl_size {
            return None;
        }
        let entry = (u8_at(acl, offset)?, u8_at(acl, offset + 1)?, u32_at(acl, offset + 4)?, offset);
        if matches(&entry) {
            return Some(true);
        }
        offset += ace_size;
    }
    Some(false)
}

/// The exact write grant: the Allow ACE for `GRANT_MASK` naming the SID.
pub fn has_exact_grant(acl: &[u8], sid: &[u8]) -> bool {
    has_exact_entry(acl, abi::ACCESS_ALLOWED_ACE_TYPE, abi::SUB_CONTAINERS_AND_OBJECTS_INHERIT, abi::GRANT_MASK, sid)
}

/// The exact ambient-delete deny: the container-inherited Deny ACE for
/// `FILE_DELETE_CHILD` naming the world SID.
pub fn has_exact_deny(acl: &[u8], world_sid: &[u8]) -> bool {
    has_exact_entry(acl, abi::ACCESS_DENIED_ACE_TYPE, abi::CONTAINER_INHERIT_ACE, abi::FILE_DELETE_CHILD, world_sid)
}

/// The exact Low no-write-up label ACE.
pub fn has_exact_label(label_acl: &[u8], low_label_sid: &[u8]) -> bool {
    has_exact_entry(
        label_acl,
        abi::SYSTEM_MANDATORY_LABEL_ACE_TYPE,
        abi::SUB_CONTAINERS_AND_OBJECTS_INHERIT,
        abi::SYSTEM_MANDATORY_LABEL_NO_WRITE_UP,
        low_label_sid,
    )
}

/// Whether a capability grant for a SID OTHER than `sid` stands on the DACL
/// (`hasForeignGrant`); an implausible ACL leaves the label alone (false).
pub fn has_foreign_grant(acl: &[u8], sid: &[u8]) -> bool {
    aces_prefix(acl, |entry| {
        entry.0 == abi::ACCESS_ALLOWED_ACE_TYPE && entry.2 == abi::GRANT_MASK && !same_sid_at(acl, entry.3 + 8, sid, 0)
    })
    .unwrap_or(false)
}

/// The lock file name of one protected path: the first 16 hex digits of
/// sha256(lowercased path) plus `.lock` (`lockFilePath` without its root).
pub fn lock_file_name(path: &str) -> String {
    let digest = Sha256::digest(path.to_lowercase().as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{}.lock", &hex[..16])
}
