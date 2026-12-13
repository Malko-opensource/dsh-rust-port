//! The zod 4.6 checks Timeline's schemas run, with zod's issue shapes, order and messages.
//!
//! Each reader takes the value at the current path and pushes zod's issues; the caller decides
//! between `safeParse` (any issue rejects), `parseArgument` (first issue, prefixed by the field) and
//! `parse` (a `ZodError` whose message is the pretty JSON of every issue). Issue key orders follow
//! zod's own objects, recorded from the checks copy (`tests/rust-port/record.spec.ts`).

use serde_json::{Map, Value};

use super::json::{js_number_value, stringify_pretty};
use crate::experimental::liveshare_protocol::js_json;
use crate::scalar_ops::number_text;

/// Issues collected under one path.
#[derive(Debug, Default)]
pub struct Check {
    path: Vec<Value>,
    pub issues: Vec<Value>,
}

/// What zod names a received value in `invalid_type` (`Infinity` is held as a marked string; see
/// [`js_json::INFINITY`]).
pub fn received(value: Option<&Value>) -> &'static str {
    match value {
        Some(v) if js_json::infinity(v) == Some(f64::INFINITY) => "Infinity",
        Some(v) if js_json::infinity(v).is_some() => "-Infinity",
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "object",
    }
}

/// JavaScript `String.length`.
pub fn js_len(text: &str) -> usize {
    crate::experimental::liveshare_protocol::js_string::len(text)
}

/// `String.prototype.trim`.
pub fn js_trim(text: &str) -> &str {
    text.trim_matches(crate::js_text::space_char)
}

impl Check {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ok(&self) -> bool {
        self.issues.is_empty()
    }

    /// Run `f` one path segment deeper.
    pub fn at<T>(&mut self, key: impl Into<Value>, f: impl FnOnce(&mut Self) -> T) -> T {
        self.path.push(key.into());
        let out = f(self);
        self.path.pop();
        out
    }

    /// Run `f` several path segments deeper.
    pub fn at_path<T>(&mut self, path: &[Value], f: impl FnOnce(&mut Self) -> T) -> T {
        let depth = self.path.len();
        self.path.extend(path.iter().cloned());
        let out = f(self);
        self.path.truncate(depth);
        out
    }

    /// Push an issue: `fields`, then `path`, then `message`.
    pub fn push(&mut self, fields: Vec<(&str, Value)>, message: String) {
        let mut issue = Map::new();
        for (key, value) in fields {
            issue.insert(key.into(), value);
        }
        issue.insert("path".into(), Value::Array(self.path.clone()));
        issue.insert("message".into(), message.into());
        self.issues.push(Value::Object(issue));
    }

    pub fn invalid_type(&mut self, expected: &str, value: Option<&Value>) {
        let mut fields = vec![
            ("expected", expected.into()),
            ("code", "invalid_type".into()),
        ];
        // zod names a non-finite number it refuses as a number.
        if expected == "number" && value.and_then(js_json::infinity).is_some() {
            fields.push(("received", received(value).into()));
        }
        self.push(
            fields,
            format!(
                "Invalid input: expected {expected}, received {}",
                received(value)
            ),
        );
    }

    /// The `invalid_type` a discriminated union reports for a non-object (code first).
    pub fn invalid_object_union(&mut self, value: Option<&Value>) {
        self.push(
            vec![
                ("code", "invalid_type".into()),
                ("expected", "object".into()),
            ],
            format!(
                "Invalid input: expected object, received {}",
                received(value)
            ),
        );
    }

    fn bound(&mut self, origin: &str, small: bool, limit: f64, inclusive: bool) {
        let (code, key, word, op) = if small {
            (
                "too_small",
                "minimum",
                "Too small",
                if inclusive { ">=" } else { ">" },
            )
        } else {
            (
                "too_big",
                "maximum",
                "Too big",
                if inclusive { "<=" } else { "<" },
            )
        };
        let unit = match origin {
            "string" => format!(
                "expected string to have {op}{} characters",
                number_text(limit)
            ),
            "array" => format!("expected array to have {op}{} items", number_text(limit)),
            _ => format!("expected number to be {op}{}", number_text(limit)),
        };
        self.push(
            vec![
                ("origin", origin.into()),
                ("code", code.into()),
                (key, js_number_value(limit)),
                ("inclusive", inclusive.into()),
            ],
            format!("{word}: {unit}"),
        );
    }

