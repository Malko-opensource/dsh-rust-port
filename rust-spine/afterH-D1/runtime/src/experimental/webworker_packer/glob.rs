//! The picomatch subset the packer's tables and npm `files` lists use, with
//! `{ dot: true }`: `/`-separated segments, `**` for zero or more segments
//! (so `a/**` also matches `a`), `*` for any run inside one segment (empty
//! included), `?` for one UTF-16 code unit (so one `?` does not match an
//! astral character, as picomatch's non-Unicode regex), character classes
//! `[...]` (`^` negates; picomatch keeps `!` as a member), brace alternatives `{a,b}` and `\` escapes. Each glob
//! compiles to one linear-time regex; the literal glob text also matches
//! itself, and wildcards never match `.`/`..` segments. Extglobs compile as
//! picomatch does: `@(…)`, `?(…)`, `+(…)` and `*(…)` (risky repetitions match
//! their text literally, as picomatch's ReDoS guard), and `!(…)` after a literal
//! prefix (its lookahead checked at that fixed offset). Nested or unclosed extglobs,
//! and a negation after a wildcard are refused by [`GlobSet::try_new`]. Brace
//! ranges become picomatch's character class (`{1..3}` is `[1-3]`).

use regex::Regex;

/// A compiled list of globs; a path matches when any glob does.
#[derive(Clone, Debug)]
pub struct GlobSet {
    patterns: Vec<(String, Compiled)>,
}

/// Rewrite text so each UTF-16 code unit is one `char`: astral characters
/// become two private-use stand-ins for their surrogates.
fn utf16_units(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if (c as u32) < 0x10000 {
            out.push(c);
        } else {
            let mut units = [0u16; 2];
            for unit in c.encode_utf16(&mut units).iter() {
                out.push(char::from_u32(0xF0000 + u32::from(*unit)).expect("plane 15"));
            }
        }
    }
    out
}

fn literal(c: char, out: &mut String) {
    out.push_str(&regex::escape(&utf16_units(c.encode_utf8(&mut [0; 4]))));
}

/// Compilation state shared across segments.
struct Ctx {
    /// The literal text matched so far, while nothing magic has been seen.
    prefix: Option<String>,
    /// The negated extglob's lookahead, applied after `prefix`.
    negation: Option<String>,
}

impl Ctx {
    fn magic(&mut self) {
        self.prefix = None;
    }
    fn literal(&mut self, c: char, out: &mut String) {
        if let Some(prefix) = &mut self.prefix {
            prefix.push(c);
        }
        literal(c, out);
    }
}

/// The index of the `)` closing the `(` at `open`, skipping escapes and bracket classes.
fn find_close(chars: &[char], open: usize) -> Option<usize> {
    let (mut depth, mut bracket, mut i) = (0usize, false, open);
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 1,
            '[' if !bracket => bracket = true,
            ']' if bracket => bracket = false,
            '(' if !bracket => depth += 1,
            ')' if !bracket => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// picomatch's `splitTopLevel`: `|` outside brackets and parentheses.
fn split_branches(body: &[char]) -> Vec<&[char]> {
    let (mut parts, mut from, mut paren, mut bracket, mut i) = (Vec::new(), 0, 0usize, 0usize, 0);
    while i < body.len() {
        match body[i] {
            '\\' => i += 1,
            '[' => bracket += 1,
            ']' if bracket > 0 => bracket -= 1,
            '(' if bracket == 0 => paren += 1,
            ')' if bracket == 0 && paren > 0 => paren -= 1,
            '|' if bracket == 0 && paren == 0 => {
                parts.push(&body[from..i]);
                from = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    parts.push(&body[from..]);
    parts
}

fn is_extglob_open(chars: &[char], i: usize) -> bool {
    matches!(chars.get(i), Some('@' | '!' | '+' | '*' | '?')) && chars.get(i + 1) == Some(&'(')
}

/// An unescaped `(` outside brackets: a nested group, which is refused in both bare
/// groups and extglob bodies (an escaped `\(` is a literal in both).
fn has_group(chars: &[char]) -> bool {
    let (mut bracket, mut i) = (false, 0);
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 1,
            '[' if !bracket => bracket = true,
            ']' if bracket => bracket = false,
            '(' if !bracket => return true,
            _ => {}
        }
        i += 1;
    }
    false
}

/// An extglob opener outside brackets (`@([@(])` is a character class, not a nesting).
fn has_extglob(chars: &[char]) -> bool {
    let (mut bracket, mut i) = (false, 0);
    while i < chars.len() {
        match chars[i] {
            '\\' => {
                i += 2;
                continue;
            }
            '[' if !bracket => bracket = true,
            ']' if bracket => bracket = false,
            _ if !bracket && is_extglob_open(chars, i) => return true,
            _ => {}
        }
        i += 1;
    }
    false
}

/// `normalizeSimpleBranch` for branches without nested extglobs: the unescaped
/// text of a branch with no glob syntax.
fn simple_branch(branch: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = branch.trim().chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.extend(chars.next()),
            '?' | '*' | '+' | '@' | '!' | '(' | ')' | '[' | ']' | '{' | '}' => return None,
            c => out.push(c),
        }
    }
    Some(out)
}

