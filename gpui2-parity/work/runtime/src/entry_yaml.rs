//! Include's YAML core output. Scalar classification comes from the pinned YAML schema.
use crate::dump_contracts::YAML_TYPED;
use regex::Regex;
use serde_json::{Map, Number, Value};
use std::sync::LazyLock;

static QUOTE_PLAIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r##"^[\n\t ,\[\]{}#&*!|>'"%@\x60]|^[?-]$|^[?-][ \t]|[\n:][ \t]|[ \t]\n|[\n\t ]#|[\n\t :]$"##
).expect("YAML plain indicators")
});

fn width(text: &str) -> usize {
    text.encode_utf16().count()
}

fn fold_lines(text: &str, indent: usize, initial: Option<usize>) -> (String, bool) {
    let step = 21.max(81_usize.saturating_sub(indent));
    if width(text) <= step {
        return (text.into(), false);
    }
    let mut result = String::new();
    let mut start = 0;
    let mut overflow = false;
    let mut split = None;
    let mut end = 80_usize.saturating_sub(initial.unwrap_or(indent));
    let pad = " ".repeat(indent);
    if initial.is_some_and(|i| i > 60) {
        result.push('\n');
        result.push_str(&pad);
        end = 80_usize.saturating_sub(indent);
    }
    let mut pos = 0;
    let mut previous = None;
    let mut chars = text.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '\n' {
            end = pos + indent + step;
            split = None;
        } else {
            let word = |c: char| !matches!(c, ' ' | '\n' | '\t');
            if ch == ' '
                && previous.is_some_and(word)
                && chars.peek().is_some_and(|(_, c)| word(*c))
            {
                split = Some((index, pos));
            }
            if pos >= end {
                if let Some((at, units)) = split.take() {
                    result.push_str(&text[start..at]);
                    result.push('\n');
                    result.push_str(&pad);
                    start = at + 1;
                    end = units + step;
                } else {
                    overflow = true;
                }
            }
        }
        previous = Some(ch);
        pos += ch.len_utf16();
    }
    result.push_str(&text[start..]);
    (result, overflow)
}

fn fold(text: &str, indent: usize, initial: Option<usize>) -> String {
    fold_lines(text, indent, initial).0
}

fn double_quote(text: &str) -> String {
    let mut result = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\0' => result.push_str("\\0"),
            '\u{7}' => result.push_str("\\a"),
            '\u{8}' => result.push_str("\\b"),
            '\t' => result.push_str("\\t"),
            '\n' => result.push_str("\\n"),
            '\u{b}' => result.push_str("\\v"),
            '\u{c}' => result.push_str("\\f"),
            '\r' => result.push_str("\\r"),
            '\u{1b}' => result.push_str("\\e"),
            c if c.is_control() => result.push_str(&format!("\\x{:02x}", c as u32)),
            c => result.push(c),
        }
    }
    result.push('"');
    result
}

fn block(text: &str, indent: usize) -> String {
    let tail = text.trim_end_matches(['\n', '\t', ' ']).len();
    let chomp = match text[tail..].find('\n') {
        None => "-",
        Some(i) if tail > 0 && tail + i + 1 == text.len() => "",
        _ => "+",
    };
    let indicator = if text
        .chars()
        .take_while(|c| matches!(c, ' ' | '\n'))
        .any(|c| c == ' ')
    {
        "2"
    } else {
        ""
    };
    let content = text.strip_suffix('\n').unwrap_or(text);
    let pad = " ".repeat(indent);
    let body = |folded: bool| {
        let mut result = String::new();
        let mut had_content = false;
        for (i, line) in content.split('\n').enumerate() {
            if i > 0 {
                result.push('\n');
                if !line.is_empty() {
                    if folded && had_content {
                        result.push('\n');
                    }
                    result.push_str(&pad);
                }
            }
            if !line.is_empty() {
                had_content = true;
            }
            result.push_str(line);
        }
        result
    };
    let has_long_line = content.lines().any(|line| width(line) + indent > 80);
    if has_long_line && !content.lines().any(|s| s.starts_with([' ', '\t'])) {
        let (wrapped, overflow) = fold_lines(&body(true), indent, Some(indent));
        if !overflow {
            return format!(">{indicator}{chomp}\n{pad}{wrapped}");
        }
    }
    let result = format!("|{indicator}{chomp}\n{pad}{}", body(false));
    result
}

