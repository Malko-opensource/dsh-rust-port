//! `computeHunkDiffs` (packages/fs/tool-fs/src/diff.ts) over a port of
//! jsdiff 9.0.0 `structuredPatch` (`diff/base.js` Myers search,
//! `diff/line.js` tokenizer, `patch/create.js` hunk builder) with the options
//! the tool passes: `context: 3`, no callback, no edit cap; [`structured_patch`]
//! also takes jsdiff's `timeout` and returns the hunk headers.
use serde_json::{json, Value};
use std::collections::HashMap;

/// Context lines shown on each side of an applied hunk.
pub const DIFF_CONTEXT: usize = 3;

/// One applied hunk (`FileDiff`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub old_text: Option<String>,
    pub new_text: String,
}

impl FileDiff {
    pub fn to_json(&self) -> Value {
        json!({"path": self.path, "oldText": self.old_text, "newText": self.new_text})
    }
}

/// `tokenize(value)` of `diff/line.js`: lines with their `\n` or `\r\n`.
fn tokenize(value: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\n' {
            parts.push(std::mem::take(&mut current));
            parts.push("\n".into());
        } else if ch == '\r' && chars.peek() == Some(&'\n') {
            chars.next();
            parts.push(std::mem::take(&mut current));
            parts.push("\r\n".into());
        } else {
            current.push(ch);
        }
    }
    parts.push(current);
    if parts.last().is_some_and(String::is_empty) {
        parts.pop();
    }
    let mut lines: Vec<String> = Vec::new();
    for (index, part) in parts.into_iter().enumerate() {
        if index % 2 == 1 {
            if let Some(last) = lines.last_mut() {
                last.push_str(&part);
            }
        } else {
            lines.push(part);
        }
    }
    // removeEmpty
    lines.into_iter().filter(|line| !line.is_empty()).collect()
}

#[derive(Clone)]
struct Component {
    count: usize,
    added: bool,
    removed: bool,
    previous: Option<std::rc::Rc<Component>>,
}

#[derive(Clone)]
struct Path {
    old_pos: isize,
    last: Option<std::rc::Rc<Component>>,
}

/// One change object of `diffLines`.
#[derive(Clone, Debug)]
struct Change {
    value: String,
    added: bool,
    removed: bool,
}

fn add_to_path(path: &Path, added: bool, removed: bool, old_inc: isize) -> Path {
    match &path.last {
        Some(last) if last.added == added && last.removed == removed => Path {
            old_pos: path.old_pos + old_inc,
            last: Some(std::rc::Rc::new(Component {
                count: last.count + 1,
                added,
                removed,
                previous: last.previous.clone(),
            })),
        },
        last => Path {
            old_pos: path.old_pos + old_inc,
            last: Some(std::rc::Rc::new(Component {
                count: 1,
                added,
                removed,
                previous: last.clone(),
            })),
        },
    }
}

fn extract_common(path: &mut Path, new: &[String], old: &[String], diagonal: isize) -> isize {
    let (new_len, old_len) = (new.len() as isize, old.len() as isize);
    let mut old_pos = path.old_pos;
    let mut new_pos = old_pos - diagonal;
    let mut common = 0;
    while new_pos + 1 < new_len && old_pos + 1 < old_len && old[(old_pos + 1) as usize] == new[(new_pos + 1) as usize] {
        new_pos += 1;
        old_pos += 1;
        common += 1;
    }
    if common > 0 {
        path.last = Some(std::rc::Rc::new(Component {
            count: common,
            added: false,
            removed: false,
            previous: path.last.clone(),
        }));
    }
    path.old_pos = old_pos;
    new_pos
}

fn build_values(last: Option<std::rc::Rc<Component>>, new: &[String], old: &[String]) -> Vec<Change> {
    let mut components = Vec::new();
    let mut cursor = last;
    while let Some(component) = cursor {
        cursor = component.previous.clone();
        components.push(component);
    }
    components.reverse();
    let (mut new_pos, mut old_pos) = (0usize, 0usize);
    let mut out = Vec::new();
    for component in components {
        if !component.removed {
            let value = new[new_pos..new_pos + component.count].concat();
            new_pos += component.count;
            if !component.added {
                old_pos += component.count;
            }
            out.push(Change {
                value,
                added: component.added,
                removed: false,
            });
        } else {
            let value = old[old_pos..old_pos + component.count].concat();
            old_pos += component.count;
            out.push(Change {
                value,
                added: false,
                removed: true,
            });
        }
    }
    out
}