    /// `z.string()`; `None` after an `invalid_type` issue.
    pub fn string(&mut self, value: Option<&Value>) -> Option<String> {
        match value {
            Some(Value::String(text)) if value.and_then(js_json::infinity).is_none() => {
                Some(text.clone())
            }
            other => {
                self.invalid_type("string", other);
                None
            }
        }
    }

    /// `.min(min)` / `.max(max)` on a string's UTF-16 length.
    pub fn length(&mut self, text: &str, min: Option<usize>, max: Option<usize>) {
        let len = js_len(text);
        if let Some(min) = min {
            if len < min {
                self.bound("string", true, min as f64, true);
            }
        }
        if let Some(max) = max {
            if len > max {
                self.bound("string", false, max as f64, true);
            }
        }
    }

    /// `z.string()[.trim()].min(min).max(max)`, returning the (trimmed) text.
    pub fn text(
        &mut self,
        value: Option<&Value>,
        trim: bool,
        min: Option<usize>,
        max: Option<usize>,
    ) -> Option<String> {
        let text = self.string(value)?;
        let text = if trim {
            js_trim(&text).to_owned()
        } else {
            text
        };
        let before = self.issues.len();
        self.length(&text, min, max);
        (self.issues.len() == before).then_some(text)
    }

    /// `z.number()`.
    pub fn number(&mut self, value: Option<&Value>) -> Option<f64> {
        match value.and_then(Value::as_f64) {
            Some(n) if n.is_finite() => Some(n),
            _ => {
                self.invalid_type("number", value);
                None
            }
        }
    }

    /// Number checks in zod's order: `.int()`, then the lower and upper bounds.
    pub fn number_checks(
        &mut self,
        n: f64,
        int: bool,
        min: Option<(f64, bool)>,
        max: Option<(f64, bool)>,
    ) {
        const SAFE: f64 = 9_007_199_254_740_991.0;
        if int && n.fract() != 0.0 {
            // A non-integer stops the number's checks.
            self.push(
                vec![
                    ("expected", "int".into()),
                    ("format", "safeint".into()),
                    ("code", "invalid_type".into()),
                ],
                "Invalid input: expected int, received number".into(),
            );
            return;
        }
        if int && n.abs() > SAFE {
            let big = n > 0.0;
            let limit = if big { SAFE } else { -SAFE };
            self.push(
                vec![
                    ("code", if big { "too_big" } else { "too_small" }.into()),
                    (
                        if big { "maximum" } else { "minimum" },
                        super::json::js_number_value(limit),
                    ),
                    (
                        "note",
                        "Integers must be within the safe integer range.".into(),
                    ),
                    ("origin", "int".into()),
                    ("inclusive", true.into()),
                ],
                format!(
                    "Too {}: expected int to be {}{}",
                    if big { "big" } else { "small" },
                    if big { "<=" } else { ">=" },
                    crate::scalar_ops::number_text(limit)
                ),
            );
        }
        if let Some((limit, inclusive)) = min {
            if if inclusive { n < limit } else { n <= limit } {
                self.bound("number", true, limit, inclusive);
            }
        }
        if let Some((limit, inclusive)) = max {
            if if inclusive { n > limit } else { n >= limit } {
                self.bound("number", false, limit, inclusive);
            }
        }
    }

    /// `z.number()` with checks; `None` when any check failed.
    pub fn num(
        &mut self,
        value: Option<&Value>,
        int: bool,
        min: Option<(f64, bool)>,
        max: Option<(f64, bool)>,
    ) -> Option<f64> {
        let n = self.number(value)?;
        let before = self.issues.len();
        self.number_checks(n, int, min, max);
        (self.issues.len() == before).then_some(n)
    }

