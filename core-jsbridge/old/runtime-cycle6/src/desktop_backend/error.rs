//! A retained failure value for desktop availability, Host diagnostics and crash reports.
//! Local graph indices preserve cycles without reference cycles or recursive JSON destruction.
mod composition;
mod contract;
mod diagnostic;
mod inspect;
mod native;
mod startup_boundary;
use crate::wire::{JsonKind, WireText};
use crate::wire_json::WireJson;
pub use composition::*;
use serde::Deserialize;
use serde_json::value::RawValue;
use std::{collections::HashSet, fmt, sync::Arc};

type Units = Vec<u16>;
fn units(s: &str) -> Units {
    s.encode_utf16().collect()
}
fn symbol(description: &Option<WireText>) -> Units {
    let mut result = units("Symbol(");
    if let Some(s) = description {
        result.extend_from_slice(&s.0);
    }
    result.push(41);
    result
}
fn text(s: &str) -> BackendFailure {
    BackendFailure::string(WireText::from(s))
}
#[derive(Clone, Debug)]
enum Link {
    Local(usize),
    External(BackendFailure),
}
#[derive(Clone, Debug)]
struct ErrorData {
    class: String,
    name: WireText,
    message: WireText,
    stack: Option<WireText>,
    cause: Option<Link>,
    errors: Option<Link>,
    fields: Vec<(WireText, Link)>,
    startup: Option<StartupData>,
    host: Option<Option<WireText>>,
}
#[derive(Clone, Debug)]
struct StartupData {
    path: Option<WireText>,
    entries: BackendFailure,
    composition: Option<StartupComposition>,
}
#[derive(Clone, Debug)]
enum Node {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    Text(WireText),
    BigInt(String),
    Symbol(Option<WireText>),
    Array(Vec<Link>),
    Object(Vec<(WireText, Link)>),
    Error(Box<ErrorData>),
}

#[derive(Clone)]
pub struct BackendFailure {
    nodes: Arc<Vec<Node>>,
    index: usize,
}
impl fmt::Debug for BackendFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("BackendFailure")
            .field(&self.message_string())
            .finish()
    }
}
impl fmt::Display for BackendFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message_string())
    }
}
impl std::error::Error for BackendFailure {}

/// An observed structured error. Stack text is optional and supplied by its actual owner.
#[derive(Clone, Debug)]
pub struct ErrorObservation {
    pub class: String,
    pub name: WireText,
    pub message: WireText,
    pub stack: Option<WireText>,
    pub cause: Option<BackendFailure>,
    pub properties: Vec<(WireText, BackendFailure)>,
}
/// Index-based representation for conveyed references, including aggregate causes which point back to their owner.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Observation {
    Undefined,
    Null,
    Bool {
        value: bool,
    },
    Number {
        value: f64,
    },
    Text {
        value: WireText,
    },
    BigInt {
        value: String,
    },
    Symbol {
        description: Option<WireText>,
    },
    Array {
        items: Vec<usize>,
    },
    Object {
        properties: Vec<(WireText, usize)>,
    },
    Error {
        class: String,
        name: WireText,
        message: WireText,
        stack: Option<WireText>,
        cause: Option<usize>,
        errors: Option<usize>,
        #[serde(default)]
        properties: Vec<(WireText, usize)>,
    },
}

fn ordered_fields(items: impl IntoIterator<Item = (WireText, Link)>) -> Vec<(WireText, Link)> {
    let mut map = crate::wire::WireMap::default();
    for (key, value) in items {
        map.insert(key, value);
    }
    map.entries()
        .into_iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}
