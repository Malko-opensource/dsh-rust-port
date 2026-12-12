//! A backtracking matcher for ECMAScript `RegExp` patterns without flags (`new RegExp(pattern)` then `.test`), as
//! V8 in Node 24.22.3 accepts and matches them: the original's CI runs Node 24 (its `engines` also admits
//! `>=26.13.1`), and the recordings and Unicode 17.0 tables come from 24.22.3. It follows the non-Unicode grammar
//! with the Annex B extensions: lookahead and lookbehind, numbered and named backreferences, duplicate group names
//! under V8 13.6's rule (see `Parser::declare`), escaped group names checked against `ID_Start`/`ID_Continue`,
//! scoped modifiers `(?ims-ims:…)` with V8 13.6's one-byte folding (see `Machine::one_byte`), lazy quantifiers,
//! legacy octal and identity escapes, and a literal `{`/`]`/`}` where no quantifier or class can start. Text and
//! pattern are UTF-16 code units, as in JavaScript.
//!
//! Lookbehind matches right to left, as V8 does: its terms run in reverse order, quantifiers are greedy backwards,
//! and a capture inside it takes the span that direction finds.
//!
//! Neither stage uses the native stack in proportion to the pattern or the text. The parser keeps open groups on
//! an explicit frame stack and emits relocatable code; the matcher is a loop over that code with an explicit
//! backtrack stack. Catastrophic backtracking time is the same as V8's (no step limit, as in the original). V8's
//! parse-time limit of 32767 capture groups is kept ("Too many captures"). V8 also refuses some deeply nested
//! patterns when it first compiles them for a match ("Stack overflow", "Regular expression too large" from
//! `.test`, at depths that depend on its native stack); this port has no such limit and matches them. That is a
//! recorded decision: those limits are properties of V8's machine stack, not of the language.
//!
//! Pattern errors only matter as "invalid"; their messages approximate V8's.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::js_regexp_tables::{CANONICALIZE, ID_CONTINUE, ID_START};

const LINE_TERMINATORS: [u16; 4] = [0x0A, 0x0D, 0x2028, 0x2029];
const SPACE: [(u16, u16); 10] = [
    (0x09, 0x0D),
    (0x20, 0x20),
    (0xA0, 0xA0),
    (0x1680, 0x1680),
    (0x2000, 0x200A),
    (0x2028, 0x2029),
    (0x202F, 0x202F),
    (0x205F, 0x205F),
    (0x3000, 0x3000),
    (0xFEFF, 0xFEFF),
];
const DIGIT: [(u16, u16); 1] = [(0x30, 0x39)];
const WORD: [(u16, u16); 4] = [(0x30, 0x39), (0x41, 0x5A), (0x5F, 0x5F), (0x61, 0x7A)];
/// The most capture groups V8 parses (more is "Too many captures"), measured with Node 26.13.1.
const MAX_CAPTURES: usize = 32767;
/// V8's `RegExpTree::kInfinity`: a larger quantifier bound saturates to it and means "no bound".
const INFINITY: u32 = 0x7FFF_FFFF;
const UNSET: usize = usize::MAX;

/// One instruction. Jumps are relative to the instruction's own index, so code chunks concatenate freely.
#[derive(Clone, Debug)]
enum Inst {
    Unit {
        unit: u16,
        ci: bool,
        back: bool,
    },
    Set {
        ranges: Vec<(u16, u16)>,
        negate: bool,
        ci: bool,
        back: bool,
    },
    Start {
        multi: bool,
    },
    End {
        multi: bool,
    },
    WordBoundary(bool),
    /// Continue at `prefer`; on backtrack, at `other`.
    Split {
        prefer: isize,
        other: isize,
    },
    Jump(isize),
    /// Capture slot `2g` (start) or `2g + 1` (end) := position.
    Save(usize),
    /// Clear the captures of groups `from..=to` (each iteration of a quantifier starts them fresh).
    Reset {
        from: usize,
        to: usize,
    },
    /// The first of `groups` that has a value (one group, or every group of a duplicated name).
    BackRef {
        groups: Vec<usize>,
        ci: bool,
        back: bool,
    },
    /// Resolved to [`Inst::BackRef`] once every name is known.
    NamedRef {
        name: String,
        ci: bool,
        back: bool,
    },
    /// Open a lookaround; `end` is where matching continues after it.
    LookStart {
        negate: bool,
        end: isize,
    },
    LookEnd,
    /// Counter of quantifier register `r` := 0.
    RepStart(usize),
    /// Loop head: enter the body or leave to `exit`, by the count, the bounds and greed.
    RepLoop {
        reg: usize,
        min: u32,
        max: Option<u32>,
        greedy: bool,
        exit: isize,
    },
    /// Remember where this iteration started.
    RepBody(usize),
    /// Iteration end: an iteration past the minimum that consumed nothing fails; else count it and loop.
    RepTail {
        reg: usize,
        min: u32,
        head: isize,
    },
    Match,
}

/// Code under construction: a rope of instructions, so wrapping a group or a loop around a body moves it instead
/// of copying it, and deep nesting costs no more than flat code. Flattening and dropping are iterative.
struct Code {
    len: usize,
    parts: Vec<Part>,
}

enum Part {
    One(Inst),
    Many(Code),
}

impl Code {
    fn one(inst: Inst) -> Code {
        Code {
            len: 1,
            parts: vec![Part::One(inst)],
        }
    }

    fn empty() -> Code {
        Code {
            len: 0,
            parts: Vec::new(),
        }
    }

    fn push(&mut self, inst: Inst) {
        self.len += 1;
        self.parts.push(Part::One(inst));
    }

    fn append(&mut self, code: Code) {
        self.len += code.len;
        self.parts.push(Part::Many(code));
    }