    pub fn boolean(&mut self, value: Option<&Value>) -> Option<bool> {
        match value {
            Some(Value::Bool(b)) => Some(*b),
            other => {
                self.invalid_type("boolean", other);
                None
            }
        }
    }

    /// `z.enum(values)` (membership, whatever the type).
    pub fn one_of(&mut self, value: Option<&Value>, values: &[&str]) -> Option<String> {
        if let Some(Value::String(text)) = value {
            if values.contains(&text.as_str()) {
                return Some(text.clone());
            }
        }
        let quoted: Vec<String> = values.iter().map(|v| format!("\"{v}\"")).collect();
        self.push(
            vec![
                ("code", "invalid_value".into()),
                ("values", values.iter().map(|v| Value::from(*v)).collect()),
            ],
            format!("Invalid option: expected one of {}", quoted.join("|")),
        );
        None
    }

    /// `z.literal(expected)`.
    pub fn literal(&mut self, value: Option<&Value>, expected: &Value) -> bool {
        if value.is_some_and(|v| literal_equal(v, expected)) {
            return true;
        }
        let shown = match expected {
            Value::String(text) => format!("\"{text}\""),
            other => super::json::stringify(other),
        };
        self.push(
            vec![
                ("code", "invalid_value".into()),
                ("values", Value::Array(vec![expected.clone()])),
            ],
            format!("Invalid input: expected {shown}"),
        );
        false
    }

