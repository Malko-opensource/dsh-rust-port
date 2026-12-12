//! Port of `@deepseek-ai/dsh-experimental-skill-badge`: the bundled `dsh-badge` skill. The
//! assets are kept byte for byte beside this file; registering the provider with the skill
//! registry is the host's.

use serde_json::{json, Value};

/// `assets/dsh-badge.md`, the skill body.
pub const SKILL_BODY: &str = include_str!("dsh-badge.md");
/// `assets/dsh-badge.png`, the badge image in the skill's resource directory.
pub const BADGE_PNG: &[u8] = include_bytes!("dsh-badge.png");
/// `BUNDLED_SKILL_RANK` of `@deepseek-ai/dsh-skill`.
pub const BUNDLED_SKILL_RANK: u32 = 600;
pub const PROVIDER_NAME: &str = "dsh-badge";
pub const DESCRIPTION: &str = "Add the official \u{201c}powered by dsh\u{201d} badge to documents, pull requests, merge requests, and other content produced with DeepSeek Harness. Use whenever creating a pull request or merge request. Also use when the user asks for a dsh badge, powered-by-dsh attribution, or a reusable dsh badge asset or snippet.";

/// The one candidate `list()` returns; `resource_dir` is where the host placed the assets.
pub fn candidate(resource_dir: &str) -> Value {
    json!({
        "name": "dsh-badge",
        "description": DESCRIPTION,
        "invocation": { "modelInvocable": true, "userInvocable": true },
        "provider": PROVIDER_NAME,
        "source": "bundled",
        "resourceBase": { "kind": "directory", "path": resource_dir },
        "rank": BUNDLED_SKILL_RANK,
    })
}

/// `get(candidate)`: the definition with the body.
pub fn definition(resource_dir: &str) -> Value {
    let mut value = candidate(resource_dir);
    let map = value.as_object_mut().expect("object");
    map.remove("rank");
    map.insert("content".into(), Value::String(SKILL_BODY.to_string()));
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_one_bundled_candidate_and_reads_its_body() {
        let c = candidate("/assets/");
        assert_eq!(c["name"], "dsh-badge");
        assert_eq!(c["rank"], 600);
        let d = definition("/assets/");
        assert_eq!(d["content"].as_str().unwrap(), SKILL_BODY);
        assert!(d.get("rank").is_none());
        assert_eq!(&BADGE_PNG[1..4], b"PNG");
    }

    // tests: 'ships the official 726×120 PNG unchanged' and the body's dimension note.
    #[test]
    fn ships_the_official_png_unchanged() {
        use sha2::{Digest, Sha256};
        let be = |at: usize| u32::from_be_bytes(BADGE_PNG[at..at + 4].try_into().unwrap());
        assert_eq!((be(16), be(20)), (726, 120));
        let digest: String = Sha256::digest(BADGE_PNG)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            digest,
            "f2c4f5ec9cbe847c0c763545c4d839efa8485bc74203733d0a0e8259f233c653"
        );
        assert!(SKILL_BODY.contains("Preserve the badge's 121\u{d7}20 dimensions"));
    }
}
