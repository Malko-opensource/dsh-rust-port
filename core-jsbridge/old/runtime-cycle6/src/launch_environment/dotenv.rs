//! Read the same file grammar as node:util.parseEnv. Its key enumeration is
//! in map order, with JavaScript array-index names enumerated first.
use std::collections::BTreeMap;

fn trim(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n'])
}

fn line(text: &str) -> (&str, &str) {
    text.split_once('\n').unwrap_or((text, ""))
}

fn array_index(text: &str) -> Option<u32> {
    let n = text.parse::<u32>().ok()?;
    (n != u32::MAX && n.to_string() == text).then_some(n)
}

pub(super) fn parse(input: &str) -> Vec<(String, String)> {
    let normalized = input.replace('\r', "");
    let mut rest = trim(&normalized);
    let mut values = BTreeMap::new();
    while !rest.is_empty() {
        if rest.starts_with(['#', '\n']) {
            rest = line(rest).1;
            continue;
        }
        let Some(end) = rest.find(['=', '\n']) else {
            break;
        };
        let mut name = trim(&rest[..end]);
        let separator = rest.as_bytes()[end];
        rest = &rest[end + 1..];
        if separator == b'\n' {
            rest = trim(rest);
            continue;
        }
        if rest.is_empty() || rest.starts_with('\n') {
            values.insert(name.to_owned(), String::new());
            continue;
        }
        rest = trim(rest);
        if name.is_empty() {
            continue;
        }
        if let Some(exported) = name.strip_prefix("export ") {
            name = trim(exported);
        }
        let quote = rest.as_bytes().first().copied();
        let value = if let Some(q @ (b'"' | b'\'' | b'`')) = quote {
            let body = &rest[1..];
            if let Some(close) = body.find(q as char) {
                let val = &body[..close];
                rest = line(&body[close + 1..]).1;
                values.insert(
                    name.to_owned(),
                    if q == b'"' {
                        val.replace("\\n", "\n")
                    } else {
                        val.to_owned()
                    },
                );
                continue;
            }
            let (unclosed, tail) = line(rest);
            rest = tail;
            unclosed
        } else {
            let (unquoted, tail) = line(rest);
            rest = tail;
            trim(unquoted.split_once('#').map_or(unquoted, |(v, _)| v))
        };
        values.insert(name.to_owned(), value.to_owned());
        rest = trim(rest);
    }
    let mut values: Vec<_> = values.into_iter().collect();
    values.sort_by_key(|(k, _)| array_index(k).unwrap_or(u32::MAX));
    values
}
