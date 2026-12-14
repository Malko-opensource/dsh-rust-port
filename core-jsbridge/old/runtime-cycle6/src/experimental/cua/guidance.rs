//! `src/guidance.ts`: the shared CUA operation catalog for the model and the
//! held-input and system-input variants. The catalog text is the original's
//! evaluated `COMMON_GUIDANCE`, kept byte for byte in `common_guidance.txt`.

use std::sync::OnceLock;

use regex::{Captures, Regex};

/// The hover signature interpolated into the catalog.
pub const HOVER_SIGNATURE: &str =
    "mouseMove(target: string | [number, number], options?: { relative?: boolean })";

/// System-prompt section that carries the CUA operation guidance for one Agent.
pub const CUA_PROMPT_SECTION_NAME: &str = "computer-use:dsh-cua";

/// Async method catalog with consent and observation rules.
pub const COMMON_GUIDANCE: &str = include_str!("common_guidance.txt");

const CONVENIENCE: &str = "click, drag, and pressKey are convenience operations;";

const HELD_INPUT: &str = "Explicit downs from sendKeyEvent and toggleMouse remain held across programs and turns until an explicit up releases them through the same target. After a successful run_code or cua_run_code, a system reminder lists any remaining keys and mouse buttons, their targets and input modes. No reminder is added when none remain. Program failure, a received cancellation, connection closure, and disposal release owned inputs together in reverse dispatch order. After a DSH stop, the next CUA operation waits for any pending cleanup. A client pause between completed MCP calls is not observable by the server, so held input can remain pressed. pressKey, typeText, click, and complete drag release their own inputs within the operation.

";

const SYSTEM_INPUT: &str = "

Pass useSystemInput: true only when the task requires system keyboard or mouse input. Omitting the option or passing false uses the provider default. When approval is enabled, the first explicit system input requests permission; otherwise it executes immediately. Prefer a supported non-system action when it meets the task. The approval question interrupts the user; approval or refusal lasts until this session closes or DSH restarts. Approval does not change later calls: pass true on each system operation. If the user dismisses the request, ask again only if they request it. Wait for an outstanding request to finish. Subagents cannot request system input.";

/// `withHeldInputGuidance`: held-input behavior for providers with native ownership and cleanup.
/// Like `String.prototype.replace` with a string pattern, only the first occurrence changes.
pub fn with_held_input_guidance(guidance: &str) -> String {
    guidance.replacen(CONVENIENCE, &format!("{HELD_INPUT}{CONVENIENCE}"), 1)
}

/// `withSystemInputGuidance`: adds `useSystemInput` to the six system-capable signatures.
///
/// # Errors
/// When a selected catalog entry lacks the `) -> ` result separator.
pub fn with_system_input_guidance(guidance: &str) -> Result<String, String> {
    static ENTRY: OnceLock<Regex> = OnceLock::new();
    // JavaScript `\w` is ASCII; `.` stops at line terminators either way.
    let entry = ENTRY.get_or_init(|| Regex::new(r"(?m)^- ([A-Za-z0-9_.]+)\(.*$").expect("regex"));
    let methods = [
        "mouseMove",
        "toggleMouse",
        "click",
        "drag",
        "pressKey",
        "sendKeyEvent",
    ];
    let mut failure = None;
    let catalog = entry.replace_all(guidance, |caps: &Captures<'_>| {
        let line = &caps[0];
        let method = &caps[1];
        if !methods.contains(&method) {
            return line.to_owned();
        }
        let Some(end) = line.find(") -> ") else {
            failure.get_or_insert_with(|| {
                format!("System input guidance is missing the result separator for {method}")
            });
            return line.to_owned();
        };
        let signature = &line[..end];
        let extended = if signature.contains("options:") || signature.contains("options?:") {
            signature.replacen(" }", ", useSystemInput?: boolean }", 1)
        } else {
            format!("{signature}, options?: {{ useSystemInput?: boolean }}")
        };
        format!("{extended}{}", &line[end..])
    });
    match failure {
        Some(message) => Err(message),
        None => Ok(format!("{catalog}{SYSTEM_INPUT}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn sha(text: &str) -> String {
        Sha256::digest(text.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    // `.length` (UTF-16 units) and SHA-256 of the UTF-8 text, recorded from the
    // original guidance.ts in the checks copy.
    #[test]
    fn matches_the_recorded_guidance() {
        assert!(COMMON_GUIDANCE.contains(HOVER_SIGNATURE));
        let held = with_held_input_guidance(COMMON_GUIDANCE);
        let system = with_system_input_guidance(COMMON_GUIDANCE).unwrap();
        let both = with_system_input_guidance(&held).unwrap();
        for (text, length, digest) in [
            (
                &held,
                10701,
                "09765d5bd61d444b181769b5d598b6bfd1435c53dbf6b34d20b2a564d45139d9",
            ),
            (
                &system,
                10832,
                "fec824279695a4d845fec8dcca5f3d5dc8b35eba3da87099e351cd630e6c4769",
            ),
            (
                &both,
                11563,
                "222d5d14e7f89cd00ded6fb0a5db0e89cd7b850d56d8c93a493fa6297c284070",
            ),
        ] {
            assert_eq!(
                (text.encode_utf16().count(), sha(text).as_str()),
                (length, digest)
            );
        }
        assert!(system.contains("- toggleMouse(mouseButton: 'left' | 'right' | 'middle', direction: 'down' | 'up', options?: { useSystemInput?: boolean }) -> ActionResult"));
        assert_eq!(
            with_system_input_guidance("- click(x)\n").unwrap_err(),
            "System input guidance is missing the result separator for click"
        );
    }
}