/// `analyzeRepeatedExtglob(...).risky` for `+(...)`/`*(...)` without nested extglobs.
fn risky(branches: &[&[char]]) -> bool {
    let texts: Vec<String> = branches.iter().map(|b| b.iter().collect()).collect();
    if texts.len() < 2 {
        return false;
    }
    if texts.iter().any(|t| {
        let t = t.trim();
        t.is_empty() || t.chars().all(|c| c == '*' || c == '?')
    }) {
        return true;
    }
    let values: Vec<String> = texts
        .iter()
        .filter_map(|t| simple_branch(t))
        .filter(|v| !v.is_empty())
        .collect();
    for (i, a) in values.iter().enumerate() {
        for b in &values[i + 1..] {
            let first = a.chars().next().expect("non-empty");
            if a.chars().all(|c| c == first)
                && b.chars().all(|c| c == first)
                && (a == b || a.starts_with(b.as_str()) || b.starts_with(a.as_str()))
            {
                return true;
            }
        }
    }
    false
}

/// Translate one segment's glob syntax (no `/` handling) into regex syntax.
/// `tail` is the pattern text after this segment (for the negation rules).
fn segment(chars: &[char], tail: &str, out: &mut String, ctx: &mut Ctx) -> Result<(), String> {
    let mut i = 0;
    while i < chars.len() {
        if is_extglob_open(chars, i) {
            if chars.get(i + 2) == Some(&'?') {
                return Err("extglob starting with `?`".into());
            }
            let close = find_close(chars, i + 1).ok_or("unclosed extglob")?;
            let body = &chars[i + 2..close];
            if has_extglob(body) {
                return Err("nested extglob".into());
            }
            if has_group(body) {
                return Err("nested group".into());
            }
            let branches = split_branches(body);
            let kind = chars[i];
            let open_ctx_prefix = ctx.prefix.clone();
            ctx.magic();
            let mut alternatives = String::new();
            for (k, branch) in branches.iter().enumerate() {
                if k > 0 {
                    alternatives.push('|');
                }
                segment(branch, "", &mut alternatives, ctx)?;
            }
            match kind {
                '@' => out.push_str(&format!("(?:{alternatives})")),
                '?' => out.push_str(&format!("(?:{alternatives})?")),
                '+' | '*' if risky(&branches) => {
                    // picomatch emits the extglob text literally (ReDoS guard).
                    for &c in &chars[i..=close] {
                        literal(c, out);
                    }
                }
                '+' => out.push_str(&format!("(?:{alternatives})+")),
                '*' => out.push_str(&format!("(?:{alternatives})*")),
                _ => {
                    // `!(...)`: `(?:(?!(?:alts)…)[^/]*?)`. The lookahead is evaluated at a
                    // fixed offset, so only a literal, non-empty prefix is supported.
                    let Some(prefix) = open_ctx_prefix.filter(|p| !p.is_empty()) else {
                        return Err("negated extglob after a wildcard or at the start".into());
                    };
                    if ctx.negation.is_some() {
                        return Err("more than one negated extglob".into());
                    }
                    let remaining: String = chars[close + 1..].iter().collect::<String>() + tail;
                    let inner: String = body.iter().collect();
                    let suffix = remaining
                        .strip_prefix('.')
                        .filter(|rest| !rest.is_empty() && !rest.contains(['\\', '/', '.']));
                    let lookahead = if remaining.chars().all(|c| c == ')') {
                        format!("^(?:{alternatives})$")
                    } else if inner.contains('*') && suffix.is_some() {
                        format!(
                            "^(?:{alternatives}){}",
                            regex::escape(&utf16_units(&remaining))
                        )
                    } else {
                        format!("^(?:{alternatives})")
                    };
                    ctx.negation = Some(format!("{}\u{0}{lookahead}", utf16_units(&prefix)));
                    out.push_str("[^/]*?");
                }
            }
            i = close + 1;
            if is_extglob_open(chars, i) {
                return Err("extglob directly after an extglob".into());
            }
            // picomatch keeps `+` and `?` after `@(…)` as regex quantifiers, as after a
            // bare group; after the other extglobs the result differs, so it is refused.
            if let Some(&quantifier @ ('+' | '?')) = chars.get(i) {
                if kind != '@' {
                    return Err("quantifier after an extglob".into());
                }
                out.push(quantifier);
                i += 1;
            }
            continue;
        }
        match chars[i] {
            '\\' if i + 1 < chars.len() => {
                ctx.literal(chars[i + 1], out);
                i += 2;
                continue;
            }
            '(' => {
                // picomatch keeps a bare group as a regex group: `(a|b).js` matches `a.js`.
                // Unbalanced and nested groups are refused instead of approximated.
                let close = find_close(chars, i).ok_or("unbalanced parenthesis")?;
                let body = &chars[i + 1..close];
                if has_extglob(body) || has_group(body) {
                    return Err("nested group".into());
                }
                if is_extglob_open(chars, close + 1) {
                    return Err("extglob directly after a group".into());
                }
                ctx.magic();
                out.push_str("(?:");
                for (k, branch) in split_branches(body).iter().enumerate() {
                    if k > 0 {
                        out.push('|');
                    }
                    segment(branch, "", out, ctx)?;
                }
                out.push(')');
                i = close + 1;
                // picomatch keeps `+` and `?` after a group as regex quantifiers.
                if let Some(&quantifier @ ('+' | '?')) = chars.get(i) {
                    out.push(quantifier);
                    i += 1;
                }
                continue;
            }
            '*' => {
                ctx.magic();
                out.push_str("[^/]*");
            }
            '?' => {
                ctx.magic();
                out.push_str("[^/]");
            }
            '[' => {
                // picomatch: `^` negates; `!` is an ordinary member; the
                // bracket text itself also matches literally.
                let mut j = i + 1;
                let negated = chars.get(j) == Some(&'^');
                if negated {
                    j += 1;
                }
                let start = j;
                if chars.get(j) == Some(&']') {
                    j += 1;
                }
                while j < chars.len() && chars[j] != ']' {
                    j += 1;
                }
                if j >= chars.len() {
                    ctx.literal('[', out);
                } else {
                    ctx.magic();
                    out.push_str("(?:");
                    for &c in &chars[i..=j] {
                        literal(c, out);
                    }
                    out.push_str("|[");
                    if negated {
                        out.push('^');
                    }
                    for &c in &chars[start..j] {
                        if matches!(c, '\\' | '[' | ']' | '&' | '~' | '^') {
                            out.push('\\');
                        }
                        out.push(c);
                    }
                    out.push_str("])");
                    i = j + 1;
                    continue;
                }
            }
            '{' => {
                let mut depth = 0;
                let mut commas = Vec::new();
                let mut end = None;
                for (j, &c) in chars.iter().enumerate().skip(i) {
                    match c {
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth == 0 {
                                end = Some(j);
                                break;
                            }
                        }
                        ',' if depth == 1 => commas.push(j),
                        _ => {}
                    }
                }
                if let Some(class) = end
                    .filter(|_| commas.is_empty())
                    .and_then(|end| range_class(&chars[i + 1..end]))
                {
                    ctx.magic();
                    out.push_str(&class);
                    i = end.expect("closed brace") + 1;
                    continue;
                }
                if let (Some(end), false) = (end, commas.is_empty()) {
                    ctx.magic();
                    out.push_str("(?:");
                    let mut from = i + 1;
                    for (k, &to) in commas.iter().chain(std::iter::once(&end)).enumerate() {
                        if k > 0 {
                            out.push('|');
                        }
                        segment(&chars[from..to], "", out, ctx)?;
                        from = to + 1;
                    }
                    out.push(')');
                    i = end + 1;
                    continue;
                }
                ctx.literal('{', out);
            }
            c => ctx.literal(c, out),
        }
        i += 1;
    }
    Ok(())
}

