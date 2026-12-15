//! JavaScript regular-expression classes the forge readers rely on, spelled for the `regex`
//! crate: ASCII `\w`, `\d`, `\b`, and the ECMAScript `\s` set. Self-contained.

/// ECMAScript `\s` (WhiteSpace and LineTerminator), as a class body.
pub const JS_SPACE: &str = r"\t\n\x0B\x0C\r \u{a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}";

/// Whether `c` is in ECMAScript `\s`.
pub fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// `String.prototype.trim`.
pub fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

/// Whether `c` is in ASCII `\w`.
pub fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Rewrite a JavaScript pattern (no flags) for the `regex` crate: `\d`, `\w`, `\s`, `\b` and
/// their negations take their ECMAScript (ASCII) meaning, and identity escapes of punctuation
/// such as `\/` become the plain character. Lookaround and backreferences are refused.
pub fn translate(pattern: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = pattern.chars().peekable();
    let mut in_class = false;
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let Some(next) = chars.next() else {
                    return Err("\\ at end of pattern".into());
                };
                let class = match next {
                    'd' => Some("0-9"),
                    'w' => Some("0-9A-Za-z_"),
                    's' => Some(JS_SPACE),
                    _ => None,
                };
                if let Some(body) = class {
                    if in_class {
                        out.push_str(body);
                    } else {
                        out.push('[');
                        out.push_str(body);
                        out.push(']');
                    }
                    continue;
                }
                match next {
                    'D' | 'W' | 'S' if in_class => {
                        return Err("negated class inside a class".into())
                    }
                    'D' => out.push_str("[^0-9]"),
                    'W' => out.push_str("[^0-9A-Za-z_]"),
                    'S' => {
                        out.push_str("[^");
                        out.push_str(JS_SPACE);
                        out.push(']');
                    }
                    'b' if !in_class => out.push_str(r"(?-u:\b)"),
                    'B' if !in_class => out.push_str(r"(?-u:\B)"),
                    '1'..='9' => return Err("backreferences are not supported".into()),
                    'n' | 'r' | 't' | 'f' | 'v' | 'x' | 'u' | '0' => {
                        out.push('\\');
                        out.push(next);
                    }
                    c if c.is_ascii_punctuation() => {
                        out.push('\\');
                        out.push(c);
                    }
                    c => out.push(c),
                }
            }
            '[' if !in_class => {
                in_class = true;
                out.push('[');
                if chars.peek() == Some(&'^') {
                    out.push(chars.next().expect("peeked"));
                }
                if chars.peek() == Some(&']') {
                    // `[]` matches nothing and `[^]` anything in JavaScript.
                    chars.next();
                    in_class = false;
                    if out.ends_with("[^") {
                        out.truncate(out.len() - 2);
                        out.push_str(r"[\s\S]");
                    } else {
                        out.truncate(out.len() - 1);
                        out.push_str(r"[^\s\S]");
                    }
                }
            }
            ']' if in_class => {
                in_class = false;
                out.push(']');
            }
            '[' if in_class => out.push_str(r"\["),
            '(' if !in_class && chars.peek() == Some(&'?') => {
                out.push('(');
                out.push(chars.next().expect("peeked"));
                match chars.peek() {
                    Some('=') | Some('!') | Some('<') => {
                        return Err("lookaround and named groups are not supported".into())
                    }
                    _ => {}
                }
            }
            '.' if !in_class => out.push_str(r"[^\n\r\u{2028}\u{2029}]"),
            c => out.push(c),
        }
    }
    if in_class {
        return Err("unterminated character class".into());
    }
    regex::Regex::new(&out).map_err(|e| e.to_string())?;
    Ok(out)
}
