use super::contract::{normalize_unit, SearchStage};
use super::{line_number, trim, ApplyHunksResult, HunkApplyFailure, PatchHunk};
use crate::wire::{MaybeMissing, WireText};

#[derive(Clone, Copy)]
enum Pass {
    Exact,
    TrimEnd,
    TrimBoth,
    Punctuation,
}

fn equal(actual: &[u16], expected: &[u16], pass: Pass) -> bool {
    match pass {
        Pass::Exact => actual == expected,
        Pass::TrimEnd => trim(actual, false) == trim(expected, false),
        Pass::TrimBoth => trim(actual, true) == trim(expected, true),
        Pass::Punctuation => trim(actual, true)
            .iter()
            .copied()
            .map(normalize_unit)
            .eq(trim(expected, true).iter().copied().map(normalize_unit)),
    }
}

fn seek(lines: &[&[u16]], pattern: &[WireText], start: usize, eof: bool) -> Option<usize> {
    if pattern.is_empty() {
        return Some(start);
    }
    let last = lines.len().checked_sub(pattern.len())?;
    let first = if eof { last } else { start };
    for pass in [
        Pass::Exact,
        Pass::TrimEnd,
        Pass::TrimBoth,
        Pass::Punctuation,
    ] {
        for i in first..=last {
            if pattern
                .iter()
                .zip(&lines[i..])
                .all(|(want, got)| equal(got, &want.0, pass))
            {
                return Some(i);
            }
        }
    }
    None
}

fn failure(
    hunk: &PatchHunk,
    stage: SearchStage,
    cursor: usize,
    pattern: &[WireText],
) -> ApplyHunksResult {
    ApplyHunksResult::from_false(HunkApplyFailure {
        f_hunkLineNumber: hunk.f_lineNumber,
        f_stage: stage,
        f_searchStart: line_number(cursor),
        f_pattern: pattern.to_vec(),
    })
}

struct Replacement<'a> {
    start: usize,
    old_len: usize,
    new_lines: &'a [WireText],
}

pub fn apply_hunks(before: &[u16], hunks: &[PatchHunk]) -> ApplyHunksResult {
    let mut lines: Vec<_> = before.split(|unit| *unit == 10).collect();
    if lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    let mut replacements = Vec::new();
    let mut cursor = 0;
    for hunk in hunks {
        if let MaybeMissing::Present(context) = &hunk.f_context {
            let pattern = std::slice::from_ref(context);
            let Some(found) = seek(&lines, pattern, cursor, false) else {
                return failure(hunk, SearchStage::V0, cursor, pattern);
            };
            cursor = found + 1;
        }
        let mut new_lines = hunk.f_newLines.as_slice();
        let mut pattern = hunk.f_oldLines.as_slice();
        if pattern.is_empty() {
            let start = if lines.last().is_some_and(|line| line.is_empty()) {
                lines.len() - 1
            } else {
                lines.len()
            };
            replacements.push(Replacement {
                start,
                old_len: 0,
                new_lines,
            });
            continue;
        }
        let mut found = seek(&lines, pattern, cursor, hunk.f_isEndOfFile);
        if found.is_none() && pattern.last().is_some_and(|line| line.0.is_empty()) {
            pattern = &pattern[..pattern.len() - 1];
            if new_lines.last().is_some_and(|line| line.0.is_empty()) {
                new_lines = &new_lines[..new_lines.len() - 1];
            }
            found = seek(&lines, pattern, cursor, hunk.f_isEndOfFile);
        }
        let Some(start) = found else {
            return failure(hunk, SearchStage::V1, cursor, &hunk.f_oldLines);
        };
        replacements.push(Replacement {
            start,
            old_len: pattern.len(),
            new_lines,
        });
        cursor = start + pattern.len();
    }
    // Search against the original lines. Stable order and reverse splicing also
    // reproduce overlapping EOF edits and multiple inserts at the same cursor.
    replacements.sort_by_key(|r| r.start);
    for change in replacements.into_iter().rev() {
        let first = change.start.min(lines.len());
        let end = (change.start + change.old_len).min(lines.len());
        lines.splice(
            first..end,
            change.new_lines.iter().map(|line| line.0.as_slice()),
        );
    }
    if !lines.last().is_some_and(|line| line.is_empty()) {
        lines.push(&[]);
    }
    ApplyHunksResult::from_true(WireText(lines.join(&10)))
}
