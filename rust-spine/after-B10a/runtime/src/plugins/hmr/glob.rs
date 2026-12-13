//! The picomatch subset HMR's `ignored` patterns use, with picomatch's
//! default options (`dot: false`): `/`-separated segments matched against
//! the whole relative path, `**` for zero or more segments, `*` for any run
//! inside one segment, `?` for one character, `\` escapes, and a leading `!`
//! negating the pattern. A wildcard never matches a leading `.` of a
//! segment, and `**` never crosses a segment that starts with `.`; a literal
//! `.` in the pattern (`**/.*`) matches dot entries. Braces, classes and
//! extglobs are matched literally (known difference).

/// A compiled `ignored` list: a path matches when any pattern does.
pub struct Ignored {
    patterns: Vec<(bool, Vec<String>)>,
}

impl Ignored {
    pub fn new(patterns: &[String]) -> Self {
        let patterns = patterns
            .iter()
            .map(|pattern| {
                let (negated, body) = match pattern.strip_prefix('!') {
                    Some(rest) if !rest.starts_with('(') => (true, rest),
                    _ => (false, pattern.as_str()),
                };
                let body = body.strip_prefix("./").unwrap_or(body);
                (negated, body.split('/').filter(|s| !s.is_empty()).map(str::to_owned).collect())
            })
            .collect();
        Self { patterns }
    }

    /// Whether `relative` (a `/`- or platform-separated path relative to the
    /// watch base) is ignored.
    pub fn is_match(&self, relative: &str) -> bool {
        let normalized = relative.replace('\\', "/");
        let path: Vec<&str> = normalized.split('/').filter(|s| !s.is_empty()).collect();
        self.patterns.iter().any(|(negated, segments)| {
            let matched = match_segments(segments, &path);
            matched != *negated
        })
    }
}

fn match_segments(pattern: &[String], path: &[&str]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((first, rest)) if first == "**" => {
            // Zero or more non-dot segments.
            for skip in 0..=path.len() {
                if match_segments(rest, &path[skip..]) {
                    return true;
                }
                if skip < path.len() && path[skip].starts_with('.') {
                    return false;
                }
            }
            false
        }
        Some((first, rest)) => match path.split_first() {
            Some((segment, others)) => match_segment(first, segment) && match_segments(rest, others),
            None => false,
        },
    }
}

#[derive(Debug)]
enum Token {
    Literal(char),
    Any,
    One,
}

fn tokens(pattern: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => Token::Literal(chars.next().unwrap_or('\\')),
            '*' => Token::Any,
            '?' => Token::One,
            other => Token::Literal(other),
        });
    }
    out
}

fn match_segment(pattern: &str, segment: &str) -> bool {
    let tokens = tokens(pattern);
    let chars: Vec<char> = segment.chars().collect();
    // `dot: false`: a wildcard in the first position never matches a leading dot.
    if chars.first() == Some(&'.') && !matches!(tokens.first(), Some(Token::Literal('.'))) {
        return false;
    }
    fn go(tokens: &[Token], chars: &[char]) -> bool {
        match tokens.split_first() {
            None => chars.is_empty(),
            Some((Token::Literal(c), rest)) => chars.first() == Some(c) && go(rest, &chars[1..]),
            Some((Token::One, rest)) => !chars.is_empty() && go(rest, &chars[1..]),
            Some((Token::Any, rest)) => (0..=chars.len()).any(|skip| go(rest, &chars[skip..])),
        }
    }
    go(&tokens, &chars)
}