/// `diffLines(old, new, { timeout })`: `None` once the search passes the
/// deadline (checked before each edit length, as jsdiff's synchronous loop).
fn diff_lines(old_text: &str, new_text: &str, deadline: Option<std::time::Instant>) -> Option<Vec<Change>> {
    let old = tokenize(old_text);
    let new = tokenize(new_text);
    let (new_len, old_len) = (new.len() as isize, old.len() as isize);
    let mut edit_length: isize = 1;
    let max_edit_length = new_len + old_len;
    let mut best: HashMap<isize, Path> = HashMap::new();
    let mut first = Path {
        old_pos: -1,
        last: None,
    };
    let new_pos = extract_common(&mut first, &new, &old, 0);
    if first.old_pos + 1 >= old_len && new_pos + 1 >= new_len {
        return Some(build_values(first.last, &new, &old));
    }
    best.insert(0, first);
    let mut min_diagonal = isize::MIN;
    let mut max_diagonal = isize::MAX;
    while edit_length <= max_edit_length && deadline.is_none_or(|deadline| std::time::Instant::now() <= deadline) {
        let mut diagonal = min_diagonal.max(-edit_length);
        while diagonal <= max_diagonal.min(edit_length) {
            let remove_path = best.get(&(diagonal - 1)).cloned();
            let add_path = best.get(&(diagonal + 1)).cloned();
            if remove_path.is_some() {
                best.remove(&(diagonal - 1));
            }
            let can_add = add_path.as_ref().is_some_and(|add| {
                let add_new_pos = add.old_pos - diagonal;
                0 <= add_new_pos && add_new_pos < new_len
            });
            let can_remove = remove_path.as_ref().is_some_and(|remove| remove.old_pos + 1 < old_len);
            if !can_add && !can_remove {
                best.remove(&diagonal);
                diagonal += 2;
                continue;
            }
            let mut base = if !can_remove
                || (can_add && remove_path.as_ref().expect("remove").old_pos < add_path.as_ref().expect("add").old_pos)
            {
                add_to_path(add_path.as_ref().expect("add"), true, false, 0)
            } else {
                add_to_path(remove_path.as_ref().expect("remove"), false, true, 1)
            };
            let new_pos = extract_common(&mut base, &new, &old, diagonal);
            if base.old_pos + 1 >= old_len && new_pos + 1 >= new_len {
                return Some(build_values(base.last, &new, &old));
            }
            if base.old_pos + 1 >= old_len {
                max_diagonal = max_diagonal.min(diagonal - 1);
            }
            if new_pos + 1 >= new_len {
                min_diagonal = min_diagonal.max(diagonal + 1);
            }
            best.insert(diagonal, base);
            diagonal += 2;
        }
        edit_length += 1;
    }
    None
}

/// `splitLines(text)` of `patch/create.js`.
fn split_lines(text: &str) -> Vec<String> {
    let trailing = text.ends_with('\n');
    let mut result: Vec<String> = text.split('\n').map(|line| format!("{line}\n")).collect();
    if trailing {
        result.pop();
    } else if let Some(mut last) = result.pop() {
        last.pop();
        result.push(last);
    }
    result
}

/// One hunk of `structuredPatch` (`StructuredPatchHunk`): 1-based starts
/// and line counts of each side, and its `' '`/`'-'`/`'+'` lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hunk {
    pub old_start: usize,
    pub old_lines: usize,
    pub new_start: usize,
    pub new_lines: usize,
    pub lines: Vec<String>,
}

