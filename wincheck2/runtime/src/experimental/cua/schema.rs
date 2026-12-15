//! The subset of zod 4.6 parsing that the CUA schemas use, with zod's issue
//! list (codes, paths, `continue` abort rules, union branch errors) and its
//! English messages, so callers can render the same error paths as the
//! original (`requestIssueMessage` in `src/api.ts`, `requestViolation` in
//! `src/index.ts`).
//!
//! Values are JSON; `None` stands for JavaScript `undefined` (an absent key).
//! Transforms of the original are brand casts, so parsed output is the input
//! with unknown keys stripped, absent optional keys omitted and defaults
//! filled, in schema key order.

use regex::Regex;
use serde_json::{Map, Value};

use crate::scalar_ops::number_text;

/// One step of an issue path.
#[derive(Clone, Debug, PartialEq)]
pub enum PathKey {
    Key(String),
    Index(usize),
}

impl PathKey {
    pub fn text(&self) -> String {
        match self {
            PathKey::Key(key) => key.clone(),
            PathKey::Index(index) => index.to_string(),
        }
    }
    pub fn to_json(&self) -> Value {
        match self {
            PathKey::Key(key) => Value::String(key.clone()),
            PathKey::Index(index) => Value::from(*index),
        }
    }
}

/// Issue kind with the fields zod's English locale reads.
#[derive(Clone, Debug, PartialEq)]
pub enum IssueKind {
    InvalidType {
        expected: String,
        received: String,
    },
    InvalidValue {
        values: Vec<Value>,
    },
    TooSmall {
        origin: String,
        minimum: f64,
        inclusive: bool,
    },
    TooBig {
        origin: String,
        maximum: f64,
        inclusive: bool,
    },
    InvalidFormat {
        pattern: String,
    },
    NotMultipleOf {
        divisor: f64,
    },
    UnrecognizedKeys {
        keys: Vec<String>,
    },
    InvalidUnion {
        errors: Vec<Vec<Issue>>,
        /// Discriminator values of every option (empty for plain unions).
        options: Vec<Value>,
    },
    /// zod's `invalid_key` keeps the key schema's own issues (paths relative to the key).
    InvalidKey {
        issues: Vec<Issue>,
    },
    Custom {
        message: String,
    },
}

/// One zod issue.
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub kind: IssueKind,
    pub path: Vec<PathKey>,
    /// zod's `continue`: `Some(true)` lets later checks run, `Some(false)` aborts
    /// explicitly, `None` aborts implicitly.
    pub cont: Option<bool>,
}

fn sizing(origin: &str) -> Option<&'static str> {
    match origin {
        "string" => Some("characters"),
        "array" | "set" => Some("items"),
        "file" => Some("bytes"),
        "map" => Some("entries"),
        _ => None,
    }
}

fn stringify_primitive(value: &Value) -> String {
    match value {
        Value::String(text) => format!("\"{text}\""),
        Value::Number(number) => number_text(number.as_f64().unwrap_or(f64::NAN)),
        other => other.to_string(),
    }
}

impl Issue {
    fn new(kind: IssueKind, cont: Option<bool>) -> Self {
        Self {
            kind,
            path: Vec::new(),
            cont,
        }
    }