fn string(text: &str, indent: usize, initial: Option<usize>, key: bool, tagged: bool) -> String {
    if text
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
        || (key && text.contains('\n'))
    {
        return double_quote(text);
    }
    if !key && text.contains('\n') {
        if text
            .rsplit_once('\n')
            .is_some_and(|(_, s)| !s.is_empty() && s.trim_matches([' ', '\t']).is_empty())
        {
            return double_quote(text);
        }
        return block(text, indent);
    }
    let marker = key && indent == 2 && ["%", "---", "..."].iter().any(|p| text.starts_with(p));
    let quote = text.is_empty()
        || marker
        || QUOTE_PLAIN.is_match(text)
        || (!tagged && YAML_TYPED.is_match(text));
    let result = if quote && text.contains('\'') && !text.contains('"') {
        double_quote(text)
    } else if quote {
        format!("'{}'", text.replace('\'', "''"))
    } else {
        text.into()
    };
    if key {
        result
    } else {
        fold(&result, indent, initial)
    }
}

fn array_index(key: &str) -> Option<u32> {
    key.parse::<u32>()
        .ok()
        .filter(|n| *n != u32::MAX && n.to_string() == key)
}
pub(crate) fn ordered_fields(map: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let mut fields: Vec<_> = map.iter().collect();
    fields.sort_by_key(|(k, _)| array_index(k).unwrap_or(u32::MAX));
    fields
}

// JSON.stringify and the YAML core numeric serializer both use ECMAScript Number formatting.
fn number(n: &Number) -> String {
    crate::scalar_ops::number_text(n.as_f64().unwrap_or_default())
}

pub(crate) fn snapshot(value: &Value) -> String {
    match value {
        Value::Object(map) => format!(
            "{{{}}}",
            ordered_fields(map)
                .into_iter()
                .map(|(k, v)| format!("{}:{}", Value::from(k.as_str()), snapshot(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        Value::Array(a) => format!("[{}]", a.iter().map(snapshot).collect::<Vec<_>>().join(",")),
        Value::Number(n) => number(n),
        value => value.to_string(),
    }
}

fn render(value: &Value, indent: usize, initial: Option<usize>, singleton_tag: bool) -> String {
    let is_expression = |m: &Map<String, Value>| {
        (!singleton_tag || m.len() == 1) && m.get("__jsExpr").is_some_and(Value::is_string)
    };
    let pad = " ".repeat(indent);
    let separator = format!("\n{pad}");
    match value {
        Value::String(s) => string(s, indent, initial, false, false),
        Value::Number(n) => number(n),
        Value::Array(a) if !a.is_empty() => a
            .iter()
            .map(|v| format!("- {}", render(v, indent + 2, None, singleton_tag)))
            .collect::<Vec<_>>()
            .join(&separator),
        Value::Object(o) if is_expression(o) => {
            let expr = o["__jsExpr"].as_str().expect("expression string");
            format!(
                "!!js {}",
                string(expr, indent, Some(initial.unwrap_or(0) + 5), false, true)
            )
        }
        Value::Object(map) if !map.is_empty() => ordered_fields(map)
            .into_iter()
            .map(|(key, v)| {
                let k = string(key, indent + 2, None, true, false);
                let explicit = width(&k) > 1024;
                let child = render(v, indent + 2, (!explicit).then(|| width(&k) + 2), singleton_tag);
                let k = if explicit { format!("? {k}\n{pad}") } else { k };
                let nested = v.as_array().is_some_and(|v| !v.is_empty())
                    || v.as_object().is_some_and(|m| {
                        !m.is_empty() && !is_expression(m)
                    });
                if nested {
                    format!("{k}:\n{pad}  {child}")
                } else if child.starts_with('\n') {
                    format!("{k}:{child}")
                } else {
                    format!("{k}: {child}")
                }
            })
            .collect::<Vec<_>>()
            .join(&separator),
        _ => value.to_string(),
    }
}

pub(crate) fn stringify_rows(rows: &[Value]) -> String {
    rows.iter()
        .map(|v| format!("- {}", render(v, 2, None, false)))
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn editor_item(value: &Value) -> String {
    format!("- {}\n", render(value, 2, None, true))
}