/// `structuredPatch('', '', old, new, undefined, undefined, { context, timeout })`:
/// the hunks, or `None` when the line comparison ran past `timeout`
/// (jsdiff's `abortAfterTimestamp`, checked before each edit length).
pub fn structured_patch(old_text: &str, new_text: &str, context: usize, timeout: Option<std::time::Duration>) -> Option<Vec<Hunk>> {
    let deadline = timeout.map(|timeout| std::time::Instant::now() + timeout);
    let mut diff: Vec<(Change, Vec<String>)> = diff_lines(old_text, new_text, deadline)?
        .into_iter()
        .map(|change| {
            let lines = split_lines(&change.value);
            (change, lines)
        })
        .collect();
    diff.push((
        Change {
            value: String::new(),
            added: false,
            removed: false,
        },
        Vec::new(),
    ));
    let mut hunks: Vec<Hunk> = Vec::new();
    let (mut old_range_start, mut new_range_start) = (0usize, 0usize);
    let mut cur_range: Vec<String> = Vec::new();
    let (mut old_line, mut new_line) = (1usize, 1usize);
    let context_lines = |lines: &[String]| lines.iter().map(|l| format!(" {l}")).collect::<Vec<_>>();
    for i in 0..diff.len() {
        let (current, lines) = (&diff[i].0, &diff[i].1);
        if current.added || current.removed {
            if old_range_start == 0 {
                old_range_start = old_line;
                new_range_start = new_line;
                if i > 0 {
                    let prev = &diff[i - 1].1;
                    cur_range = if context > 0 {
                        context_lines(&prev[prev.len().saturating_sub(context)..])
                    } else {
                        Vec::new()
                    };
                    old_range_start -= cur_range.len();
                    new_range_start -= cur_range.len();
                }
            }
            for line in lines {
                cur_range.push(format!("{}{line}", if current.added { '+' } else { '-' }));
            }
            if current.added {
                new_line += lines.len();
            } else {
                old_line += lines.len();
            }
        } else {
            if old_range_start != 0 {
                if lines.len() <= context * 2 && i + 2 < diff.len() {
                    cur_range.extend(context_lines(lines));
                } else {
                    let size = lines.len().min(context);
                    cur_range.extend(context_lines(&lines[..size]));
                    hunks.push(Hunk {
                        old_start: old_range_start,
                        old_lines: old_line - old_range_start + size,
                        new_start: new_range_start,
                        new_lines: new_line - new_range_start + size,
                        lines: std::mem::take(&mut cur_range),
                    });
                    old_range_start = 0;
                    new_range_start = 0;
                }
            }
            old_line += lines.len();
            new_line += lines.len();
        }
    }
    for hunk in &mut hunks {
        let lines = &mut hunk.lines;
        let mut i = 0;
        while i < lines.len() {
            if lines[i].ends_with('\n') {
                lines[i].pop();
            } else {
                lines.insert(i + 1, "\\ No newline at end of file".into());
                i += 1;
            }
            i += 1;
        }
    }
    Some(hunks)
}

/// The hunk line lists of `structuredPatch('', '', old, new, _, _, { context })`.
pub fn structured_patch_lines(old_text: &str, new_text: &str, context: usize) -> Vec<Vec<String>> {
    structured_patch(old_text, new_text, context, None)
        .unwrap_or_default()
        .into_iter()
        .map(|hunk| hunk.lines)
        .collect()
}

/// `computeHunkDiffs(path, before, after)`.
pub fn compute_hunk_diffs(path: &str, before: &str, after: &str) -> Vec<FileDiff> {
    let mut diffs = Vec::new();
    for hunk in structured_patch_lines(before, after, DIFF_CONTEXT) {
        let mut old_lines: Vec<&str> = Vec::new();
        let mut new_lines: Vec<&str> = Vec::new();
        for line in &hunk {
            if line.starts_with('\\') {
                continue;
            }
            let text = line.get(1..).unwrap_or("");
            if line.starts_with('-') {
                old_lines.push(text);
            } else if line.starts_with('+') {
                new_lines.push(text);
            } else {
                old_lines.push(text);
                new_lines.push(text);
            }
        }
        diffs.push(FileDiff {
            path: path.to_owned(),
            old_text: (!old_lines.is_empty()).then(|| old_lines.join("\n")),
            new_text: new_lines.join("\n"),
        });
    }
    diffs
}

/// The diffs as `[{ path, oldText, newText }]`.
pub fn diffs_json(diffs: &[FileDiff]) -> Value {
    Value::Array(diffs.iter().map(FileDiff::to_json).collect())
}