    fn cat(items: Vec<Code>) -> Code {
        let mut out = Code::empty();
        for item in items {
            out.append(item);
        }
        out
    }

    fn flatten(mut self) -> Vec<Inst> {
        let mut out = Vec::with_capacity(self.len);
        let mut stack = vec![std::mem::take(&mut self.parts).into_iter()];
        while let Some(top) = stack.last_mut() {
            match top.next() {
                None => {
                    stack.pop();
                }
                Some(Part::One(inst)) => out.push(inst),
                Some(Part::Many(mut code)) => {
                    stack.push(std::mem::take(&mut code.parts).into_iter())
                }
            }
        }
        out
    }
}

impl Drop for Code {
    fn drop(&mut self) {
        let mut pending = std::mem::take(&mut self.parts);
        while let Some(part) = pending.pop() {
            if let Part::Many(mut code) = part {
                pending.append(&mut code.parts);
            }
        }
    }
}

/// A compiled pattern.
#[derive(Clone, Debug)]
pub struct JsRegExp {
    program: Vec<Inst>,
    groups: usize,
    registers: usize,
    anchored: bool,
}

// ---- Unicode helpers ----

fn canonicalize(unit: u16) -> u16 {
    match CANONICALIZE.binary_search_by_key(&unit, |(u, _)| *u) {
        Ok(index) => CANONICALIZE[index].1,
        Err(_) => unit,
    }
}

/// Every unit sharing a canonical form, for the units whose class has more than one member.
fn fold_classes() -> &'static HashMap<u16, Vec<u16>> {
    static CLASSES: OnceLock<HashMap<u16, Vec<u16>>> = OnceLock::new();
    CLASSES.get_or_init(|| {
        let mut classes: HashMap<u16, Vec<u16>> = HashMap::new();
        for (unit, canonical) in CANONICALIZE {
            classes.entry(*canonical).or_default().push(*unit);
        }
        for (canonical, members) in classes.iter_mut() {
            if canonicalize(*canonical) == *canonical {
                members.push(*canonical);
            }
        }
        classes
    })
}