/// picomatch's brace range `{a..b}` without `expandRange`: the sorted bounds joined
/// into one character class (`{1..3}` is `[1-3]`, `{1..10..2}` is `[1-10-2]`).
/// `None` when the body is not a plain range or the class would not be a valid
/// regex class (picomatch then matches the text literally, as this port's
/// fallback brace handling does).
fn range_class(body: &[char]) -> Option<String> {
    let text: String = body.iter().collect();
    if !text.contains("..") {
        return None;
    }
    let mut args: Vec<&str> = text.split("..").filter(|arg| !arg.is_empty()).collect();
    if args.is_empty()
        || args
            .iter()
            .any(|arg| arg.contains(['\\', '[', ']', '{', '}', '(', ')', '*', '?', '/', '.']))
    {
        return None;
    }
    args.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    let inner = args.join("-");
    if inner.contains("--") || inner.contains("&&") || inner.contains("~~") || inner.contains('^') {
        return None;
    }
    let class = format!("[{}]", utf16_units(&inner));
    Regex::new(&class).ok().map(|_| class)
}

/// A compiled glob: the path regex and, for `!(...)`, the literal prefix and the
/// lookahead the rest of the path must not match.
#[derive(Clone, Debug)]
struct Compiled {
    regex: Regex,
    negation: Option<(String, Regex)>,
}