    /// `z.array(...)` type check.
    pub fn array<'v>(&mut self, value: Option<&'v Value>) -> Option<&'v Vec<Value>> {
        match value {
            Some(Value::Array(items)) => Some(items),
            other => {
                self.invalid_type("array", other);
                None
            }
        }
    }

    /// `.min(min)` / `.max(max)` on an array's length.
    pub fn items(&mut self, len: usize, min: Option<usize>, max: Option<usize>) {
        if let Some(min) = min {
            if len < min {
                self.bound("array", true, min as f64, true);
            }
        }
        if let Some(max) = max {
            if len > max {
                self.bound("array", false, max as f64, true);
            }
        }
    }

    /// `z.tuple([z.number().nonnegative(), z.number().positive()])`.
    pub fn done_pair(&mut self, value: Option<&Value>) -> Option<[f64; 2]> {
        let items = self.array(value)?;
        if items.len() != 2 {
            let (code, key, word, op) = if items.len() < 2 {
                ("too_small", "minimum", "Too small", ">=")
            } else {
                ("too_big", "maximum", "Too big", "<=")
            };
            self.push(
                vec![
                    ("code", code.into()),
                    (key, 2.into()),
                    ("inclusive", true.into()),
                    ("origin", "array".into()),
                ],
                format!("{word}: expected array to have {op}2 items"),
            );
            return None;
        }
        let done = self.at(0, |c| c.num(items.first(), false, Some((0.0, true)), None));
        let total = self.at(1, |c| c.num(items.get(1), false, Some((0.0, false)), None));
        Some([done?, total?])
    }

    /// `z.object(...)` type check (expected first).
    pub fn object<'v>(&mut self, value: Option<&'v Value>) -> Option<&'v Map<String, Value>> {
        match value {
            Some(Value::Object(map)) => Some(map),
            other => {
                self.invalid_type("object", other);
                None
            }
        }
    }

    /// `.strict()`: one `unrecognized_keys` issue for every key outside `known`.
    pub fn strict(&mut self, map: &Map<String, Value>, known: &[&str]) {
        let extra: Vec<String> = map
            .keys()
            .filter(|key| !known.contains(&key.as_str()))
            .cloned()
            .collect();
        if extra.is_empty() {
            return;
        }
        let message = if extra.len() == 1 {
            format!("Unrecognized key: \"{}\"", extra[0])
        } else {
            format!(
                "Unrecognized keys: {}",
                extra
                    .iter()
                    .map(|k| format!("\"{k}\""))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        self.push(
            vec![
                ("code", "unrecognized_keys".into()),
                ("keys", extra.into_iter().map(Value::from).collect()),
            ],
            message,
        );
    }

    /// A discriminated union's discriminator: the matching option name, or the zod issue.
    pub fn discriminator<'v>(
        &mut self,
        value: Option<&'v Value>,
        key: &str,
        options: &[&str],
    ) -> Option<(&'v Map<String, Value>, String)> {
        let Some(Value::Object(map)) = value else {
            self.invalid_object_union(value);
            return None;
        };
        if let Some(Value::String(kind)) = map.get(key) {
            if options.contains(&kind.as_str()) {
                return Some((map, kind.clone()));
            }
        }
        self.path.push(key.into());
        let quoted: Vec<String> = options.iter().map(|o| format!("'{o}'")).collect();
        self.push(
            vec![
                ("code", "invalid_union".into()),
                ("errors", Value::Array(Vec::new())),
                ("note", "No matching discriminator".into()),
                ("discriminator", key.into()),
                ("options", options.iter().map(|o| Value::from(*o)).collect()),
            ],
            format!(
                "Invalid discriminator value. Expected {}",
                quoted.join(" | ")
            ),
        );
        self.path.pop();
        None
    }

    /// `z.union(options)`: the first passing option, else one `invalid_union` with each option's
    /// issues.
    pub fn union<T>(
        &mut self,
        options: Vec<Box<dyn FnOnce(&mut Check) -> Option<T> + '_>>,
    ) -> Option<T> {
        let mut errors = Vec::new();
        for option in options {
            let mut inner = Check {
                path: Vec::new(),
                issues: Vec::new(),
            };
            let out = option(&mut inner);
            if inner.ok() {
                return out;
            }
            errors.push(Value::Array(inner.issues));
        }
        self.push(
            vec![
                ("code", "invalid_union".into()),
                ("errors", Value::Array(errors)),
            ],
            "Invalid input".into(),
        );
        None
    }

    /// `.refine(..., { message })` on an otherwise valid value.
    pub fn custom(&mut self, message: &str) {
        self.push(vec![("code", "custom".into())], message.into());
    }

    /// `regex` format check (`Invalid string: must match pattern /.../`).
    pub fn pattern(&mut self, text: &str, re: &regex::Regex, source: &str) -> bool {
        if re.is_match(text) {
            return true;
        }
        self.push(
            vec![
                ("origin", "string".into()),
                ("code", "invalid_format".into()),
                ("format", "regex".into()),
                ("pattern", source.into()),
            ],
            format!("Invalid string: must match pattern {source}"),
        );
        false
    }

    /// `z.uuid()` format check.
    pub fn uuid(&mut self, text: &str) -> bool {
        static UUID: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
            regex::Regex::new(UUID_SOURCE.trim_matches('/')).expect("uuid pattern")
        });
        if UUID.is_match(text) {
            return true;
        }
        self.push(
            vec![
                ("origin", "string".into()),
                ("code", "invalid_format".into()),
                ("format", "uuid".into()),
                ("pattern", UUID_SOURCE.into()),
            ],
            "Invalid UUID".into(),
        );
        false
    }
}

/// zod 4.6's `z.uuid()` pattern, as its issue prints it.
pub const UUID_SOURCE: &str = "/^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-8][0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}|00000000-0000-0000-0000-000000000000|ffffffff-ffff-ffff-ffff-ffffffffffff)$/";

fn literal_equal(value: &Value, expected: &Value) -> bool {
    match (value, expected) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        _ => value == expected,
    }
}

/// `ZodError#message`: the issues as `JSON.stringify(issues, null, 2)`.
pub fn error_message(issues: &[Value]) -> String {
    stringify_pretty(&Value::Array(issues.to_vec()))
}

/// `parseArgument`'s detail: ` field.path: message` for the first issue.
pub fn argument_detail(field: &str, issues: &[Value]) -> String {
    let Some(issue) = issues.first() else {
        return String::new();
    };
    let mut parts = vec![field.to_owned()];
    for segment in issue["path"].as_array().into_iter().flatten() {
        parts.push(match segment {
            Value::String(s) => s.clone(),
            other => super::json::stringify(other),
        });
    }
    format!(
        " {}: {}",
        parts.join("."),
        issue["message"].as_str().unwrap_or("")
    )
}
