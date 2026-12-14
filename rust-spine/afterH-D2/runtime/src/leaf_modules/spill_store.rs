//! Storage mechanics of the local spill backend (`packages/spill/spill-local/src/store.ts`):
//! the injective safe-name encoding and the session-scoped directory. The per-process private
//! root (`mkdtemp`) and the exclusive write under a random name are filesystem effects of the
//! spill writer, not covered here.

use sha2::{Digest, Sha256};

/// Prefix shared by default-root creation and startup discovery.
pub const DEFAULT_ROOT_PREFIX: &str = "dsh-spill-";

/// `encodeSegment`: one injective, filesystem-safe path segment for any JavaScript string.
/// `[A-Za-z0-9._-]` code units stay literal, every other code unit (and `~`) becomes `~XXXX`;
/// the empty string is `~` and the whole-segment `.`/`..` are escaped.
pub fn encode_segment(raw: &[u16]) -> String {
    if raw.is_empty() {
        return "~".into();
    }
    if raw == [u16::from(b'.')] {
        return "~002E".into();
    }
    if raw == [u16::from(b'.'), u16::from(b'.')] {
        return "~002E~002E".into();
    }
    let mut out = String::with_capacity(raw.len());
    for &unit in raw {
        match u8::try_from(unit) {
            Ok(b) if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-') => {
                out.push(char::from(b))
            }
            _ => out.push_str(&format!("~{unit:04X}")),
        }
    }
    out
}

/// `sessionDir`: `<root>/session-<first 12 hex digits of sha256(sessionId)>`, joined with the
/// host's `node:path` rules. The id hashes as UTF-8, lone surrogates as U+FFFD.
pub fn session_dir(root: &[u16], session_id: &[u16]) -> Vec<u16> {
    session_dir_in(crate::node_path::Flavor::host(), root, session_id)
}

/// [`session_dir`] joined with the given platform's `node:path` rules.
pub fn session_dir_in(
    flavor: crate::node_path::Flavor,
    root: &[u16],
    session_id: &[u16],
) -> Vec<u16> {
    let digest = Sha256::digest(String::from_utf16_lossy(session_id).as_bytes());
    let hex: String = digest.iter().take(6).map(|b| format!("{b:02x}")).collect();
    let name: Vec<u16> = format!("session-{hex}").encode_utf16().collect();
    flavor.join(&[root, &name])
}
