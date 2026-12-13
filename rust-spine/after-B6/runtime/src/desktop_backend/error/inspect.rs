//! Color-free Node inspection for the values conveyed to the native backend. Length and
//! clipping use UTF-16 code units, while array column padding uses display widths.
use super::*;
use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;

#[derive(Copy, Clone)]
pub(super) struct Options {
    pub depth: usize,
    pub array: usize,
    pub string: usize,
    pub width: usize,
}
type Id = (usize, usize);
pub(super) fn inspect(v: &BackendFailure, opts: Options) -> Units {
    Inspector {
        opts,
        seen: vec![],
        references: HashMap::new(),
        current_depth: 0,
    }
    .value(v, 0)
}
fn quote(v: &[u16]) -> Units {
    let q = if !v.contains(&39) {
        39
    } else if !v.contains(&34) {
        34
    } else if !v.contains(&96) && !v.windows(2).any(|w| w == [36, 123]) {
        96
    } else {
        39
    };
    let mut out = vec![q];
    let mut i = 0;
    while i < v.len() {
        let c = v[i];
        i += 1;
        match c {
            8 => out.extend(units("\\b")),
            9 => out.extend(units("\\t")),
            10 => out.extend(units("\\n")),
            12 => out.extend(units("\\f")),
            13 => out.extend(units("\\r")),
            0..=31 | 127..=159 => out.extend(units(&format!("\\x{c:02X}"))),
            0xd800..=0xdbff if v.get(i).is_some_and(|k| (0xdc00..=0xdfff).contains(k)) => {
                out.push(c);
                out.push(v[i]);
                i += 1;
            }
            0xd800..=0xdfff => out.extend(units(&format!("\\u{c:04x}"))),
            _ if c == 92 || c == q => {
                out.push(92);
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out.push(q);
    out
}
fn key(v: &WireText) -> Units {
    let ascii = |c: u16| c == 95 || (65..=90).contains(&c) || (97..=122).contains(&c);
    if v.0 == units("__proto__") {
        return units("['__proto__']");
    }
    if v.0.first().is_some_and(|&c| ascii(c))
        && v.0.iter().all(|&c| ascii(c) || (48..=57).contains(&c))
    {
        v.0.clone()
    } else {
        quote(&v.0)
    }
}
pub(super) fn error_string(e: &ErrorData) -> Units {
    if e.name.0.is_empty() {
        return e.message.0.clone();
    }
    if e.message.0.is_empty() {
        return e.name.0.clone();
    }
    [&e.name.0[..], &[58, 32], &e.message.0].concat()
}
fn stack(e: &ErrorData) -> Units {
    e.stack
        .as_ref()
        .filter(|s| !s.0.is_empty())
        .map_or_else(|| error_string(e), |s| s.0.clone())
}
fn subsequence(h: &[u16], n: &[u16]) -> Option<usize> {
    if n.is_empty() {
        Some(0)
    } else {
        h.windows(n.len()).position(|s| s == n)
    }
}
fn stack_frames(e: &ErrorData, owner: &BackendFailure, mut s: Units) -> Units {
    let name = &e.name.0;
    let class = units(&e.class);
    if name.ends_with(&units("Error"))
        && s.starts_with(name)
        && matches!(s.get(name.len()), None | Some(58 | 10))
        && *name != class
    {
        let mut prefix = class.clone();
        if subsequence(&class, name).is_none() {
            prefix.extend(units(" ["));
            prefix.extend(name);
            prefix.push(93);
        }
        s.splice(..name.len(), prefix);
    }
    let after = if e.message.0.is_empty() {
        0
    } else {
        subsequence(&s, &e.message.0)
            .filter(|i| *i != 0)
            .map_or(0, |i| i + e.message.0.len())
    };
    let at = units("\n    at");
    let Some(i) = subsequence(&s[after..], &at).map(|i| i + after) else {
        return [&[91][..], &s, &[93]].concat();
    };
    let mut frames = s[i + 1..]
        .split(|&c| c == 10)
        .map(|part| part.to_vec())
        .collect::<Vec<_>>();
    if let Some(cause) = e.cause.as_ref().map(|l| owner.edge(l)) {
        if let Node::Error(c) = cause.node() {
            let cs = stack(c);
            if let Some(p) = subsequence(&cs, &at) {
                let theirs = cs[p + 1..].split(|&v| v == 10).collect::<Vec<_>>();
                for j in 0..frames.len().saturating_sub(3) {
                    if let Some(k) = theirs.iter().position(|row| **row == frames[j]) {
                        let len = frames[j..]
                            .iter()
                            .zip(&theirs[k..])
                            .take_while(|(a, b)| a.as_slice() == **b)
                            .count();
                        if len > 3 {
                            frames.splice(
                                j + 1..j + len - 1,
                                [units(&format!(
                                    "    ... {} lines matching cause stack trace ...",
                                    len - 2
                                ))],
                            );
                            break;
                        }
                    }
                }
            }
        }
    }
    if frames.len() > 10 {
        collapse_frames(&mut frames);
    }
    s.truncate(i + 1);
    s.extend(frames.join(&10));
    s
}

fn collapse_frames(frames: &mut Vec<Units>) {
    let mut positions: HashMap<&[u16], Vec<usize>> = HashMap::new();
    for (i, line) in frames.iter().enumerate() {
        positions.entry(line).or_default().push(i);
    }
    if frames.len() - positions.len() <= 3 {
        return;
    }
    let mut i = 0;
    let mut omitted = Vec::new();
    while i + 3 < frames.len() {
        let slots = &positions[&frames[i][..]];
        let later = &slots[slots.partition_point(|&pos| pos <= i)..];
        let Some(last) = later.last() else {
            i += 1;
            continue;
        };
        let mut range = last - i;
        if range < 3 {
            i += 1;
            continue;
        }
        let mut extras = Vec::new();
        if later.len() > 1 {
            range = 0;
            for pos in later {
                let mut dist = pos - i;
                while dist != 0 {
                    let remainder = range % dist;
                    if range != 0 && !extras.contains(&range) {
                        extras.push(range);
                    }
                    range = dist;
                    dist = remainder;
                }
                if range == 1 {
                    break;
                }
            }
            extras.retain(|n| *n != range);
        }
        let (mut best, mut count) = (range, 0);
        loop {
            let repeats = frames[i + range..]
                .chunks(range)
                .take_while(|chunk| *chunk == &frames[i..i + range])
                .count();
            if repeats * range > count * best {
                best = range;
                count = repeats;
            }
            let Some(next) = extras.pop() else {
                break;
            };
            range = next;
        }
        if best * count >= 3 {
            omitted.push((i + best, best, count));
            i += best * (count + 1);
        } else {
            i += 1;
        }
    }
    for (at, n, k) in omitted.into_iter().rev() {
        let end = if k > 1 {
            format!("{n} lines {k} times...")
        } else {
            "lines ...".into()
        };
        frames.splice(
            at..at + n * k,
            [units(&format!(
                "    ... collapsed {} duplicate lines matching above {end}",
                n * k
            ))],
        );
    }
}

fn display_width(s: &[u16]) -> usize {
    use icu_properties::{
        props::{EastAsianWidth, EmojiPresentation, GeneralCategory},
        CodePointMapData, CodePointSetData,
    };
    let eaw = CodePointMapData::<EastAsianWidth>::new();
    let category = CodePointMapData::<GeneralCategory>::new();
    let emoji = CodePointSetData::new::<EmojiPresentation>();
    String::from_utf16_lossy(s)
        .nfc()
        .map(|c| {
            if matches!(
                category.get(c),
                GeneralCategory::NonspacingMark
                    | GeneralCategory::EnclosingMark
                    | GeneralCategory::Format
                    | GeneralCategory::Control
            ) {
                0
            } else if matches!(eaw.get(c), EastAsianWidth::Wide | EastAsianWidth::Fullwidth)
                || emoji.contains(c)
            {
                2
            } else {
                1
            }
        })
        .sum()
}

fn group(out: &mut Vec<Units>, n: usize, number: bool, indent: usize, width: usize) {
    if out.len() <= 6 || n == 0 {
        return;
    }
    let lens: Vec<_> = out[..n].iter().map(|x| display_width(x)).collect();
    let longest = *lens.iter().max().unwrap();
    let actual = longest + 2;
    let total = lens.iter().sum::<usize>() + 2 * n;
    if actual * 3 + indent >= width || (total <= 5 * actual && longest > 6) {
        return;
    }
    let bias = (actual as f64 - total as f64 / out.len() as f64).sqrt();
    let adjusted = (actual as f64 - 3.0 - bias).max(1.0);
    let cols = (((2.5 * adjusted * n as f64).sqrt() / adjusted).round() as usize)
        .min((width - indent) / actual)
        .min(12);
    if cols <= 1 {
        return;
    }
    let widths = (0..cols)
        .map(|i| {
            lens.iter()
                .skip(i)
                .step_by(cols)
                .copied()
                .max()
                .unwrap_or(0)
        })
        .collect::<Vec<_>>();
    let mut rows = Vec::new();
    for start in (0..n).step_by(cols) {
        let end = (start + cols).min(n);
        let mut row = Vec::new();
        for j in start..end {
            let pad = widths[j - start] - lens[j];
            if number {
                row.resize(row.len() + pad, 32);
            }
            row.extend_from_slice(&out[j]);
            if j + 1 < end {
                row.extend([44, 32]);
                if !number {
                    row.resize(row.len() + pad, 32);
                }
            }
        }
        rows.push(row);
    }
    rows.extend(out.drain(n..));
    *out = rows;
}

struct Inspector {
    opts: Options,
    seen: Vec<Id>,
    references: HashMap<Id, usize>,
    current_depth: usize,
}
impl Inspector {
    fn string(&self, v: &[u16], indent: usize) -> Units {
        let clipped = &v[..v.len().min(self.opts.string)];
        let mut out = if clipped.len() > 16 && clipped.len() + indent + 4 > self.opts.width {
            let mut joiner = units(" +\n");
            joiner.resize(joiner.len() + indent + 2, 32);
            clipped
                .split_inclusive(|&c| c == 10)
                .map(quote)
                .collect::<Vec<_>>()
                .join(joiner.as_slice())
        } else {
            quote(clipped)
        };
        if clipped.len() < v.len() {
            let n = v.len() - clipped.len();
            out.extend(units(&format!(
                "... {n} more character{}",
                if n > 1 { "s" } else { "" }
            )));
        }
        out
    }
    fn value(&mut self, v: &BackendFailure, depth: usize) -> Units {
        let indent = 2 * depth;
        let mut base = Vec::new();
        let mut left = 123;
        let mut right = 125;
        let mut fields = Vec::new();
        let mut count = 0;
        let mut numbers = false;
        let class = match v.node() {
            Node::Null => return units("null"),
            Node::Undefined => return units("undefined"),
            Node::Bool(b) => return units(if *b { "true" } else { "false" }),
            Node::Number(n) => {
                return units(&if *n == 0.0 && n.is_sign_negative() {
                    "-0".into()
                } else {
                    crate::scalar_ops::number_text(*n)
                })
            }
            Node::Text(t) => return self.string(&t.0, indent),
            Node::BigInt(n) => return units(&format!("{n}n")),
            Node::Symbol(s) => return symbol(s),
            Node::Array(items) => {
                if items.is_empty() {
                    return units("[]");
                }
                left = 91;
                right = 93;
                "Array"
            }
            Node::Object(m) => {
                if m.is_empty() {
                    return units("{}");
                }
                "Object"
            }
            Node::Error(e) => {
                let raw = stack(e);
                fields.extend(
                    e.fields
                        .iter()
                        .filter(|(k, val)| {
                            if k.0 == units("stack") {
                                return false;
                            }
                            if k.0 == units("name") || k.0 == units("message") {
                                if let Node::Text(t) = v.edge(val).node() {
                                    return subsequence(&raw, &t.0).is_none();
                                }
                                return false;
                            }
                            true
                        })
                        .map(|(k, val)| (key(k), v.edge(val))),
                );
                if let Some(c) = e.cause.as_ref().filter(|_| e.enumerable("cause").is_none()) {
                    fields.push((units("[cause]"), v.edge(c)));
                }
                if let Some(a) = e.errors.as_ref().filter(|l| {
                    e.enumerable("errors").is_none() && matches!(v.edge(l).node(), Node::Array(_))
                }) {
                    fields.push((units("[errors]"), v.edge(a)));
                }
                base = stack_frames(e, v, raw)
                    .split(|&c| c == 10)
                    .map(|s| s.to_vec())
                    .collect::<Vec<_>>()
                    .join([&[10][..], &vec![32; indent]].concat().as_slice());
                if fields.is_empty() {
                    return base;
                }
                &e.class
            }
        };
        if self.seen.contains(&v.id()) {
            let n = self.references.len() + 1;
            let id = self.references.entry(v.id()).or_insert(n);
            return units(&format!("[Circular *{id}]"));
        }
        if depth > self.opts.depth {
            return units(&format!("[{class}]"));
        }
        self.seen.push(v.id());
        self.current_depth = depth + 1;
        let mut out = Vec::new();
        match v.node() {
            Node::Array(items) => {
                count = items.len().min(self.opts.array);
                numbers = items[..count.saturating_add(1).min(items.len())]
                    .iter()
                    .all(|l| matches!(v.edge(l).node(), Node::Number(_) | Node::BigInt(_)));
                for item in &items[..count] {
                    out.push(self.value(&v.edge(item), depth + 1));
                }
                let n = items.len() - count;
                if n > 0 {
                    out.push(units(&format!(
                        "... {n} more item{}",
                        if n > 1 { "s" } else { "" }
                    )));
                }
            }
            Node::Object(m) => fields = m.iter().map(|(k, val)| (key(k), v.edge(val))).collect(),
            _ => (),
        }
        for (mut label, child) in fields {
            label.extend([58, 32]);
            label.extend(self.value(&child, depth + 1));
            out.push(label);
        }
        self.seen.pop();
        if let Some(id) = self.references.get(&v.id()) {
            let mut prefix = units(&format!("<ref *{id}>"));
            if !base.is_empty() {
                prefix.push(32);
                prefix.extend(base);
            }
            base = prefix;
        }
        let entries = out.len();
        if left == 91 {
            group(&mut out, count, numbers, indent, self.opts.width);
        }
        let single = self.current_depth.saturating_sub(depth + 1) < 3
            && entries == out.len()
            && !base.contains(&10)
            && 2 * out.len()
                + indent
                + 1
                + base.len()
                + 10
                + out.iter().map(Vec::len).sum::<usize>()
                <= self.opts.width
            && !out.iter().any(|row| row.contains(&10));
        if !base.is_empty() {
            base.push(32);
        }
        base.push(left);
        if single {
            base.push(32);
            base.extend(out.join(&[44, 32][..]));
            base.push(32);
        } else {
            let mut nl = vec![10];
            nl.resize(indent + 1, 32);
            let mut row = nl.clone();
            row.extend([32, 32]);
            base.extend(&row);
            base.extend(out.join([&[44][..], &row].concat().as_slice()));
            base.extend(nl);
        }
        base.push(right);
        base
    }
}