impl ErrorData {
    fn enumerable(&self, key: &str) -> Option<&Link> {
        self.fields
            .iter()
            .find(|(name, _)| name.0.iter().copied().eq(key.encode_utf16()))
            .map(|(_, link)| link)
    }
    fn set_fields(&mut self, fields: impl IntoIterator<Item = (WireText, Link)>) {
        self.fields = ordered_fields(fields);
        if let Some(link) = self.enumerable("cause") {
            self.cause = Some(link.clone());
        }
        if let Some(link) = self.enumerable("errors") {
            self.errors = Some(link.clone());
        }
    }
    fn new(class: &str, name: WireText, message: WireText) -> Self {
        Self {
            class: class.into(),
            name,
            message,
            stack: None,
            cause: None,
            errors: None,
            fields: vec![],
            startup: None,
            host: None,
        }
    }
}
impl BackendFailure {
    fn standalone(node: Node) -> Self {
        Self {
            nodes: Arc::new(vec![node]),
            index: 0,
        }
    }
    fn node(&self) -> &Node {
        &self.nodes[self.index]
    }
    fn edge(&self, link: &Link) -> Self {
        match link {
            Link::Local(index) => Self {
                nodes: self.nodes.clone(),
                index: *index,
            },
            Link::External(v) => v.clone(),
        }
    }
    fn id(&self) -> (usize, usize) {
        (Arc::as_ptr(&self.nodes) as usize, self.index)
    }
    pub fn undefined() -> Self {
        Self::standalone(Node::Undefined)
    }
    pub fn null() -> Self {
        Self::standalone(Node::Null)
    }
    pub fn boolean(v: bool) -> Self {
        Self::standalone(Node::Bool(v))
    }
    pub fn number(v: f64) -> Self {
        Self::standalone(Node::Number(v))
    }
    pub fn string(v: WireText) -> Self {
        Self::standalone(Node::Text(v))
    }
    pub fn array(items: Vec<Self>) -> Self {
        Self::standalone(Node::Array(items.into_iter().map(Link::External).collect()))
    }
    pub fn object(items: Vec<(&str, Self)>) -> Self {
        Self::standalone(Node::Object(ordered_fields(
            items
                .into_iter()
                .map(|(k, v)| (WireText::from(k), Link::External(v))),
        )))
    }
    pub fn error(message: impl Into<String>) -> Self {
        Self::standalone(Node::Error(Box::new(ErrorData::new(
            "Error",
            WireText::from("Error"),
            WireText(units(&message.into())),
        ))))
    }
    pub fn observed(o: ErrorObservation) -> Self {
        let mut e = ErrorData::new(&o.class, o.name, o.message);
        e.stack = o.stack;
        e.cause = o.cause.map(Link::External);
        e.set_fields(
            o.properties
                .into_iter()
                .map(|(k, v)| (k, Link::External(v))),
        );
        Self::standalone(Node::Error(Box::new(e)))
    }
    pub fn with_cause(message: impl Into<String>, cause: Self) -> Self {
        Self::observed(ErrorObservation {
            class: "Error".into(),
            name: WireText::from("Error"),
            message: WireText(units(&message.into())),
            stack: None,
            cause: Some(cause),
            properties: vec![],
        })
    }
    pub fn aggregate(message: impl Into<String>, members: Vec<Self>) -> Self {
        let mut e = ErrorData::new(
            "AggregateError",
            WireText::from("AggregateError"),
            WireText(units(&message.into())),
        );
        e.errors = Some(Link::External(Self::array(members)));
        Self::standalone(Node::Error(Box::new(e)))
    }
    pub fn startup(
        message: WireText,
        entries: Vec<StartupEntry>,
        configuration_path: Option<WireText>,
        composition: Option<StartupComposition>,
    ) -> Self {
        let mut e = ErrorData::new("StartupError", WireText::from("Error"), message);
        let failures = entries
            .iter()
            .filter_map(|entry| match &entry.outcome {
                StartupOutcome::Failed { error, .. } => Some(error.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        if !failures.is_empty() {
            e.cause = Some(Link::External(Self::aggregate(
                contract::ACTIVATION_FAILURES,
                failures,
            )));
        }
        e.startup = Some(StartupData {
            path: configuration_path,
            entries: Self::array(entries.iter().map(StartupEntry::as_value).collect()),
            composition,
        });
        Self::standalone(Node::Error(Box::new(e)))
    }
    pub fn try_host_fatal(cause: Self) -> Result<Self, &'static str> {
        let message = match cause.node() {
            Node::Error(e) => e.message.clone(),
            _ => cause.try_desktop_message()?,
        };
        Ok(Self::host_reported(
            message,
            Some(cause.format_fatal_diagnostic()),
        ))
    }
    pub fn host_fatal(cause: Self) -> Self {
        // A thrown JS coercion prevents the original Host from producing an IPC fatal event.
        Self::try_host_fatal(cause).unwrap_or_else(Self::error)
    }
    pub fn host_reported(message: WireText, diagnostic: Option<WireText>) -> Self {
        let mut e = ErrorData::new("DesktopHostFatalError", WireText::from("Error"), message);
        e.host = Some(diagnostic);
        Self::standalone(Node::Error(Box::new(e)))
    }
    pub fn host_diagnostic(&self) -> Option<WireText> {
        if let Node::Error(e) = self.node() {
            e.host.clone().flatten()
        } else {
            None
        }
    }
    /// Reconstruct only data and references. No dynamic getters or code are invoked.
    pub fn from_observations(values: Vec<Observation>, root: usize) -> Result<Self, String> {
        let n = values.len();
        if root >= n {
            return Err("invalid diagnostic root".into());
        }
        let link = |i: usize| {
            if i < n {
                Ok(Link::Local(i))
            } else {
                Err("invalid diagnostic reference".to_owned())
            }
        };
        let fields = |p: Vec<(WireText, usize)>| {
            p.into_iter()
                .map(|(k, i)| Ok((k, link(i)?)))
                .collect::<Result<Vec<_>, String>>()
        };
        let mut nodes = Vec::with_capacity(n);
        for v in values {
            nodes.push(match v {
                Observation::Undefined => Node::Undefined,
                Observation::Null => Node::Null,
                Observation::Bool { value } => Node::Bool(value),
                Observation::Text { value } => Node::Text(value),
                Observation::BigInt { value } => {
                    let digits = value.strip_prefix('-').unwrap_or(&value);
                    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                        return Err("invalid diagnostic bigint".into());
                    }
                    let digits = digits.trim_start_matches('0');
                    Node::BigInt(if digits.is_empty() {
                        "0".into()
                    } else if value.starts_with('-') {
                        format!("-{digits}")
                    } else {
                        digits.into()
                    })
                }
                Observation::Symbol { description } => Node::Symbol(description),
                Observation::Number { value } => Node::Number(value),
                Observation::Array { items } => {
                    Node::Array(items.into_iter().map(link).collect::<Result<_, _>>()?)
                }
                Observation::Object { properties } => {
                    Node::Object(ordered_fields(fields(properties)?))
                }
                Observation::Error {
                    class,
                    name,
                    message,
                    stack,
                    cause,
                    errors,
                    properties,
                } => {
                    let mut e = ErrorData::new(&class, name, message);
                    e.stack = stack;
                    e.cause = cause.map(link).transpose()?;
                    e.errors = errors.map(link).transpose()?;
                    e.set_fields(fields(properties)?);
                    Node::Error(Box::new(e))
                }
            });
        }
        Ok(Self {
            nodes: Arc::new(nodes),
            index: root,
        })
    }
    pub fn from_json(raw: &RawValue) -> Result<Self, String> {
        let document = WireJson::from_raw(raw)?;
        let mut stack = vec![(0, document.root())];
        let mut nodes = vec![Node::Undefined];
        while let Some((index, v)) = stack.pop() {
            // Children share the source document lifetime. Allocate all returned handles into one arena.
            let value = match v.kind() {
                JsonKind::Null => Node::Null,
                JsonKind::Bool => Node::Bool(v.boolean().unwrap()),
                JsonKind::Number => Node::Number(v.number().unwrap()),
                JsonKind::Text => Node::Text(v.text().unwrap().clone()),
                JsonKind::Array => {
                    let mut edges = Vec::new();
                    for child in v.items().unwrap() {
                        let next = nodes.len();
                        nodes.push(Node::Undefined);
                        stack.push((next, child));
                        edges.push(Link::Local(next));
                    }
                    Node::Array(edges)
                }
                JsonKind::Object => {
                    let mut fields = vec![];
                    for key in v.keys().unwrap() {
                        let next = nodes.len();
                        nodes.push(Node::Undefined);
                        stack.push((next, v.field(&key.0).unwrap()));
                        fields.push((key.clone(), Link::Local(next)));
                    }
                    Node::Object(fields)
                }
            };
            nodes[index] = value;
        }
        Ok(Self {
            nodes: Arc::new(nodes),
            index: 0,
        })
    }
    pub fn same_value(&self, r: &Self) -> bool {
        match (self.node(), r.node()) {
            (Node::Null, Node::Null) | (Node::Undefined, Node::Undefined) => true,
            (Node::Number(a), Node::Number(b)) => a == b,
            (Node::Bool(a), Node::Bool(b)) => a == b,
            (Node::Text(a), Node::Text(b)) => a == b,
            (Node::BigInt(a), Node::BigInt(b)) => a == b,
            _ => self.id() == r.id(),
        }
    }
    pub fn try_desktop_message(&self) -> Result<WireText, &'static str> {
        enum Step {
            Visit(BackendFailure, bool),
            End((usize, usize)),
            Sep(u16),
        }
        let mut pending = vec![Step::Visit(self.clone(), false)];
        let mut active = HashSet::new();
        let mut out = Vec::new();
        while let Some(step) = pending.pop() {
            match step {
                Step::Sep(c) => out.push(c),
                Step::End(id) => {
                    active.remove(&id);
                }
                Step::Visit(v, array_item) => match v.node() {
                    Node::Error(e) => {
                        out.extend_from_slice(&e.message.0);
                        if !array_item && e.class == "AggregateError" {
                            if let Some(items) = &e.errors {
                                let array = v.edge(items);
                                if let Node::Array(members) = array.node() {
                                    if !active.insert(v.id()) {
                                        return Err("Maximum call stack size exceeded");
                                    }
                                    pending.push(Step::End(v.id()));
                                    for member in members.iter().rev() {
                                        pending.push(Step::Visit(array.edge(member), false));
                                        pending.push(Step::Sep(10));
                                    }
                                }
                            }
                        } else if array_item {
                            out.truncate(out.len() - e.message.0.len());
                            out.extend(inspect::error_string(e));
                        }
                    }
                    Node::Array(items) => {
                        if !active.insert(v.id()) {
                            continue;
                        }
                        pending.push(Step::End(v.id()));
                        for (i, item) in items.iter().enumerate().rev() {
                            pending.push(Step::Visit(v.edge(item), true));
                            if i > 0 {
                                pending.push(Step::Sep(44));
                            }
                        }
                    }
                    Node::Text(s) => out.extend_from_slice(&s.0),
                    Node::BigInt(n) => out.extend(units(n)),
                    Node::Symbol(_) if array_item => {
                        return Err("Cannot convert a Symbol value to a string")
                    }
                    Node::Symbol(s) => out.extend(symbol(s)),
                    Node::Null if !array_item => out.extend(units("null")),
                    Node::Undefined if !array_item => out.extend(units("undefined")),
                    Node::Null | Node::Undefined => (),
                    Node::Bool(b) => out.extend(units(if *b { "true" } else { "false" })),
                    Node::Number(n) => out.extend(units(&crate::scalar_ops::number_text(*n))),
                    Node::Object(fields) => {
                        if fields.iter().any(|(key, _)| key.0 == units("toString")) {
                            return Err("Cannot convert object to primitive value");
                        }
                        out.extend(units("[object Object]"));
                    }
                },
            }
        }
        Ok(WireText(out))
    }
    pub fn try_desktop_state_message(&self) -> Result<WireText, Self> {
        self.try_desktop_message().map_err(|message| {
            let class = if message == "Maximum call stack size exceeded" {
                "RangeError"
            } else {
                "TypeError"
            };
            Self::standalone(Node::Error(Box::new(ErrorData::new(
                class,
                WireText::from(class),
                WireText::from(message),
            ))))
        })
    }
    pub fn desktop_message(&self) -> WireText {
        self.try_desktop_message().unwrap_or_else(WireText::from)
    }
    pub fn message_string(&self) -> String {
        String::from_utf16_lossy(&self.desktop_message().0)
    }
}

#[cfg(test)]
mod tests;