fn in_ranges32(table: &[(u32, u32)], cp: u32) -> bool {
    table
        .binary_search_by(|(lo, hi)| {
            if *hi < cp {
                std::cmp::Ordering::Less
            } else if *lo > cp {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

fn complement(ranges: &[(u16, u16)]) -> Vec<(u16, u16)> {
    let mut sorted = ranges.to_vec();
    sorted.sort();
    let mut out = Vec::new();
    let mut next: u32 = 0;
    for (lo, hi) in sorted {
        if u32::from(lo) > next {
            out.push((next as u16, lo - 1));
        }
        next = next.max(u32::from(hi) + 1);
    }
    if next <= 0xFFFF {
        out.push((next as u16, 0xFFFF));
    }
    out
}

fn is_word(unit: u16) -> bool {
    WORD.iter().any(|(lo, hi)| (*lo..=*hi).contains(&unit))
}

fn is_digit(unit: Option<u16>) -> bool {
    matches!(unit, Some(0x30..=0x39))
}

fn hex(unit: u16) -> Option<u32> {
    char::from_u32(u32::from(unit)).and_then(|c| c.to_digit(16))
}

fn in_set(ranges: &[(u16, u16)], unit: u16) -> bool {
    ranges.iter().any(|(lo, hi)| (*lo..=*hi).contains(&unit))
}

fn class_has(ranges: &[(u16, u16)], unit: u16, ci: bool) -> bool {
    if !ci {
        return in_set(ranges, unit);
    }
    match fold_classes().get(&canonicalize(unit)) {
        Some(members) => members.iter().any(|m| in_set(ranges, *m)),
        None => in_set(ranges, unit),
    }
}

fn same_unit(a: u16, b: u16, ci: bool) -> bool {
    a == b || (ci && canonicalize(a) == canonicalize(b))
}

// ---- Parser ----

#[derive(Clone, Copy, Default)]
struct Flags {
    ci: bool,
    multi: bool,
    dotall: bool,
}

enum ClassAtom {
    Unit(u16),
    Set(Vec<(u16, u16)>),
}

enum Kind {
    Root,
    Group(Option<usize>),
    Look { ahead: bool, negate: bool },
}

/// An open group: its finished alternatives and the terms of the current one.
struct Frame {
    kind: Kind,
    flags: Flags,
    back: bool,
    alts: Vec<Code>,
    terms: Vec<Code>,
    caps_before: usize,
    /// V8's `disjunction_capture_index`: the group's own index for a capture, else the captures started before it.
    cap_index: usize,
    /// V8 13.6's `non_participating_capture_group_interval`: captures that cannot take part in the current
    /// alternative, inherited from the enclosing group and widened at each `|`.
    interval: (usize, usize),
    /// The name of a named capture, declared when the group closes.
    name: Option<String>,
}

struct Parser {
    p: Vec<u16>,
    i: usize,
    total_groups: usize,
    has_names: bool,
    next_group: usize,
    next_reg: usize,
    /// Declared names with their group, in the order the groups closed.
    names: Vec<(String, usize)>,
}

fn err<T>(message: &str) -> Result<T, String> {
    Err(message.to_string())
}

/// Join terms into one sequence; a backward sequence runs its terms right to left.
fn sequence(mut terms: Vec<Code>, back: bool) -> Code {
    if back {
        terms.reverse();
    }
    Code::cat(terms)
}

/// `A1 | A2 | … | An` as splits and jumps.
fn alternation(mut alts: Vec<Code>) -> Code {
    if alts.len() == 1 {
        return alts.pop().unwrap_or_else(Code::empty);
    }
    let count = alts.len();
    let total: usize = alts.iter().map(|a| a.len).sum::<usize>() + 2 * (count - 1);
    let mut out = Code::empty();
    for (index, alt) in alts.into_iter().enumerate() {
        let last = index + 1 == count;
        if !last {
            // Split, then the alternative, then a jump past the rest.
            out.push(Inst::Split {
                prefer: 1,
                other: alt.len as isize + 2,
            });
        }
        out.append(alt);
        if !last {
            let here = out.len;
            out.push(Inst::Jump((total - here) as isize));
        }
    }
    out
}

impl Frame {
    fn new(
        kind: Kind,
        flags: Flags,
        back: bool,
        caps_before: usize,
        cap_index: usize,
        interval: (usize, usize),
    ) -> Frame {
        Frame {
            kind,
            flags,
            back,
            alts: Vec::new(),
            terms: Vec::new(),
            caps_before,
            cap_index,
            interval,
            name: None,
        }
    }

    fn finish(mut self) -> (Kind, Code, bool, usize) {
        let terms = std::mem::take(&mut self.terms);
        self.alts.push(sequence(terms, self.back));
        let body = alternation(self.alts);
        (self.kind, body, self.back, self.caps_before)
    }
}

impl Parser {
    fn peek(&self) -> Option<u16> {
        self.p.get(self.i).copied()
    }

    fn at(&self, offset: usize) -> Option<u16> {
        self.p.get(self.i + offset).copied()
    }

    fn eat(&mut self, unit: u8) -> bool {
        if self.peek() == Some(u16::from(unit)) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    /// Count capturing groups and note whether any group is named, as the early errors need both before parsing.
    fn prescan(&mut self) {
        let mut i = 0;
        let mut in_class = false;
        while i < self.p.len() {
            match self.p[i] {
                0x5C => i += 1,
                0x5B => in_class = true,
                0x5D => in_class = false,
                0x28 if !in_class => {
                    if self.p.get(i + 1) != Some(&0x3F) {
                        self.total_groups += 1;
                    } else if self.p.get(i + 2) == Some(&0x3C)
                        && !matches!(self.p.get(i + 3), Some(0x3D) | Some(0x21))
                    {
                        self.total_groups += 1;
                        self.has_names = true;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn parse(&mut self) -> Result<Vec<Inst>, String> {
        let code = self.parse_code()?;
        let mut program = code.flatten();
        program.push(Inst::Match);
        Ok(program)
    }

    fn parse_code(&mut self) -> Result<Code, String> {
        let mut stack = vec![Frame::new(
            Kind::Root,
            Flags::default(),
            false,
            0,
            0,
            (0, 0),
        )];
        while let Some(unit) = self.peek() {
            match unit {
                0x7C => {
                    self.i += 1;
                    let started = self.next_group;
                    let top = stack.last_mut().ok_or("parser stack is empty")?;
                    // V8 13.6 `RegExpParserState::NewAlternative`.
                    if top.interval.1 != 0 {
                        top.interval.1 = started;
                    } else {
                        top.interval = (top.cap_index, started);
                    }
                    let terms = std::mem::take(&mut top.terms);
                    let seq = sequence(terms, top.back);
                    top.alts.push(seq);
                }
                0x29 => {
                    if stack.len() == 1 {
                        return err("Unmatched ')'");
                    }
                    self.i += 1;
                    let frame = stack.pop().ok_or("parser stack is empty")?;
                    if let Some(name) = &frame.name {
                        self.declare(name, frame.cap_index, frame.interval)?;
                    }
                    let (kind, body, back, caps_before) = frame.finish();
                    let (chunk, quantifiable) = match kind {
                        Kind::Root => (body, false),
                        Kind::Group(None) => (body, true),
                        Kind::Group(Some(g)) => {
                            let (first, last) = if back {
                                (2 * g + 1, 2 * g)
                            } else {
                                (2 * g, 2 * g + 1)
                            };
                            let mut out = Code::one(Inst::Save(first));
                            out.append(body);
                            out.push(Inst::Save(last));
                            (out, true)
                        }
                        Kind::Look { ahead, negate } => {
                            let mut out = Code::one(Inst::LookStart {
                                negate,
                                end: body.len as isize + 2,
                            });
                            out.append(body);
                            out.push(Inst::LookEnd);
                            (out, ahead)
                        }
                    };
                    let chunk = self.quantify(chunk, quantifiable, caps_before)?;
                    stack
                        .last_mut()
                        .ok_or("parser stack is empty")?
                        .terms
                        .push(chunk);
                }
                0x28 => {
                    let top = stack.last().ok_or("parser stack is empty")?;
                    let (flags, back, interval) = (top.flags, top.back, top.interval);
                    let frame = self.open_group(flags, back, interval)?;
                    stack.push(frame);
                }
                _ => {
                    let top = stack.last().ok_or("parser stack is empty")?;
                    let (flags, back) = (top.flags, top.back);
                    let caps_before = self.next_group;
                    let (chunk, quantifiable) = self.atom(flags, back)?;
                    let chunk = self.quantify(chunk, quantifiable, caps_before)?;
                    stack
                        .last_mut()
                        .ok_or("parser stack is empty")?
                        .terms
                        .push(chunk);
                }
            }
        }
        if stack.len() != 1 {
            return err("Unterminated group");
        }
        let root = stack.pop().ok_or("parser stack is empty")?;
        let (_, body, _, _) = root.finish();
        Ok(body)
    }

    /// After `(`: a capture, a non-capturing or modifier group, or a lookaround.
    fn open_group(
        &mut self,
        flags: Flags,
        back: bool,
        interval: (usize, usize),
    ) -> Result<Frame, String> {
        self.i += 1;
        let caps_before = self.next_group;
        if !self.eat(b'?') {
            let g = self.new_group()?;
            return Ok(Frame::new(
                Kind::Group(Some(g)),
                flags,
                back,
                caps_before,
                g,
                interval,
            ));
        }
        let mut name = None;
        let (kind, flags, back) = match self.peek() {
            Some(0x3A) => {
                self.i += 1;
                (Kind::Group(None), flags, back)
            }
            Some(0x3D) | Some(0x21) => {
                let negate = self.peek() == Some(0x21);
                self.i += 1;
                (
                    Kind::Look {
                        ahead: true,
                        negate,
                    },
                    flags,
                    false,
                )
            }
            Some(0x3C) if matches!(self.at(1), Some(0x3D) | Some(0x21)) => {
                let negate = self.at(1) == Some(0x21);
                self.i += 2;
                (
                    Kind::Look {
                        ahead: false,
                        negate,
                    },
                    flags,
                    true,
                )
            }
            Some(0x3C) => {
                self.i += 1;
                let g = self.new_group()?;
                name = Some(self.group_name()?);
                (Kind::Group(Some(g)), flags, back)
            }
            Some(0x69) | Some(0x6D) | Some(0x73) | Some(0x2D) => {
                (Kind::Group(None), self.modifiers(flags)?, back)
            }
            _ => return err("Invalid group"),
        };
        let cap_index = match kind {
            Kind::Group(Some(g)) => g,
            _ => self.next_group,
        };
        let mut frame = Frame::new(kind, flags, back, caps_before, cap_index, interval);
        frame.name = name;
        Ok(frame)
    }

    /// V8 13.6 `CreateNamedCaptureAtIndex`, run as the group closes, with the group's own state: every earlier
    /// group of the name must lie in the interval of captures that cannot take part. Node 24 therefore admits
    /// `(?<x>(?<x>a)|b)`, which Node 26 rejects.
    fn declare(&mut self, name: &str, g: usize, interval: (usize, usize)) -> Result<(), String> {
        for (other, index) in &self.names {
            if other == name && (*index < interval.0 || *index > interval.1) {
                return err("Duplicate capture group name");
            }
        }
        self.names.push((name.to_string(), g));
        Ok(())
    }

    fn new_group(&mut self) -> Result<usize, String> {
        self.next_group += 1;
        if self.next_group > MAX_CAPTURES {
            return err("Too many captures");
        }
        Ok(self.next_group)
    }

    /// `(?ims-ims:`: no flag twice, not both lists empty.
    fn modifiers(&mut self, mut flags: Flags) -> Result<Flags, String> {
        let mut seen: Vec<u16> = Vec::new();
        let mut take =
            |parser: &mut Parser, on: bool, flags: &mut Flags| -> Result<usize, String> {
                let mut count = 0;
                while let Some(unit @ (0x69 | 0x6D | 0x73)) = parser.peek() {
                    if seen.contains(&unit) {
                        return err("Repeated flag in flag group");
                    }
                    seen.push(unit);
                    match unit {
                        0x69 => flags.ci = on,
                        0x6D => flags.multi = on,
                        _ => flags.dotall = on,
                    }
                    parser.i += 1;
                    count += 1;
                }
                Ok(count)
            };
        let added = take(self, true, &mut flags)?;
        if self.eat(b'-') {
            let removed = take(self, false, &mut flags)?;
            if added == 0 && removed == 0 {
                return err("Invalid flag group");
            }
        }
        if !self.eat(b':') {
            return err("Invalid group");
        }
        Ok(flags)
    }

    /// `RegExpUnicodeEscapeSequence[+UnicodeMode]` after `\u`: `{hex}` or `XXXX`, joining an escaped surrogate pair.
    fn unicode_escape(&mut self) -> Option<u32> {
        if self.eat(b'{') {
            let mut value: u32 = 0;
            let mut digits = 0;
            while let Some(d) = self.peek().and_then(hex) {
                value = value.saturating_mul(16).saturating_add(d);
                digits += 1;
                self.i += 1;
            }
            if digits == 0 || !self.eat(b'}') || value > 0x10FFFF {
                return None;
            }
            return Some(value);
        }
        let four = |parser: &Parser, from: usize| -> Option<u32> {
            (0..4).try_fold(0u32, |acc, k| {
                parser.at(from + k).and_then(hex).map(|d| acc * 16 + d)
            })
        };
        let lead = four(self, 0)?;
        self.i += 4;
        if (0xD800..=0xDBFF).contains(&lead)
            && self.peek() == Some(0x5C)
            && self.at(1) == Some(0x75)
        {
            if let Some(trail) = four(self, 2).filter(|t| (0xDC00..=0xDFFF).contains(t)) {
                self.i += 6;
                return Some(0x10000 + ((lead - 0xD800) << 10) + (trail - 0xDC00));
            }
        }
        Some(lead)
    }

    /// `RegExpIdentifierName` then `>`: `ID_Start`/`$`/`_`, then `ID_Continue`/`$`/ZWNJ/ZWJ, escapes allowed.
    fn group_name(&mut self) -> Result<String, String> {
        let invalid = || err("Invalid capture group name");
        let mut name = String::new();
        loop {
            let Some(unit) = self.peek() else {
                return invalid();
            };
            if unit == 0x3E {
                self.i += 1;
                break;
            }
            let cp = if unit == 0x5C {
                self.i += 1;
                if !self.eat(b'u') {
                    return invalid();
                }
                match self.unicode_escape() {
                    Some(cp) => cp,
                    None => return invalid(),
                }
            } else if (0xD800..=0xDBFF).contains(&unit)
                && self.at(1).is_some_and(|t| (0xDC00..=0xDFFF).contains(&t))
            {
                let trail = self.at(1).unwrap_or_default();
                self.i += 2;
                0x10000 + ((u32::from(unit) - 0xD800) << 10) + (u32::from(trail) - 0xDC00)
            } else {
                self.i += 1;
                u32::from(unit)
            };
            let valid = if name.is_empty() {
                cp == 0x24 || cp == 0x5F || in_ranges32(ID_START, cp)
            } else {
                cp == 0x24 || cp == 0x200C || cp == 0x200D || in_ranges32(ID_CONTINUE, cp)
            };
            match char::from_u32(cp) {
                Some(c) if valid => name.push(c),
                _ => return invalid(),
            }
        }
        if name.is_empty() {
            return invalid();
        }
        Ok(name)
    }

    /// `{n}`, `{n,}` or `{n,m}` at the cursor: `(min, max, length)`, bounds saturating as V8's do.
    fn braced(&self) -> Option<(u32, Option<u32>, usize)> {
        let mut j = self.i + 1;
        let number = |j: &mut usize| -> Option<u32> {
            let start = *j;
            let mut value: u32 = 0;
            while let Some(d) = self
                .p
                .get(*j)
                .copied()
                .filter(|u| (0x30..=0x39).contains(u))
            {
                value = value
                    .saturating_mul(10)
                    .saturating_add(u32::from(d - 0x30))
                    .min(INFINITY);
                *j += 1;
            }
            (*j > start).then_some(value)
        };
        let min = number(&mut j)?;
        let max = if self.p.get(j) == Some(&0x2C) {
            j += 1;
            number(&mut j)
        } else {
            Some(min)
        };
        let open_ended = self.p.get(j - 1) == Some(&0x2C);
        (self.p.get(j) == Some(&0x7D)).then(|| {
            let max = if open_ended { None } else { max };
            (min, max.filter(|m| *m != INFINITY), j + 1 - self.i)
        })
    }

    fn quantifier(&mut self) -> Result<Option<(u32, Option<u32>, bool)>, String> {
        let (min, max) = match self.peek() {
            Some(0x2A) => (0, None),
            Some(0x2B) => (1, None),
            Some(0x3F) => (0, Some(1)),
            Some(0x7B) => match self.braced() {
                Some((min, max, len)) => {
                    if max.is_some_and(|m| m < min) {
                        return err("numbers out of order in {} quantifier");
                    }
                    self.i += len - 1;
                    (min, max)
                }
                None => return Ok(None),
            },
            _ => return Ok(None),
        };
        self.i += 1;
        let greedy = !self.eat(b'?');
        Ok(Some((min, max, greedy)))
    }

    /// Wrap `chunk` in a loop when a quantifier follows.
    fn quantify(
        &mut self,
        chunk: Code,
        quantifiable: bool,
        caps_before: usize,
    ) -> Result<Code, String> {
        let Some((min, max, greedy)) = self.quantifier()? else {
            return Ok(chunk);
        };
        if !quantifiable {
            return err("Nothing to repeat");
        }
        let reg = self.next_reg;
        self.next_reg += 1;
        let reset = self.next_group > caps_before;
        let body_len = chunk.len + usize::from(reset) + 1;
        let mut out = Code::one(Inst::RepStart(reg));
        out.push(Inst::RepLoop {
            reg,
            min,
            max,
            greedy,
            exit: body_len as isize + 2,
        });
        out.push(Inst::RepBody(reg));
        if reset {
            out.push(Inst::Reset {
                from: caps_before + 1,
                to: self.next_group,
            });
        }
        out.append(chunk);
        let tail = out.len as isize;
        out.push(Inst::RepTail {
            reg,
            min,
            head: 1 - tail,
        });
        Ok(out)
    }

    /// One atom other than a group, as code, and whether a quantifier may follow it.
    fn atom(&mut self, flags: Flags, back: bool) -> Result<(Code, bool), String> {
        let unit = self.peek().unwrap_or_default();
        let ci = flags.ci;
        Ok(match unit {
            0x5E => {
                self.i += 1;
                (Code::one(Inst::Start { multi: flags.multi }), false)
            }
            0x24 => {
                self.i += 1;
                (Code::one(Inst::End { multi: flags.multi }), false)
            }
            0x5C if matches!(self.at(1), Some(0x62) | Some(0x42)) => {
                let negate = self.at(1) == Some(0x42);
                self.i += 2;
                (Code::one(Inst::WordBoundary(!negate)), false)
            }
            0x2A | 0x2B | 0x3F => return err("Nothing to repeat"),
            0x7B if self.braced().is_some() => return err("Nothing to repeat"),
            0x5B => {
                self.i += 1;
                let (ranges, negate) = self.class()?;
                (
                    Code::one(Inst::Set {
                        ranges,
                        negate,
                        ci,
                        back,
                    }),
                    true,
                )
            }
            0x2E => {
                self.i += 1;
                let set = if flags.dotall {
                    Inst::Set {
                        ranges: vec![(0, 0xFFFF)],
                        negate: false,
                        ci: false,
                        back,
                    }
                } else {
                    Inst::Set {
                        ranges: LINE_TERMINATORS.iter().map(|u| (*u, *u)).collect(),
                        negate: true,
                        ci: false,
                        back,
                    }
                };
                (Code::one(set), true)
            }
            0x5C => {
                self.i += 1;
                (Code::one(self.atom_escape(ci, back)?), true)
            }
            _ => {
                self.i += 1;
                (Code::one(Inst::Unit { unit, ci, back }), true)
            }
        })
    }

    /// Annex B legacy octal escape starting at the cursor (a digit 0-7).
    fn octal(&mut self) -> u16 {
        let first = self.peek().unwrap_or(0x30) - 0x30;
        self.i += 1;
        let mut value = first;
        let limit = if first <= 3 { 2 } else { 1 };
        for _ in 0..limit {
            match self.peek() {
                Some(d @ 0x30..=0x37) => {
                    value = value * 8 + (d - 0x30);
                    self.i += 1;
                }
                _ => break,
            }
        }
        value
    }

    /// The escapes shared by atoms and classes, after the backslash. `None`: not one of them.
    fn character_escape(&mut self, in_class: bool) -> Result<Option<ClassAtom>, String> {
        let Some(unit) = self.peek() else {
            return err("\\ at end of pattern");
        };
        let set = |ranges: &[(u16, u16)], negate: bool| {
            Some(ClassAtom::Set(if negate {
                complement(ranges)
            } else {
                ranges.to_vec()
            }))
        };
        let out = match unit {
            0x64 | 0x44 => set(&DIGIT, unit == 0x44),
            0x77 | 0x57 => set(&WORD, unit == 0x57),
            0x73 | 0x53 => set(&SPACE, unit == 0x53),
            0x66 => Some(ClassAtom::Unit(0x0C)),
            0x6E => Some(ClassAtom::Unit(0x0A)),
            0x72 => Some(ClassAtom::Unit(0x0D)),
            0x74 => Some(ClassAtom::Unit(0x09)),
            0x76 => Some(ClassAtom::Unit(0x0B)),
            0x63 => {
                let control = self.at(1).filter(|u| {
                    matches!(*u, 0x41..=0x5A | 0x61..=0x7A)
                        || (in_class && (matches!(*u, 0x30..=0x39) || *u == 0x5F))
                });
                match control {
                    Some(c) => {
                        self.i += 2;
                        return Ok(Some(ClassAtom::Unit(c % 32)));
                    }
                    // `\c` without a control letter is a backslash; the `c` is read next.
                    None => return Ok(Some(ClassAtom::Unit(0x5C))),
                }
            }
            0x78 => match (self.at(1).and_then(hex), self.at(2).and_then(hex)) {
                (Some(a), Some(b)) => {
                    self.i += 3;
                    return Ok(Some(ClassAtom::Unit((a * 16 + b) as u16)));
                }
                _ => Some(ClassAtom::Unit(0x78)),
            },
            0x75 => {
                let digits: Option<Vec<u32>> = (1..=4).map(|k| self.at(k).and_then(hex)).collect();
                match digits {
                    Some(d) => {
                        self.i += 5;
                        return Ok(Some(ClassAtom::Unit(
                            d.iter().fold(0, |acc, x| acc * 16 + x) as u16,
                        )));
                    }
                    None => Some(ClassAtom::Unit(0x75)),
                }
            }
            0x30..=0x37 if in_class || unit == 0x30 => {
                if unit == 0x30 && !is_digit(self.at(1)) {
                    self.i += 1;
                    return Ok(Some(ClassAtom::Unit(0)));
                }
                return Ok(Some(ClassAtom::Unit(self.octal())));
            }
            0x38 | 0x39 if in_class => Some(ClassAtom::Unit(unit)),
            0x31..=0x39 => None,
            0x6B if self.has_names => {
                if in_class {
                    return err("Invalid escape");
                }
                None
            }
            0x62 if in_class => Some(ClassAtom::Unit(0x08)),
            _ => Some(ClassAtom::Unit(unit)),
        };
        if out.is_some() {
            self.i += 1;
        }
        Ok(out)
    }

    fn atom_escape(&mut self, ci: bool, back: bool) -> Result<Inst, String> {
        if let Some(atom) = self.character_escape(false)? {
            return Ok(match atom {
                ClassAtom::Unit(unit) => Inst::Unit { unit, ci, back },
                ClassAtom::Set(ranges) => Inst::Set {
                    ranges,
                    negate: false,
                    ci,
                    back,
                },
            });
        }
        if self.peek() == Some(0x6B) {
            self.i += 1;
            if !self.eat(b'<') {
                return err("Invalid named reference");
            }
            let name = self
                .group_name()
                .map_err(|_| "Invalid named reference".to_string())?;
            return Ok(Inst::NamedRef { name, ci, back });
        }
        // A decimal escape: a backreference when the pattern has that many groups, else legacy octal or identity.
        let start = self.i;
        let mut value: usize = 0;
        while let Some(d) = self.peek().filter(|u| (0x30..=0x39).contains(u)) {
            value = value
                .saturating_mul(10)
                .saturating_add(usize::from(d - 0x30));
            self.i += 1;
        }
        if value <= self.total_groups {
            return Ok(Inst::BackRef {
                groups: vec![value],
                ci,
                back,
            });
        }
        self.i = start;
        match self.peek() {
            Some(d @ (0x38 | 0x39)) => {
                self.i += 1;
                Ok(Inst::Unit { unit: d, ci, back })
            }
            _ => Ok(Inst::Unit {
                unit: self.octal(),
                ci,
                back,
            }),
        }
    }

    fn class_atom(&mut self) -> Result<ClassAtom, String> {
        let unit = self.peek().unwrap_or_default();
        self.i += 1;
        if unit != 0x5C {
            return Ok(ClassAtom::Unit(unit));
        }
        match self.character_escape(true)? {
            Some(atom) => Ok(atom),
            None => err("Invalid class escape"),
        }
    }

    fn class(&mut self) -> Result<(Vec<(u16, u16)>, bool), String> {
        let negate = self.eat(b'^');
        let mut ranges = Vec::new();
        loop {
            match self.peek() {
                None => return err("Unterminated character class"),
                Some(0x5D) => {
                    self.i += 1;
                    break;
                }
                _ => {}
            }
            let first = self.class_atom()?;
            if self.peek() == Some(0x2D) && self.at(1).is_some_and(|u| u != 0x5D) {
                self.i += 1;
                let second = self.class_atom()?;
                match (first, second) {
                    (ClassAtom::Unit(a), ClassAtom::Unit(b)) => {
                        if a > b {
                            return err("Range out of order in character class");
                        }
                        ranges.push((a, b));
                    }
                    (a, b) => {
                        for atom in [a, b] {
                            match atom {
                                ClassAtom::Unit(u) => ranges.push((u, u)),
                                ClassAtom::Set(s) => ranges.extend(s),
                            }
                        }
                        ranges.push((0x2D, 0x2D));
                    }
                }
                continue;
            }
            match first {
                ClassAtom::Unit(u) => ranges.push((u, u)),
                ClassAtom::Set(s) => ranges.extend(s),
            }
        }
        Ok((ranges, negate))
    }
}

// ---- Matcher ----

enum Bt {
    Choice {
        pc: usize,
        pos: usize,
    },
    Cap {
        slot: usize,
        old: usize,
    },
    Reg {
        index: usize,
        old: usize,
    },
    Look {
        negate: bool,
        pos: usize,
        cont: usize,
    },
}

#[derive(Default)]
struct Machine {
    /// The subject has no unit above U+00FF: V8 13.6 (Node 24) compiles its one-byte matcher, which drops a
    /// character above U+00FF and a class whose members all lie above U+00FF before case folding, because a
    /// `(?i:)` modifier does not set the pattern-wide flag that check reads. Node 26 folds them (`(?i:Ÿ)` matches
    /// `ÿ`); the port follows Node 24, the original's CI runtime.
    one_byte: bool,
    caps: Vec<usize>,
    regs: Vec<usize>,
    stack: Vec<Bt>,
    looks: Vec<usize>,
}

fn offset(pc: usize, by: isize) -> usize {
    (pc as isize + by) as usize
}

impl JsRegExp {
    /// `new RegExp(pattern)`: `Err` for a pattern JavaScript rejects with a `SyntaxError`.
    pub fn new(pattern: &str) -> Result<JsRegExp, String> {
        let mut parser = Parser {
            p: pattern.encode_utf16().collect(),
            i: 0,
            total_groups: 0,
            has_names: false,
            next_group: 0,
            next_reg: 0,
            names: Vec::new(),
        };
        parser.prescan();
        let mut program = parser.parse()?;
        for inst in program.iter_mut() {
            if let Inst::NamedRef { name, ci, back } = inst {
                let mut groups: Vec<usize> = parser
                    .names
                    .iter()
                    .filter(|(n, _)| n == name)
                    .map(|(_, g)| *g)
                    .collect();
                groups.sort_unstable();
                if groups.is_empty() {
                    return err("Invalid named capture referenced");
                }
                *inst = Inst::BackRef {
                    groups,
                    ci: *ci,
                    back: *back,
                };
            }
        }
        let anchored = matches!(program.first(), Some(Inst::Start { multi: false }));
        Ok(JsRegExp {
            program,
            groups: parser.next_group,
            registers: parser.next_reg,
            anchored,
        })
    }

    /// `RegExp.prototype.test` (no flags): whether the pattern matches anywhere in `text`.
    pub fn test(&self, text: &str) -> bool {
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut machine = Machine {
            one_byte: units.iter().all(|u| *u <= 0xFF),
            ..Machine::default()
        };
        let last = if self.anchored { 0 } else { units.len() };
        (0..=last).any(|start| self.exec(&units, start, &mut machine))
    }

    fn exec(&self, t: &[u16], start: usize, m: &mut Machine) -> bool {
        m.caps.clear();
        m.caps.resize(2 * (self.groups + 1), UNSET);
        m.regs.clear();
        m.regs.resize(2 * self.registers, 0);
        m.stack.clear();
        m.looks.clear();
        let mut pc = 0usize;
        let mut pos = start;
        loop {
            let ok = match &self.program[pc] {
                Inst::Match => return true,
                Inst::Unit { unit, ci, back } => {
                    let at = if *back { pos.checked_sub(1) } else { Some(pos) };
                    match at.and_then(|a| t.get(a)) {
                        Some(c) if !(m.one_byte && *unit > 0xFF) && same_unit(*c, *unit, *ci) => {
                            pos = if *back { pos - 1 } else { pos + 1 };
                            pc += 1;
                            true
                        }
                        _ => false,
                    }
                }
                Inst::Set {
                    ranges,
                    negate,
                    ci,
                    back,
                } => {
                    let at = if *back { pos.checked_sub(1) } else { Some(pos) };
                    match at.and_then(|a| t.get(a)) {
                        Some(c)
                            if !(m.one_byte
                                && !*negate
                                && ranges.iter().all(|(lo, _)| *lo > 0xFF))
                                && class_has(ranges, *c, *ci) != *negate =>
                        {
                            pos = if *back { pos - 1 } else { pos + 1 };
                            pc += 1;
                            true
                        }
                        _ => false,
                    }
                }
                Inst::Start { multi } => {
                    let ok = pos == 0 || (*multi && LINE_TERMINATORS.contains(&t[pos - 1]));
                    pc += 1;
                    ok
                }
                Inst::End { multi } => {
                    let ok = pos == t.len() || (*multi && LINE_TERMINATORS.contains(&t[pos]));
                    pc += 1;
                    ok
                }
                Inst::WordBoundary(want) => {
                    let before = pos > 0 && is_word(t[pos - 1]);
                    let after = pos < t.len() && is_word(t[pos]);
                    pc += 1;
                    (before != after) == *want
                }
                Inst::Split { prefer, other } => {
                    m.stack.push(Bt::Choice {
                        pc: offset(pc, *other),
                        pos,
                    });
                    pc = offset(pc, *prefer);
                    true
                }
                Inst::Jump(by) => {
                    pc = offset(pc, *by);
                    true
                }
                Inst::Save(slot) => {
                    m.stack.push(Bt::Cap {
                        slot: *slot,
                        old: m.caps[*slot],
                    });
                    m.caps[*slot] = pos;
                    pc += 1;
                    true
                }
                Inst::Reset { from, to } => {
                    for slot in 2 * from..2 * to + 2 {
                        if m.caps[slot] != UNSET {
                            m.stack.push(Bt::Cap {
                                slot,
                                old: m.caps[slot],
                            });
                            m.caps[slot] = UNSET;
                        }
                    }
                    pc += 1;
                    true
                }
                Inst::BackRef { groups, ci, back } => {
                    // V8 matches `\k<name>` as one back reference per group of the name, in group order; an unset
                    // group matches empty. With disjoint duplicates this is the participating group.
                    pc += 1;
                    let mut at = pos;
                    let mut ok = true;
                    let order: Box<dyn Iterator<Item = &usize>> = if *back {
                        Box::new(groups.iter().rev())
                    } else {
                        Box::new(groups.iter())
                    };
                    for g in order {
                        let (s, e) = (m.caps[2 * g], m.caps[2 * g + 1]);
                        if s == UNSET || e == UNSET {
                            continue;
                        }
                        let len = e.saturating_sub(s);
                        let from = if *back {
                            at.checked_sub(len)
                        } else {
                            Some(at).filter(|p| p + len <= t.len())
                        };
                        match from {
                            Some(f) if (0..len).all(|k| same_unit(t[s + k], t[f + k], *ci)) => {
                                at = if *back { f } else { at + len };
                            }
                            _ => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok {
                        pos = at;
                    }
                    ok
                }
                Inst::NamedRef { .. } => false,
                Inst::LookStart { negate, end } => {
                    m.looks.push(m.stack.len());
                    m.stack.push(Bt::Look {
                        negate: *negate,
                        pos,
                        cont: offset(pc, *end),
                    });
                    pc += 1;
                    true
                }
                Inst::LookEnd => {
                    let index = m.looks.pop().unwrap_or(0);
                    let (negate, start, cont) = match m.stack.get(index) {
                        Some(Bt::Look { negate, pos, cont }) => (*negate, *pos, *cont),
                        _ => return false,
                    };
                    if negate {
                        // The inner pattern matched, so the negative lookaround fails; undo what it captured.
                        while m.stack.len() > index + 1 {
                            match m.stack.pop() {
                                Some(Bt::Cap { slot, old }) => m.caps[slot] = old,
                                Some(Bt::Reg { index, old }) => m.regs[index] = old,
                                _ => {}
                            }
                        }
                        m.stack.pop();
                        false
                    } else {
                        // Lookarounds are atomic: drop the choices inside, keep the undo records.
                        let kept: Vec<Bt> = m
                            .stack
                            .drain(index + 1..)
                            .filter(|b| !matches!(b, Bt::Choice { .. }))
                            .collect();
                        m.stack.pop();
                        m.stack.extend(kept);
                        pos = start;
                        pc = cont;
                        true
                    }
                }
                Inst::RepStart(reg) => {
                    m.stack.push(Bt::Reg {
                        index: 2 * reg,
                        old: m.regs[2 * reg],
                    });
                    m.regs[2 * reg] = 0;
                    pc += 1;
                    true
                }
                Inst::RepLoop {
                    reg,
                    min,
                    max,
                    greedy,
                    exit,
                } => {
                    let count = m.regs[2 * reg];
                    if count < *min as usize {
                        pc += 1;
                    } else if max.is_some_and(|mx| count >= mx as usize) {
                        pc = offset(pc, *exit);
                    } else if *greedy {
                        m.stack.push(Bt::Choice {
                            pc: offset(pc, *exit),
                            pos,
                        });
                        pc += 1;
                    } else {
                        m.stack.push(Bt::Choice { pc: pc + 1, pos });
                        pc = offset(pc, *exit);
                    }
                    true
                }
                Inst::RepBody(reg) => {
                    m.stack.push(Bt::Reg {
                        index: 2 * reg + 1,
                        old: m.regs[2 * reg + 1],
                    });
                    m.regs[2 * reg + 1] = pos;
                    pc += 1;
                    true
                }
                Inst::RepTail { reg, min, head } => {
                    let count = m.regs[2 * reg];
                    if count >= *min as usize && pos == m.regs[2 * reg + 1] {
                        false
                    } else {
                        m.stack.push(Bt::Reg {
                            index: 2 * reg,
                            old: count,
                        });
                        m.regs[2 * reg] = count + 1;
                        pc = offset(pc, *head);
                        true
                    }
                }
            };
            if ok {
                continue;
            }
            // Backtrack to the latest choice, undoing captures and registers on the way.
            loop {
                match m.stack.pop() {
                    None => return false,
                    Some(Bt::Choice { pc: p, pos: q }) => {
                        pc = p;
                        pos = q;
                        break;
                    }
                    Some(Bt::Cap { slot, old }) => m.caps[slot] = old,
                    Some(Bt::Reg { index, old }) => m.regs[index] = old,
                    Some(Bt::Look {
                        negate,
                        pos: q,
                        cont,
                    }) => {
                        m.looks.pop();
                        if negate {
                            // The inner pattern cannot match: the negative lookaround succeeds.
                            pc = cont;
                            pos = q;
                            break;
                        }
                    }
                }
            }
        }
    }
}
