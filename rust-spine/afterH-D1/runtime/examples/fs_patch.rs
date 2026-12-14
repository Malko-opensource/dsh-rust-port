use ported_runtime::fs_patch::{
    apply_hunks, parse_patch, ApplyHunksResult, PatchHunk, PatchOperation, PatchParseError,
};
use ported_runtime::wire::WireText;
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Deserialize)]
struct Case {
    patch: Option<WireText>,
    before: Option<WireText>,
    hunks: Option<Vec<PatchHunk>>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Answer {
    Operations { value: Vec<PatchOperation> },
    Applied { value: ApplyHunksResult },
    Error { error: Diagnostic },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Diagnostic {
    name: &'static str,
    line_number: usize,
    reason: WireText,
    message: WireText,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let case: Case = serde_json::from_reader(io::stdin().lock())?;
    let result = match (case.patch, case.before, case.hunks) {
        (Some(patch), None, None) => match parse_patch(&patch.0) {
            Ok(value) => Answer::Operations { value },
            Err(e) => Answer::Error {
                error: Diagnostic {
                    name: PatchParseError::NAME,
                    line_number: e.line_number,
                    message: e.message(),
                    reason: e.reason,
                },
            },
        },
        (None, Some(before), Some(hunks)) => Answer::Applied {
            value: apply_hunks(&before.0, &hunks),
        },
        _ => return Err("expected patch or before and hunks".into()),
    };
    serde_json::to_writer(io::stdout().lock(), &result)?;
    Ok(())
}
