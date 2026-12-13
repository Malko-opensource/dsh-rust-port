//! Pure patch parsing and text application. Derived from the pinned DSH
//! fs-patch package and OpenAI Codex. See runtime/licenses/fs-patch.txt.
mod apply;
mod contract;
mod parse;

pub use apply::apply_hunks;
pub use contract::{ApplyHunksResult, HunkApplyFailure, PatchHunk, PatchOperation};
pub use parse::{parse_patch, PatchParseError};

use crate::wire::{WireNumber, WireText};

fn line_number(index: usize) -> WireNumber {
    WireNumber::from_finite(index as f64).expect("a source line index is finite")
}

fn whitespace(unit: u16) -> bool {
    char::from_u32(u32::from(unit)).is_some_and(char::is_whitespace)
}

fn trim(mut text: &[u16], leading: bool) -> &[u16] {
    if leading {
        let start = text
            .iter()
            .position(|unit| !whitespace(*unit))
            .unwrap_or(text.len());
        text = &text[start..];
    }
    let end = text
        .iter()
        .rposition(|unit| !whitespace(*unit))
        .map_or(0, |i| i + 1);
    &text[..end]
}

fn wire(text: &[u16]) -> WireText {
    WireText(text.to_vec())
}

#[cfg(test)]
mod tests;