    /// zod's `code` field.
    pub fn code(&self) -> &'static str {
        match self.kind {
            IssueKind::InvalidType { .. } => "invalid_type",
            IssueKind::InvalidValue { .. } => "invalid_value",
            IssueKind::TooSmall { .. } => "too_small",
            IssueKind::TooBig { .. } => "too_big",
            IssueKind::InvalidFormat { .. } => "invalid_format",
            IssueKind::NotMultipleOf { .. } => "not_multiple_of",
            IssueKind::UnrecognizedKeys { .. } => "unrecognized_keys",
            IssueKind::InvalidUnion { .. } => "invalid_union",
            IssueKind::InvalidKey { .. } => "invalid_key",
            IssueKind::Custom { .. } => "custom",
        }
    }

    /// zod's English message (`locales/en.js`).
    pub fn message(&self) -> String {
        match &self.kind {
            IssueKind::InvalidType { expected, received } => {
                format!("Invalid input: expected {expected}, received {received}")
            }
            IssueKind::InvalidValue { values } if values.len() == 1 => {
                format!(
                    "Invalid input: expected {}",
                    stringify_primitive(&values[0])
                )
            }
            IssueKind::InvalidValue { values } => format!(
                "Invalid option: expected one of {}",
                values
                    .iter()
                    .map(stringify_primitive)
                    .collect::<Vec<_>>()
                    .join("|")
            ),
            IssueKind::TooBig {
                origin,
                maximum,
                inclusive,
            } => {
                let adj = if *inclusive { "<=" } else { "<" };
                match sizing(origin) {
                    Some(unit) => format!(
                        "Too big: expected {origin} to have {adj}{} {unit}",
                        number_text(*maximum)
                    ),
                    None => format!(
                        "Too big: expected {origin} to be {adj}{}",
                        number_text(*maximum)
                    ),
                }
            }
            IssueKind::TooSmall {
                origin,
                minimum,
                inclusive,
            } => {
                let adj = if *inclusive { ">=" } else { ">" };
                match sizing(origin) {
                    Some(unit) => format!(
                        "Too small: expected {origin} to have {adj}{} {unit}",
                        number_text(*minimum)
                    ),
                    None => format!(
                        "Too small: expected {origin} to be {adj}{}",
                        number_text(*minimum)
                    ),
                }
            }
            IssueKind::InvalidFormat { pattern } => {
                format!("Invalid string: must match pattern {pattern}")
            }
            IssueKind::NotMultipleOf { divisor } => {
                format!(
                    "Invalid number: must be a multiple of {}",
                    number_text(*divisor)
                )
            }
            IssueKind::UnrecognizedKeys { keys } => format!(
                "Unrecognized key{}: {}",
                if keys.len() > 1 { "s" } else { "" },
                keys.iter()
                    .map(|key| format!("\"{key}\""))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            IssueKind::InvalidUnion { options, .. } if !options.is_empty() => format!(
                "Invalid discriminator value. Expected {}",
                options
                    .iter()
                    .map(|option| match option {
                        Value::String(text) => format!("'{text}'"),
                        other => format!("'{other}'"),
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            ),
            IssueKind::InvalidUnion { .. } => "Invalid input".into(),
            IssueKind::InvalidKey { .. } => "Invalid key in record".into(),
            IssueKind::Custom { message } => message.clone(),
        }
    }

    /// The issue as zod reports it: `code`, `path`, `message` and the code's own fields
    /// (`expected`/`format`, `origin`, bounds, `values`, `keys`, union `errors` and the
    /// discriminator note).
    pub fn to_json(&self) -> Value {
        let mut out = Map::new();
        out.insert("code".into(), Value::from(self.code()));
        out.insert(
            "path".into(),
            Value::Array(self.path.iter().map(PathKey::to_json).collect()),
        );
        out.insert("message".into(), Value::from(self.message()));
        match &self.kind {
            IssueKind::InvalidType { expected, .. } => {
                out.insert("expected".into(), Value::from(expected.as_str()));
                if expected == "int" {
                    out.insert("format".into(), Value::from("safeint"));
                }
            }
            IssueKind::InvalidValue { values } => {
                out.insert("values".into(), Value::Array(values.clone()));
            }
            IssueKind::TooSmall {
                origin,
                minimum,
                inclusive,
            } => {
                out.insert("origin".into(), Value::from(origin.as_str()));
                out.insert("minimum".into(), number_json(*minimum));
                out.insert("inclusive".into(), Value::from(*inclusive));
            }
            IssueKind::TooBig {
                origin,
                maximum,
                inclusive,
            } => {
                out.insert("origin".into(), Value::from(origin.as_str()));
                out.insert("maximum".into(), number_json(*maximum));
                out.insert("inclusive".into(), Value::from(*inclusive));
            }
            IssueKind::InvalidFormat { pattern } => {
                out.insert("origin".into(), Value::from("string"));
                out.insert("format".into(), Value::from("regex"));
                out.insert("pattern".into(), Value::from(pattern.as_str()));
            }
            IssueKind::NotMultipleOf { divisor } => {
                out.insert("origin".into(), Value::from("number"));
                out.insert("divisor".into(), number_json(*divisor));
            }
            IssueKind::UnrecognizedKeys { keys } => {
                out.insert(
                    "keys".into(),
                    keys.iter().map(|k| Value::from(k.as_str())).collect(),
                );
            }
            IssueKind::InvalidUnion { errors, options } => {
                out.insert(
                    "errors".into(),
                    Value::Array(
                        errors
                            .iter()
                            .map(|branch| Value::Array(branch.iter().map(Issue::to_json).collect()))
                            .collect(),
                    ),
                );
                if !options.is_empty() {
                    out.insert("note".into(), Value::from("No matching discriminator"));
                    if let Some(key) = self.path.last() {
                        out.insert("discriminator".into(), key.to_json());
                    }
                    out.insert("options".into(), Value::Array(options.clone()));
                }
            }
            IssueKind::InvalidKey { issues } => {
                out.insert("origin".into(), Value::from("record"));
                out.insert(
                    "issues".into(),
                    Value::Array(issues.iter().map(Issue::to_json).collect()),
                );
            }
            IssueKind::Custom { .. } => {}
        }
        Value::Object(out)
    }
}

/// Serialize issues for logs or a thrown `ZodError`-like message.
pub fn issues_json(issues: &[Issue]) -> Value {
    Value::Array(issues.iter().map(Issue::to_json).collect())
}

/// Number check in declaration order.
#[derive(Clone, Debug)]
pub enum NumCheck {
    /// `.int()`: safe-integer format.
    Int,
    /// `.min`/`.positive`/`.nonnegative`.
    Gt(f64, bool),
    /// `.max`.
    Lt(f64, bool),
    MultipleOf(f64),
}

/// String check in declaration order.
#[derive(Clone, Debug)]
pub enum StrCheck {
    Min(usize),
    Max(usize),
    /// Regex with its JavaScript `toString()` form.
    Regex(Regex, String),
    /// `.refine(fn, message)`.
    Refine(fn(&str) -> bool, &'static str),
}

/// Schema node.
#[derive(Clone, Debug)]
pub enum Schema {
    Str(Vec<StrCheck>),
    Num(Vec<NumCheck>),
    Bool,
    Null,
    Literal(Vec<Value>),
    Enum(Vec<&'static str>),
    Optional(Box<Schema>),
    Nullable(Box<Schema>),
    Default(Box<Schema>, Value),
    Array(Box<Schema>),
    Tuple(Vec<Schema>),
    Object {
        shape: Vec<(&'static str, Schema)>,
        strict: bool,
    },
    Union(Vec<Schema>),
    Discriminated {
        key: &'static str,
        options: Vec<Schema>,
    },
    Record(Box<Schema>, Box<Schema>),
    Intersection(Box<Schema>, Box<Schema>),
    Json,
    /// `.refine`/`.superRefine` on any schema; `None` passes.
    Refine(Box<Schema>, fn(&Value) -> Option<String>),
    /// `.superRefine` adding one custom issue per returned message.
    SuperRefine(Box<Schema>, fn(&Value) -> Vec<String>),
}

/// Constructors that read like the zod declarations.
pub mod z {
    use super::*;

    pub fn string() -> Schema {
        Schema::Str(Vec::new())
    }
    pub fn min1() -> Schema {
        Schema::Str(vec![StrCheck::Min(1)])
    }
    pub fn number() -> Schema {
        Schema::Num(Vec::new())
    }
    pub fn num(checks: Vec<NumCheck>) -> Schema {
        Schema::Num(checks)
    }
    pub fn boolean() -> Schema {
        Schema::Bool
    }
    pub fn literal(value: Value) -> Schema {
        Schema::Literal(vec![value])
    }
    pub fn enumeration(values: &[&'static str]) -> Schema {
        Schema::Enum(values.to_vec())
    }
    pub fn optional(schema: Schema) -> Schema {
        Schema::Optional(Box::new(schema))
    }
    pub fn nullable(schema: Schema) -> Schema {
        Schema::Nullable(Box::new(schema))
    }
    pub fn default(schema: Schema, value: Value) -> Schema {
        Schema::Default(Box::new(schema), value)
    }
    pub fn array(schema: Schema) -> Schema {
        Schema::Array(Box::new(schema))
    }
    pub fn object(shape: Vec<(&'static str, Schema)>) -> Schema {
        Schema::Object {
            shape,
            strict: false,
        }
    }
    pub fn strict(shape: Vec<(&'static str, Schema)>) -> Schema {
        Schema::Object {
            shape,
            strict: true,
        }
    }
    pub fn union(options: Vec<Schema>) -> Schema {
        Schema::Union(options)
    }
    pub fn discriminated(key: &'static str, options: Vec<Schema>) -> Schema {
        Schema::Discriminated { key, options }
    }
    pub fn record(key: Schema, value: Schema) -> Schema {
        Schema::Record(Box::new(key), Box::new(value))
    }
    pub fn intersection(left: Schema, right: Schema) -> Schema {
        Schema::Intersection(Box::new(left), Box::new(right))
    }
}

/// Result of running a schema: possibly-partial output and its issues.
#[derive(Debug)]
pub struct Payload {
    pub value: Option<Value>,
    pub issues: Vec<Issue>,
}

fn received(value: Option<&Value>) -> String {
    match value {
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "object",
    }
    .into()
}

fn invalid_type(expected: &str, value: Option<&Value>) -> Issue {
    Issue::new(
        IssueKind::InvalidType {
            expected: expected.into(),
            received: received(value),
        },
        None,
    )
}

/// `Number(value)` for the JSON values a `length` key can hold.
fn js_to_number(value: &Value) -> f64 {
    match value {
        Value::Number(number) => number.as_f64().unwrap_or(f64::NAN),
        Value::Null | Value::Bool(false) => 0.0,
        Value::Bool(true) => 1.0,
        Value::String(text) => js_string_to_number(text),
        // `Number(array)` is `Number(String(array))`: one element's text, or "" for none.
        Value::Array(items) => match items.as_slice() {
            [] | [Value::Null] => 0.0,
            [Value::Number(number)] => number.as_f64().unwrap_or(f64::NAN),
            [Value::String(text)] => js_string_to_number(text),
            [inner @ Value::Array(_)] => js_to_number(inner),
            _ => f64::NAN,
        },
        Value::Object(_) => f64::NAN,
    }
}

/// ECMAScript `StringToNumber`: trimmed decimal literals with an optional sign and
/// `Infinity`, or unsigned `0x`/`0o`/`0b` integers; anything else is `NaN`.
fn js_string_to_number(text: &str) -> f64 {
    let trimmed = super::system_input::js_trim(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        let lower = trimmed.get(..2).map(str::to_ascii_lowercase);
        if lower.as_deref() == Some(prefix) {
            let digits = &trimmed[2..];
            if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
                return f64::NAN;
            }
            return digits.chars().fold(0.0, |total, c| {
                total * f64::from(radix) + f64::from(c.to_digit(radix).expect("digit"))
            });
        }
    }
    let (sign, unsigned) = match trimmed.as_bytes()[0] {
        b'-' => (-1.0, &trimmed[1..]),
        b'+' => (1.0, &trimmed[1..]),
        _ => (1.0, trimmed),
    };
    if unsigned == "Infinity" {
        return sign * f64::INFINITY;
    }
    static DECIMAL: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let decimal = DECIMAL.get_or_init(|| {
        regex::Regex::new(r"^(?:[0-9]+\.?[0-9]*|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$").expect("regex")
    });
    if decimal.is_match(unsigned) {
        trimmed.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// A JavaScript number as JSON (integers without a fraction).
fn number_json(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0 {
        Value::from(value as i64)
    } else {
        serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number)
    }
}

/// zod's `aborted`: any issue from `start` without `continue: true`.
fn aborted(issues: &[Issue], start: usize) -> bool {
    issues[start.min(issues.len())..]
        .iter()
        .any(|issue| issue.cont != Some(true))
}

fn explicitly_aborted(issues: &[Issue]) -> bool {
    issues.iter().any(|issue| issue.cont == Some(false))
}

fn prefix(key: PathKey, mut issues: Vec<Issue>) -> Vec<Issue> {
    for issue in &mut issues {
        issue.path.insert(0, key.clone());
    }
    issues
}

fn float_safe_remainder(value: f64, step: f64) -> f64 {
    // `util.floatSafeRemainder`
    fn decimals(n: f64) -> i32 {
        let text = number_text(n);
        let ratio = text.split('.').nth(1).map_or(0, |d| d.len() as i32);
        if let Some(index) = text.find("e-") {
            let exp: i32 = text[index + 2..].parse().unwrap_or(0);
            let mantissa = &text[..index];
            let digits = mantissa.split('.').nth(1).map_or(0, |d| d.len() as i32);
            return exp + digits;
        }
        ratio
    }
    let value_decimals = decimals(value);
    let step_decimals = decimals(step);
    let decimal_count = value_decimals.max(step_decimals);
    let scale = 10f64.powi(decimal_count);
    let value_int = (value * scale).round();
    let step_int = (step * scale).round();
    (value_int % step_int) / scale
}

impl Schema {
    /// zod `optin`.
    fn optin(&self) -> Option<&'static str> {
        match self {
            Schema::Optional(inner) => Some(if inner.optin() == Some("defaulted") {
                "defaulted"
            } else {
                "optional"
            }),
            Schema::Default(..) => Some("defaulted"),
            Schema::Nullable(inner) | Schema::Refine(inner, _) | Schema::SuperRefine(inner, _) => {
                inner.optin()
            }
            Schema::Union(options) => {
                if options.iter().any(|o| o.optin() == Some("defaulted")) {
                    Some("defaulted")
                } else if options.iter().any(|o| o.optin().is_some()) {
                    Some("optional")
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// zod `optout`.
    fn optout(&self) -> Option<&'static str> {
        match self {
            Schema::Optional(_) => Some("optional"),
            Schema::Nullable(inner) | Schema::Refine(inner, _) | Schema::SuperRefine(inner, _) => {
                inner.optout()
            }
            Schema::Union(options) => options
                .iter()
                .any(|o| o.optout() == Some("optional"))
                .then_some("optional"),
            _ => None,
        }
    }

    /// Literal values of a discriminator field.
    fn values(&self) -> Option<Vec<Value>> {
        match self {
            Schema::Literal(values) => Some(values.clone()),
            Schema::Enum(values) => Some(values.iter().map(|v| Value::from(*v)).collect()),
            Schema::Default(inner, _)
            | Schema::Refine(inner, _)
            | Schema::SuperRefine(inner, _) => inner.values(),
            _ => None,
        }
    }

    /// The object shape, for discriminator lookup and `MouseMoveTargets` keys.
    pub fn shape(&self) -> Option<&[(&'static str, Schema)]> {
        match self {
            Schema::Object { shape, .. } => Some(shape),
            _ => None,
        }
    }

    /// `schema.parse`: parsed output or every issue.
    pub fn parse(&self, value: &Value) -> Result<Value, Vec<Issue>> {
        let payload = self.run(Some(value));
        if payload.issues.is_empty() {
            Ok(payload.value.unwrap_or(Value::Null))
        } else {
            Err(payload.issues)
        }
    }

    /// Whether `safeParse` succeeds.
    pub fn accepts(&self, value: &Value) -> bool {
        self.run(Some(value)).issues.is_empty()
    }

    /// `_zod.run` on one value (`None` is `undefined`).
    pub fn run(&self, value: Option<&Value>) -> Payload {
        match self {
            Schema::Str(checks) => {
                let mut issues = Vec::new();
                let text = match value {
                    Some(Value::String(text)) => Some(text.as_str()),
                    _ => {
                        issues.push(invalid_type("string", value));
                        None
                    }
                };
                let mut is_aborted = !issues.is_empty();
                for check in checks {
                    let start = issues.len();
                    match check {
                        StrCheck::Min(_) | StrCheck::Max(_) => {
                            // Length checks carry `when`: they run after an implicit abort on any value with a length.
                            if explicitly_aborted(&issues) {
                                continue;
                            }
                            // `when`: any value whose `length` is not undefined; the origin
                            // is `unknown` for objects carrying a `length` key.
                            let (length, origin) = match value {
                                Some(Value::String(t)) => {
                                    (t.encode_utf16().count() as f64, "string")
                                }
                                Some(Value::Array(items)) => (items.len() as f64, "array"),
                                Some(Value::Object(object)) => match object.get("length") {
                                    Some(length) => (js_to_number(length), "unknown"),
                                    None => continue,
                                },
                                _ => continue,
                            };
                            // JavaScript comparisons: NaN fails both `>=` and `<=`.
                            match check {
                                StrCheck::Min(min) if !(length >= *min as f64) => {
                                    issues.push(Issue::new(
                                        IssueKind::TooSmall {
                                            origin: origin.into(),
                                            minimum: *min as f64,
                                            inclusive: true,
                                        },
                                        Some(true),
                                    ))
                                }
                                StrCheck::Max(max) if !(length <= *max as f64) => {
                                    issues.push(Issue::new(
                                        IssueKind::TooBig {
                                            origin: origin.into(),
                                            maximum: *max as f64,
                                            inclusive: true,
                                        },
                                        Some(true),
                                    ))
                                }
                                _ => {}
                            }
                        }
                        StrCheck::Regex(regex, pattern) => {
                            if is_aborted {
                                continue;
                            }
                            if !regex.is_match(text.unwrap_or_default()) {
                                issues.push(Issue::new(
                                    IssueKind::InvalidFormat {
                                        pattern: pattern.clone(),
                                    },
                                    Some(true),
                                ));
                            }
                        }
                        StrCheck::Refine(test, message) => {
                            if is_aborted {
                                continue;
                            }
                            if !test(text.unwrap_or_default()) {
                                issues.push(Issue::new(
                                    IssueKind::Custom {
                                        message: (*message).into(),
                                    },
                                    Some(true),
                                ));
                            }
                        }
                    }
                    if !is_aborted && issues.len() > start {
                        is_aborted = aborted(&issues, start);
                    }
                }
                Payload {
                    value: value.cloned(),
                    issues,
                }
            }
            Schema::Num(checks) => {
                let number = match value {
                    Some(Value::Number(n)) => n.as_f64(),
                    _ => None,
                };
                let Some(number) = number else {
                    return Payload {
                        value: value.cloned(),
                        issues: vec![invalid_type("number", value)],
                    };
                };
                let mut issues = Vec::new();
                for check in checks {
                    if aborted(&issues, 0) {
                        break;
                    }
                    match check {
                        NumCheck::Int => {
                            if number.fract() != 0.0 {
                                issues.push(Issue::new(
                                    IssueKind::InvalidType {
                                        expected: "int".into(),
                                        received: "number".into(),
                                    },
                                    Some(false),
                                ));
                            } else if number.abs() > 9_007_199_254_740_991.0 {
                                issues.push(Issue::new(
                                    if number > 0.0 {
                                        IssueKind::TooBig {
                                            origin: "int".into(),
                                            maximum: 9_007_199_254_740_991.0,
                                            inclusive: true,
                                        }
                                    } else {
                                        IssueKind::TooSmall {
                                            origin: "int".into(),
                                            minimum: -9_007_199_254_740_991.0,
                                            inclusive: true,
                                        }
                                    },
                                    Some(true),
                                ));
                            }
                        }
                        NumCheck::Gt(min, inclusive) => {
                            let ok = if *inclusive {
                                number >= *min
                            } else {
                                number > *min
                            };
                            if !ok {
                                issues.push(Issue::new(
                                    IssueKind::TooSmall {
                                        origin: "number".into(),
                                        minimum: *min,
                                        inclusive: *inclusive,
                                    },
                                    Some(true),
                                ));
                            }
                        }
                        NumCheck::Lt(max, inclusive) => {
                            let ok = if *inclusive {
                                number <= *max
                            } else {
                                number < *max
                            };
                            if !ok {
                                issues.push(Issue::new(
                                    IssueKind::TooBig {
                                        origin: "number".into(),
                                        maximum: *max,
                                        inclusive: *inclusive,
                                    },
                                    Some(true),
                                ));
                            }
                        }
                        NumCheck::MultipleOf(step) => {
                            if float_safe_remainder(number, *step) != 0.0 {
                                issues.push(Issue::new(
                                    IssueKind::NotMultipleOf { divisor: *step },
                                    Some(true),
                                ));
                            }
                        }
                    }
                }
                Payload {
                    value: value.cloned(),
                    issues,
                }
            }
            Schema::Bool => simple(value, matches!(value, Some(Value::Bool(_))), "boolean"),
            Schema::Null => simple(value, matches!(value, Some(Value::Null)), "null"),
            Schema::Literal(values) => {
                let ok = value.is_some_and(|v| values.iter().any(|allowed| same_value(allowed, v)));
                enumerated(value, ok, values.clone())
            }
            Schema::Enum(values) => {
                let ok = matches!(value, Some(Value::String(t)) if values.contains(&t.as_str()));
                enumerated(value, ok, values.iter().map(|v| Value::from(*v)).collect())
            }
            Schema::Optional(inner) => match value {
                None if inner.optin() != Some("defaulted") => Payload {
                    value: None,
                    issues: Vec::new(),
                },
                None => {
                    let result = inner.run(None);
                    if result.issues.is_empty() {
                        result
                    } else {
                        Payload {
                            value: None,
                            issues: Vec::new(),
                        }
                    }
                }
                Some(_) => inner.run(value),
            },
            Schema::Nullable(inner) => match value {
                Some(Value::Null) => Payload {
                    value: Some(Value::Null),
                    issues: Vec::new(),
                },
                _ => inner.run(value),
            },
            Schema::Default(inner, default) => match value {
                None => Payload {
                    value: Some(default.clone()),
                    issues: Vec::new(),
                },
                Some(_) => {
                    let mut result = inner.run(value);
                    if result.value.is_none() {
                        result.value = Some(default.clone());
                    }
                    result
                }
            },
            Schema::Array(element) => {
                let Some(Value::Array(items)) = value else {
                    return Payload {
                        value: value.cloned(),
                        issues: vec![invalid_type("array", value)],
                    };
                };
                let mut out = Vec::with_capacity(items.len());
                let mut issues = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    let result = element.run(Some(item));
                    issues.extend(prefix(PathKey::Index(index), result.issues));
                    out.push(result.value.unwrap_or(Value::Null));
                }
                Payload {
                    value: Some(Value::Array(out)),
                    issues,
                }
            }
            Schema::Tuple(items) => {
                let Some(Value::Array(input)) = value else {
                    return Payload {
                        value: value.cloned(),
                        issues: vec![invalid_type("tuple", value)],
                    };
                };
                let mut issues = Vec::new();
                if input.len() < items.len() {
                    issues.push(Issue::new(
                        IssueKind::TooSmall {
                            origin: "array".into(),
                            minimum: items.len() as f64,
                            inclusive: true,
                        },
                        None,
                    ));
                    return Payload {
                        value: value.cloned(),
                        issues,
                    };
                }
                if input.len() > items.len() {
                    issues.push(Issue::new(
                        IssueKind::TooBig {
                            origin: "array".into(),
                            maximum: items.len() as f64,
                            inclusive: true,
                        },
                        None,
                    ));
                }
                let mut out = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    let result = item.run(input.get(index));
                    issues.extend(prefix(PathKey::Index(index), result.issues));
                    out.push(result.value.unwrap_or(Value::Null));
                }
                Payload {
                    value: Some(Value::Array(out)),
                    issues,
                }
            }
            Schema::Object { shape, strict } => {
                let Some(Value::Object(input)) = value else {
                    return Payload {
                        value: value.cloned(),
                        issues: vec![invalid_type("object", value)],
                    };
                };
                let mut out = Map::new();
                let mut issues = Vec::new();
                for (key, field) in shape {
                    let present = input.get(*key);
                    let result = field.run(present);
                    let optin = field.optin();
                    let optional_out = field.optout() == Some("optional");
                    if present.is_none() && optional_out && optin == Some("optional") {
                        continue;
                    }
                    if !result.issues.is_empty() {
                        if optin.is_some() && optional_out && present.is_none() {
                            continue;
                        }
                        issues.extend(prefix(PathKey::Key((*key).into()), result.issues.clone()));
                    }
                    if present.is_none() && optin.is_none() {
                        if result.issues.is_empty() {
                            let mut issue = invalid_type("nonoptional", None);
                            issue.path = vec![PathKey::Key((*key).into())];
                            issues.push(issue);
                        }
                        continue;
                    }
                    if let Some(parsed) = result.value {
                        out.insert((*key).into(), parsed);
                    }
                }
                if *strict {
                    let keys: Vec<String> = input
                        .keys()
                        .filter(|key| !shape.iter().any(|(name, _)| name == key))
                        .cloned()
                        .collect();
                    if !keys.is_empty() {
                        issues.push(Issue::new(IssueKind::UnrecognizedKeys { keys }, Some(true)));
                    }
                }
                Payload {
                    value: Some(Value::Object(out)),
                    issues,
                }
            }
            Schema::Union(options) => {
                if options.len() == 1 {
                    return options[0].run(value);
                }
                let mut results = Vec::new();
                for option in options {
                    let result = option.run(value);
                    if result.issues.is_empty() {
                        return result;
                    }
                    results.push(result);
                }
                let mut nonaborted = results.iter().filter(|r| !aborted(&r.issues, 0));
                if let (Some(_), None) = (nonaborted.next(), nonaborted.next()) {
                    let index = results
                        .iter()
                        .position(|r| !aborted(&r.issues, 0))
                        .expect("one nonaborted");
                    return results.swap_remove(index);
                }
                Payload {
                    value: value.cloned(),
                    issues: vec![Issue::new(
                        IssueKind::InvalidUnion {
                            errors: results.into_iter().map(|r| r.issues).collect(),
                            options: Vec::new(),
                        },
                        None,
                    )],
                }
            }
            Schema::Discriminated { key, options } => {
                let Some(Value::Object(input)) = value else {
                    return Payload {
                        value: value.cloned(),
                        issues: vec![invalid_type("object", value)],
                    };
                };
                let found = input.get(*key);
                let mut names = Vec::new();
                for option in options {
                    let field = option
                        .shape()
                        .and_then(|shape| shape.iter().find(|(name, _)| name == key))
                        .and_then(|(_, field)| field.values())
                        .unwrap_or_default();
                    if found.is_some_and(|v| field.iter().any(|allowed| same_value(allowed, v))) {
                        return option.run(value);
                    }
                    names.extend(field.iter().cloned());
                }
                let mut issue = Issue::new(
                    IssueKind::InvalidUnion {
                        errors: Vec::new(),
                        options: names,
                    },
                    None,
                );
                issue.path = vec![PathKey::Key((*key).into())];
                Payload {
                    value: value.cloned(),
                    issues: vec![issue],
                }
            }
            Schema::Record(key_schema, value_schema) => {
                let Some(Value::Object(input)) = value else {
                    return Payload {
                        value: value.cloned(),
                        issues: vec![invalid_type("record", value)],
                    };
                };
                let mut out = Map::new();
                let mut issues = Vec::new();
                for (key, item) in input {
                    if key == "__proto__" {
                        continue;
                    }
                    let key_issues = key_schema.run(Some(&Value::String(key.clone()))).issues;
                    if !key_issues.is_empty() {
                        let mut issue =
                            Issue::new(IssueKind::InvalidKey { issues: key_issues }, None);
                        issue.path = vec![PathKey::Key(key.clone())];
                        issues.push(issue);
                        continue;
                    }
                    let result = value_schema.run(Some(item));
                    issues.extend(prefix(PathKey::Key(key.clone()), result.issues));
                    out.insert(key.clone(), result.value.unwrap_or(Value::Null));
                }
                Payload {
                    value: Some(Value::Object(out)),
                    issues,
                }
            }
            Schema::Intersection(left, right) => {
                let left = left.run(value);
                let right = right.run(value);
                let mut issues = left.issues;
                issues.extend(right.issues);
                let merged = match (left.value, right.value) {
                    (Some(Value::Object(mut a)), Some(Value::Object(b))) => {
                        for (key, v) in b {
                            a.insert(key, v);
                        }
                        Some(Value::Object(a))
                    }
                    (a, _) => a,
                };
                Payload {
                    value: merged,
                    issues,
                }
            }
            Schema::Json => match value {
                Some(_) => Payload {
                    value: value.cloned(),
                    issues: Vec::new(),
                },
                None => Payload {
                    value: None,
                    issues: vec![Issue::new(
                        IssueKind::InvalidUnion {
                            errors: ["string", "number", "boolean", "null", "array", "record"]
                                .iter()
                                .map(|expected| vec![invalid_type(expected, None)])
                                .collect(),
                            options: Vec::new(),
                        },
                        None,
                    )],
                },
            },
            Schema::Refine(inner, test) => {
                let mut result = inner.run(value);
                if !aborted(&result.issues, 0) {
                    if let Some(message) = result.value.as_ref().and_then(test) {
                        result
                            .issues
                            .push(Issue::new(IssueKind::Custom { message }, Some(true)));
                    }
                }
                result
            }
            Schema::SuperRefine(inner, test) => {
                let mut result = inner.run(value);
                if !aborted(&result.issues, 0) {
                    let messages = result.value.as_ref().map(test).unwrap_or_default();
                    result.issues.extend(
                        messages
                            .into_iter()
                            .map(|message| Issue::new(IssueKind::Custom { message }, Some(true))),
                    );
                }
                result
            }
        }
    }
}

fn same_value(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        _ => a == b,
    }
}

fn simple(value: Option<&Value>, ok: bool, expected: &str) -> Payload {
    Payload {
        value: value.cloned(),
        issues: if ok {
            Vec::new()
        } else {
            vec![invalid_type(expected, value)]
        },
    }
}

fn enumerated(value: Option<&Value>, ok: bool, values: Vec<Value>) -> Payload {
    Payload {
        value: value.cloned(),
        issues: if ok {
            Vec::new()
        } else {
            vec![Issue::new(IssueKind::InvalidValue { values }, None)]
        },
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // Recorded with node: `Number(value)`.
    #[test]
    fn length_coercion_follows_number() {
        let nan = f64::NAN;
        for (value, expected) in [
            (json!("0x1"), 1.0),
            (json!("0b11"), 3.0),
            (json!("0o7"), 7.0),
            (json!(" 12 "), 12.0),
            (json!("1e3"), 1000.0),
            (json!(".5"), 0.5),
            (json!("5."), 5.0),
            (json!("+5"), 5.0),
            (json!("-0x1"), nan),
            (json!("inf"), nan),
            (json!("Infinity"), f64::INFINITY),
            (json!("-Infinity"), f64::NEG_INFINITY),
            (json!("nan"), nan),
            (json!("1_0"), nan),
            (json!("0x"), nan),
            (json!("1e"), nan),
            (json!("\u{a0}12"), 12.0),
            (json!([true]), nan),
            (json!([null]), 0.0),
            (json!([[]]), 0.0),
            (json!(["0x10"]), 16.0),
            (json!([1, 2]), nan),
            (json!([[3]]), 3.0),
            (json!("+.5e-1"), 0.05),
            (json!("infinity"), nan),
        ] {
            let actual = js_to_number(&value);
            assert!(
                actual == expected || (actual.is_nan() && expected.is_nan()),
                "{value}: {actual}"
            );
        }
    }

    // Recorded from zod 4: `invalid_key` keeps the key schema's issues.
    #[test]
    fn record_key_issues_keep_the_key_schema_issues() {
        let issues = z::record(z::min1(), z::array(z::min1()))
            .parse(&json!({"": ["a"], "b": [""]}))
            .unwrap_err();
        assert_eq!(
            issues_json(&issues),
            json!([{"code":"invalid_key","origin":"record","issues":[{"origin":"string","code":"too_small","minimum":1,"inclusive":true,"path":[],"message":"Too small: expected string to have >=1 characters"}],"path":[""],"message":"Invalid key in record"},{"origin":"string","code":"too_small","minimum":1,"inclusive":true,"path":["b",0],"message":"Too small: expected string to have >=1 characters"}])
        );
    }
}