fn compile(pattern: &str) -> Result<Compiled, String> {
    let segments: Vec<&str> = pattern.split('/').collect();
    let count = segments.len();
    let mut out = String::from("^");
    let mut after_globstar = false;
    let mut ctx = Ctx {
        prefix: Some(String::new()),
        negation: None,
    };
    let mut consumed = 0;
    for (index, part) in segments.iter().enumerate() {
        consumed += part.len() + usize::from(index > 0);
        let last = index + 1 == count;
        if *part == "**" {
            ctx.magic();
            out.push_str(match (index == 0, last) {
                (true, true) => ".*",
                (true, false) => "(?:.*/)?",
                (false, true) => "(?:/.*)?",
                (false, false) => "(?:/.*)?/",
            });
            after_globstar = !last;
            continue;
        }
        if index > 0 && !after_globstar {
            if let Some(prefix) = &mut ctx.prefix {
                prefix.push('/');
            }
            out.push('/');
        }
        after_globstar = false;
        let tail = &pattern[consumed.min(pattern.len())..];
        segment(&part.chars().collect::<Vec<_>>(), tail, &mut out, &mut ctx)?;
    }
    out.push('$');
    let regex = Regex::new(&out).unwrap_or_else(|_| {
        Regex::new(&format!("^{}$", regex::escape(&utf16_units(pattern)))).expect("escaped literal")
    });
    let negation = match ctx.negation {
        Some(text) => {
            let (prefix, lookahead) = text.split_once('\u{0}').expect("prefix marker");
            Some((
                prefix.to_owned(),
                Regex::new(lookahead).map_err(|error| error.to_string())?,
            ))
        }
        None => None,
    };
    Ok(Compiled { regex, negation })
}

