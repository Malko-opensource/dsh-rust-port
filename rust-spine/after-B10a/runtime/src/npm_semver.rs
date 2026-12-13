use crate::profile_contracts as grammar;
use regex::Captures;
use std::cmp::Ordering;

pub(crate) fn whitespace(c: char) -> bool {
    u16::try_from(u32::from(c)).is_ok_and(|unit| crate::js_text::space(&unit))
}

#[derive(Debug)]
pub(crate) struct Version<'a> {
    core: [u64; 3],
    pre: Option<&'a str>,
}

impl<'a> Version<'a> {
    pub fn parse(raw: &'a str) -> Option<Self> {
        if raw.encode_utf16().count() > grammar::MAX_LENGTH {
            return None;
        }
        let caps = grammar::FULL.captures(raw.trim_matches(whitespace))?;
        let component = |i| {
            caps.get(i)?
                .as_str()
                .parse::<u64>()
                .ok()
                .filter(|n| *n <= grammar::MAX_SAFE)
        };
        Some(Self {
            core: [component(1)?, component(2)?, component(3)?],
            pre: caps.get(4).map(|m| m.as_str()),
        })
    }
    fn compare(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre, other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => {
                    for (left, right) in a.split('.').zip(b.split('.')) {
                        let numeric = |s: &str| s.bytes().all(|c| c.is_ascii_digit());
                        if left == right {
                            continue;
                        }
                        return match (numeric(left), numeric(right)) {
                            (true, true) => left
                                .parse::<f64>()
                                .unwrap()
                                .total_cmp(&right.parse::<f64>().unwrap()),
                            (true, false) => Ordering::Less,
                            (false, true) => Ordering::Greater,
                            (false, false) => left.cmp(right),
                        };
                    }
                    a.split('.').count().cmp(&b.split('.').count())
                }
            })
    }
}

pub(crate) fn exact(value: &str) -> bool {
    !value.starts_with('v')
        && value.trim_matches(whitespace) == value
        && Version::parse(value).is_some()
}

fn field<'a>(caps: &Captures<'a>, index: usize) -> &'a str {
    caps.get(index).map_or("", |m| m.as_str())
}
fn wild(id: &str) -> bool {
    matches!(id, "" | "*" | "X" | "x")
}
fn next(id: &str) -> String {
    // An overflowed component becomes an invalid comparator just as it does in npm.
    id.parse::<u64>()
        .ok()
        .and_then(|n| n.checked_add(1))
        .map_or_else(|| "overflow".into(), |n| n.to_string())
}

fn expand_operator(caps: &Captures, caret: bool) -> String {
    let (major, minor, patch, pre) = (
        field(caps, 1),
        field(caps, 2),
        field(caps, 3),
        field(caps, 4),
    );
    if wild(major) {
        return String::new();
    }
    let low = if wild(minor) {
        format!("{major}.0.0-0")
    } else if wild(patch) {
        format!("{major}.{minor}.0-0")
    } else if pre.is_empty() {
        format!("{major}.{minor}.{patch}")
    } else {
        format!("{major}.{minor}.{patch}-{pre}")
    };
    let high = if wild(minor) || (caret && major != "0") {
        format!("{}.0.0", next(major))
    } else if caret && minor == "0" && !wild(patch) {
        format!("{major}.{minor}.{}", next(patch))
    } else {
        format!("{major}.{}.0", next(minor))
    };
    format!(">={low} <{high}-0")
}

fn expand_x(comp: &str) -> String {
    let Some(c) = grammar::XRANGE.captures(comp) else {
        return comp.to_owned();
    };
    let (op, major, minor, patch) = (field(&c, 1), field(&c, 2), field(&c, 3), field(&c, 4));
    if (wild(major) && !wild(minor)) || (wild(minor) && !wild(patch)) || !wild(patch) {
        return comp.to_owned();
    }
    if wild(major) {
        return if matches!(op, "<" | ">") {
            "<0.0.0-0".into()
        } else {
            "*".into()
        };
    }
    let (low, high) = if wild(minor) {
        (format!("{major}.0.0-0"), format!("{}.0.0-0", next(major)))
    } else {
        (
            format!("{major}.{minor}.0-0"),
            format!("{major}.{}.0-0", next(minor)),
        )
    };
    match op {
        ">" => format!(">={high}"),
        ">=" => format!(">={low}"),
        "<" => format!("<{low}"),
        "<=" => format!("<{high}"),
        _ => format!(">={low} <{high}"),
    }
}

fn hyphen(c: &Captures) -> String {
    let (from, a, b, p, pr) = (
        field(c, 1),
        field(c, 2),
        field(c, 3),
        field(c, 4),
        field(c, 5),
    );
    let low = if wild(a) {
        String::new()
    } else if wild(b) {
        format!(">={a}.0.0-0")
    } else if wild(p) {
        format!(">={a}.{b}.0-0")
    } else if pr.is_empty() {
        format!(">={from}-0")
    } else {
        format!(">={from}")
    };
    let (a, b, p, pr) = (field(c, 8), field(c, 9), field(c, 10), field(c, 11));
    let high = if wild(a) {
        String::new()
    } else if wild(b) {
        format!("<{}.0.0-0", next(a))
    } else if wild(p) {
        format!("<{a}.{}.0-0", next(b))
    } else if pr.is_empty() {
        format!("<{a}.{b}.{}-0", next(p))
    } else {
        format!("<={a}.{b}.{p}-{pr}")
    };
    format!("{low} {high}")
}

fn conjunction(version: &Version, clause: &str) -> Option<bool> {
    let clause = grammar::BUILD_STRIP.replace_all(clause, "");
    let clause = grammar::HYPHENRANGE.replace(&clause, hyphen);
    let clause = grammar::COMPARATORTRIM.replace_all(&clause, "${1}${2}${3}");
    let clause = grammar::TILDETRIM.replace_all(&clause, "${1}~");
    let clause = grammar::CARETTRIM.replace_all(&clause, "${1}^");
    let mut matches = true;
    for token in clause.split(' ') {
        let token = grammar::BUILD.replace(token, "");
        let expanded = if let Some(c) = grammar::CARET.captures(&token) {
            expand_operator(&c, true)
        } else if let Some(c) = grammar::TILDE.captures(&token) {
            expand_operator(&c, false)
        } else {
            expand_x(&token)
        };
        let expanded = grammar::STAR.replace(&expanded, "");
        for comp in expanded.split(' ').filter(|s| !s.is_empty()) {
            if grammar::GTE0PRE.is_match(comp) {
                continue;
            }
            let c = grammar::COMPARATOR.captures(comp)?;
            let cmp = version.compare(&Version::parse(field(&c, 2))?);
            matches &= match field(&c, 1) {
                "<" => cmp.is_lt(),
                "<=" => cmp.is_le(),
                ">" => cmp.is_gt(),
                ">=" => cmp.is_ge(),
                _ => cmp.is_eq(),
            };
        }
    }
    Some(matches)
}

pub(crate) fn satisfies(version: &Version, range: &str) -> bool {
    let normalized = range
        .split(whitespace)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if normalized.is_empty() {
        return false;
    }
    let mut matches = false;
    for clause in normalized.split("||") {
        let Some(result) = conjunction(version, clause.trim_matches(' ')) else {
            return false;
        };
        matches |= result;
    }
    matches
}