impl GlobSet {
    /// Compile globs, refusing constructs this port cannot match as picomatch does.
    ///
    /// # Errors
    /// The first refused pattern.
    pub fn try_new<S: AsRef<str>>(patterns: &[S]) -> Result<Self, String> {
        let patterns = patterns
            .iter()
            .map(|p| {
                compile(p.as_ref())
                    .map(|compiled| (p.as_ref().to_owned(), compiled))
                    .map_err(|construct| {
                        format!(
                            "webworker packer: unsupported glob {construct} in {:?}",
                            p.as_ref()
                        )
                    })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { patterns })
    }

    /// Compile globs known to be in the subset (the packer's own tables).
    pub fn new<S: AsRef<str>>(patterns: &[S]) -> Self {
        Self::try_new(patterns).expect("table globs are in the supported subset")
    }

    /// picomatch tests the literal glob first; wildcards never match `.` or `..` segments.
    pub fn is_match(&self, path: &str) -> bool {
        let dots = path.split('/').any(|s| s == "." || s == "..");
        let units = utf16_units(path);
        self.patterns.iter().any(|(glob, compiled)| {
            glob == path
                || (!dots
                    && compiled.regex.is_match(&units)
                    && compiled
                        .negation
                        .as_ref()
                        .is_none_or(|(prefix, lookahead)| {
                            units
                                .get(prefix.len()..)
                                .is_some_and(|rest| !lookahead.is_match(rest))
                        }))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experimental::webworker_packer::rules::{EXCLUDE, PAGE_ASSETS};

    // `extglob_cases.json`: [glob, path, matched] recorded from picomatch 4.0.7 with
    // { dot: true } in the checks copy.
    #[test]
    fn matches_extglobs_like_picomatch() {
        let cases: Vec<(String, String, bool)> =
            serde_json::from_str(include_str!("extglob_cases.json")).unwrap();
        assert_eq!(cases.len(), 46, "fixture coverage");
        let mismatches: Vec<String> = cases
            .iter()
            .filter(|(glob, path, expected)| {
                GlobSet::try_new(&[glob]).unwrap().is_match(path) != *expected
            })
            .map(|(glob, path, expected)| format!("{glob} {path} expected {expected}"))
            .collect();
        assert!(mismatches.is_empty(), "{mismatches:#?}");
        for refused in ["lib/@(a|+(b))", "lib/@(a", "*/!(a)", "!(a)", "lib/!(a)!(b)"] {
            assert!(GlobSet::try_new(&[refused]).is_err(), "{refused}");
        }
        // Bare groups, recorded from picomatch (probes/pm-group.cjs).
        let paths = [
            "a.js", "b.js", "c.js", "ab.js", "(a|b).js", "xa", "xb", "x(a|b)", "a", "b", "a|b",
            "(a", "a)b", "lib/a.js", ".js", "(a)", "x", "(a|b",
        ];
        for (glob, expected) in [
            ("(a|b).js", "a.js b.js (a|b).js"),
            ("x(a|b)", "xa xb x(a|b)"),
            ("(a)", "a (a)"),
            ("a|b", "a|b"),
            ("a)b", "a)b"),
            ("lib/(a|b).js", "lib/a.js"),
            ("(a|*).js", "a.js b.js c.js ab.js (a|b).js .js"),
            ("(*).js", "a.js b.js c.js ab.js (a|b).js .js"),
            ("(a|b)*", "a.js b.js ab.js a b a|b a)b"),
            ("(a|)x", "x"),
            ("(|a).js", "a.js .js"),
        ] {
            let set = GlobSet::try_new(&[glob]).unwrap();
            let matched: Vec<&str> = paths.iter().copied().filter(|p| set.is_match(p)).collect();
            assert_eq!(matched.join(" "), expected, "{glob}");
        }
        for refused in [
            "(a|b",
            "((a|b)).js",
            "@((a|b)).js",
            "(a|b)+(c)",
            "?(a|b)+",
            "*(a|b)+",
            "+(a|b)?x",
            "@(a)+(b)",
        ] {
            assert!(GlobSet::try_new(&[refused]).is_err(), "{refused}");
        }
        // Quantifiers after `@(…)` and brackets inside groups (probes/pm-group3.cjs).
        let paths = [
            "a", "b", "ab", "aab", "x", "ax", "bx", "abx", "@", "(", "@x", "a+", "a?x", "a.js",
            "ab.js", ".js", "[", "b@",
        ];
        for (glob, expected) in [
            ("@(a|b)+", "a b ab aab"),
            ("@(a|b)?x", "x ax bx"),
            ("@([@(])", "@ ("),
            ("@([@(])x", "@x"),
            ("([@(])", "@ ("),
            ("@(a|[(])", "a ("),
            ("(a|b)+?", "ab aab ax bx abx a+ b@"),
            ("@(a|b)+.js", "a.js ab.js"),
        ] {
            let set = GlobSet::try_new(&[glob]).unwrap();
            let matched: Vec<&str> = paths.iter().copied().filter(|p| set.is_match(p)).collect();
            assert_eq!(matched.join(" "), expected, "{glob}");
        }
        // Quantified groups and escaped parentheses (probes/pm-group2.cjs).
        let paths = [
            "a",
            "b",
            "ab",
            "aab",
            "ba",
            "a.js",
            "b.js",
            "ab.js",
            "(a|b)+",
            "a+",
            "a(.js",
            "b.js",
            r"a\(.js",
            "x.js",
            "abx",
            "(a|b)?.js",
            "ax.js",
            "a.js.js",
        ];
        for (glob, expected) in [
            ("(a|b)+", "a b ab aab ba (a|b)+"),
            ("(a|b)+.js", "a.js b.js ab.js b.js"),
            (
                "(a|b)*.js",
                r"a.js b.js ab.js a(.js b.js a\(.js ax.js a.js.js",
            ),
            ("(a|b)?.js", "a.js b.js b.js (a|b)?.js"),
            (r"(a\(|b).js", "b.js a(.js b.js"),
            (r"@(a\(|b).js", "b.js a(.js b.js"),
            (r"(a\)|b).js", "b.js b.js"),
        ] {
            let set = GlobSet::try_new(&[glob]).unwrap();
            let matched: Vec<&str> = paths.iter().copied().filter(|p| set.is_match(p)).collect();
            assert_eq!(matched.join(" "), expected, "{glob}");
        }

        // Brace ranges, recorded from picomatch's makeRe and matcher.
        let paths = [
            "lib/1.js",
            "lib/2.js",
            "lib/3.js",
            "lib/4.js",
            "lib/10.js",
            "lib/b.js",
            "lib/{1..3}.js",
            "lib/01.js",
            "lib/-1.js",
            "lib/0.js",
            "lib/5.js",
        ];
        for (glob, expected) in [
            ("lib/{1..3}.js", "lib/1.js lib/2.js lib/3.js lib/{1..3}.js"),
            ("lib/{a..c}.js", "lib/b.js"),
            ("lib/{1..10..2}.js", "lib/1.js lib/2.js lib/0.js"),
            ("lib/{01..3}.js", "lib/1.js lib/2.js lib/3.js lib/0.js"),
            ("lib/{3..1}.js", "lib/1.js lib/2.js lib/3.js"),
            ("lib/{-1..1}.js", "lib/1.js"),
        ] {
            let set = GlobSet::try_new(&[glob]).unwrap();
            let matched: Vec<&str> = paths.iter().copied().filter(|p| set.is_match(p)).collect();
            assert_eq!(matched.join(" "), expected, "{glob}");
        }
    }

    // Expectations recorded from picomatch 4 with { dot: true } in the checks copy.
    #[test]
    fn matches_like_picomatch() {
        for table in [
            EXCLUDE,
            PAGE_ASSETS,
            crate::experimental::webworker_packer::rules::EXCLUDE_WORKSPACE,
        ] {
            assert!(GlobSet::try_new(table).is_ok(), "tables stay in the subset");
        }
        let excluded = GlobSet::new(EXCLUDE);
        for (path, expected) in [
            ("tests", true),
            ("tests/a", true),
            ("a/tests/b", false),
            (".map", true),
            ("a/.b.map", true),
            ("x.map", true),
            ("a/b/c.d.ts", true),
            ("a.d.ts", true),
        ] {
            assert_eq!(excluded.is_match(path), expected, "{path}");
        }
        let page = GlobSet::new(PAGE_ASSETS);
        for (path, expected) in [
            ("node_modules/a/lib/client.js", true),
            ("node_modules/@s/a/lib/client.x.js", true),
            ("node_modules/@s/lib/client.js", true),
            ("node_modules/a/lib/client..js", true),
            ("node_modules/.a/lib/client.js", true),
            ("node_modules/a/lib/client.a/b.js", false),
            ("node_modules/@s/lib/client.x.js", true),
        ] {
            assert_eq!(page.is_match(path), expected, "{path}");
        }
        // Recorded from picomatch 4.0.7 { dot: true } in the checks copy.
        for (pattern, path, expected) in [
            ("lib/*.{js,json}", "lib/a.js", true),
            ("lib/*.{js,json}", "lib/a.json", true),
            ("lib/*.{js,json}", "lib/a.ts", false),
            ("lib/*.{js,json}", "lib/b/a.js", false),
            ("?", "\u{1F600}", false),
            ("?", "a", true),
            ("?", "ab", false),
            ("?", "/", false),
            ("??", "\u{1F600}", true),
            ("??", "ab", true),
            ("a?c", "abc", true),
            ("a?c", "a\u{1F600}c", false),
            ("a?c", "a/c", false),
            ("[abc].js", "a.js", true),
            ("[abc].js", "d.js", false),
            ("[abc].js", "[abc].js", true),
            ("[!a].js", "a.js", true),
            ("[!a].js", "b.js", false),
            ("[!a].js", "!.js", true),
            ("[^a].js", "a.js", false),
            ("[^a].js", "b.js", true),
            ("x[!a]", "xb", false),
            ("src/**/*.ts", "src/a.ts", true),
            ("src/**/*.ts", "src/x/y/a.ts", true),
            ("src/**/*.ts", "src/a.js", false),
            ("src/**/*.ts", "srca.ts", false),
            ("**/*.map", "a.map", true),
            ("**/*.map", "x/y.map", true),
            ("**/*.map", ".map", true),
            ("dist/**", "dist", true),
            ("dist/**", "dist/a", true),
            ("dist/**", "dist/.x/y", true),
            ("dist/**", "distx", false),
            ("{lib,dist}/**", "lib/a", true),
            ("{lib,dist}/**", "dist", true),
            ("{lib,dist}/**", "src/a", false),
            ("{a,b}", "{a,b}", true),
            ("a{b}c", "abc", false),
            ("a{b}c", "a{b}c", true),
            ("*.d.ts", "a.d.ts", true),
            ("*.d.ts", ".d.ts", true),
            ("*.d.ts", "x/a.d.ts", false),
            ("a\\*b", "a*b", true),
            ("a\\*b", "axb", false),
            ("README*", "README.md", true),
            ("README*", "readme", false),
            ("[a-c]x", "bx", true),
            ("[a-c]x", "dx", false),
            ("*", ".", false),
            ("*", "..", false),
            ("*", ".x", true),
            ("a/*/b", "a/./b", false),
            ("a/*/b", "a/x/b", true),
        ] {
            assert_eq!(
                GlobSet::new(&[pattern]).is_match(path),
                expected,
                "{pattern} {path}"
            );
        }
        let lib = GlobSet::new(&["lib", "lib/**"]);
        for (path, expected) in [
            ("lib", true),
            ("lib/a", true),
            ("lib/.x/y", true),
            ("libx", false),
        ] {
            assert_eq!(lib.is_match(path), expected, "{path}");
        }
    }
}
