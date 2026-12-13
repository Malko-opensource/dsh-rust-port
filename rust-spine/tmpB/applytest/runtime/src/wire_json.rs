//! Parsed ECMAScript JSON. Nodes use indices so a deeply nested document can
//! be walked, cloned and dropped without consuming one Rust stack frame per level.
use crate::js_text;
use crate::wire::{JsonKind, WireMap, WireText};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::RawValue;

#[derive(Debug, Clone)]
enum Node {
    Null,
    Bool(bool),
    Number(f64),
    Text(WireText),
    Array(Vec<usize>),
    Object(WireMap<usize>),
}

#[derive(Debug, Clone)]
pub struct WireJson {
    nodes: Vec<Node>,
}

#[derive(Clone, Copy)]
pub struct JsonRef<'a> {
    doc: &'a WireJson,
    index: usize,
}

impl<'a> JsonRef<'a> {
    pub fn kind(self) -> JsonKind {
        match &self.doc.nodes[self.index] {
            Node::Null => JsonKind::Null,
            Node::Bool(_) => JsonKind::Bool,
            Node::Number(_) => JsonKind::Number,
            Node::Text(_) => JsonKind::Text,
            Node::Array(_) => JsonKind::Array,
            Node::Object(_) => JsonKind::Object,
        }
    }
    pub fn number(self) -> Option<f64> {
        if let Node::Number(n) = &self.doc.nodes[self.index] {
            Some(*n)
        } else {
            None
        }
    }
    pub fn text(self) -> Option<&'a WireText> {
        match &self.doc.nodes[self.index] {
            Node::Text(value) => Some(value),
            _ => None,
        }
    }
    pub fn boolean(self) -> Option<bool> {
        match &self.doc.nodes[self.index] {
            Node::Bool(value) => Some(*value),
            _ => None,
        }
    }
    pub fn keys(self) -> Option<Vec<&'a WireText>> {
        match &self.doc.nodes[self.index] {
            Node::Object(fields) => {
                Some(fields.entries().into_iter().map(|(key, _)| key).collect())
            }
            _ => None,
        }
    }
    pub fn items(self) -> Option<impl ExactSizeIterator<Item = Self> + DoubleEndedIterator + 'a> {
        let Node::Array(items) = &self.doc.nodes[self.index] else { return None };
        Some(items.iter().map(move |&index| Self { index, ..self }))
    }
    pub fn is_lossless(self) -> bool {
        let mut visit = vec![self.index];
        while let Some(index) = visit.pop() {
            match &self.doc.nodes[index] {
                Node::Number(n) if !n.is_finite() || *n == 0.0 && n.is_sign_negative() => {
                    return false
                }
                Node::Array(items) => visit.extend(items.iter().copied()),
                Node::Object(fields) => visit.extend(fields.values().copied()),
                _ => {}
            }
        }
        true
    }

    pub fn member(self, name: &str) -> Option<Self> {
        self.field(&name.encode_utf16().collect::<Vec<_>>())
    }
    pub fn field(self, key: &[u16]) -> Option<Self> {
        if let Node::Object(object) = &self.doc.nodes[self.index] {
            object.get(key).map(|&index| Self { index, ..self })
        } else {
            None
        }
    }
}

impl WireJson {
    pub fn root(&self) -> JsonRef<'_> {
        JsonRef {
            doc: self,
            index: 0,
        }
    }

    // RawValue has already validated delimiters, nesting and token syntax. Decode
    // only the semantic tokens here, preserving unpaired UTF-16 and binary64.
    pub fn from_raw(raw: &RawValue) -> Result<Self, String> {
        let source = raw.get();
        let bytes = source.as_bytes();
        let mut nodes: Vec<Node> = Vec::new();
        let mut parents: Vec<usize> = Vec::new();
        let mut key = None;
        let mut at = 0;
        while at < bytes.len() {
            let start = at;
            let ch = bytes[at];
            at += 1;
            let node = match ch {
                b' ' | b'\r' | b'\n' | b'\t' | b':' | b',' => continue,
                b']' | b'}' => {
                    parents.pop();
                    continue;
                }
                b'[' => Node::Array(Vec::new()),
                b'{' => Node::Object(WireMap::default()),
                b'n' => {
                    at += 3;
                    Node::Null
                }
                b't' => {
                    at += 3;
                    Node::Bool(true)
                }
                b'f' => {
                    at += 4;
                    Node::Bool(false)
                }
                b'"' => {
                    while bytes[at] != b'"' {
                        if bytes[at] == b'\\' {
                            at += 1;
                        }
                        at += 1;
                    }
                    at += 1;
                    let quoted = serde_json::from_str::<&RawValue>(&source[start..at])
                        .map_err(|e| e.to_string())?;
                    let text = WireText(js_text::from_json(quoted)?);
                    if key.is_none()
                        && parents
                            .last()
                            .is_some_and(|&i| matches!(nodes[i], Node::Object(_)))
                    {
                        key = Some(text);
                        continue;
                    }
                    Node::Text(text)
                }
                _ => {
                    while bytes.get(at).is_some_and(|&c| {
                        matches!(c, b'0'..=b'9' | b'.' | b'-' | b'+' | b'e' | b'E')
                    }) {
                        at += 1;
                    }
                    Node::Number(
                        source[start..at]
                            .parse::<f64>()
                            .map_err(|e| e.to_string())?,
                    )
                }
            };
            let index = nodes.len();
            if let Some(&parent) = parents.last() {
                match &mut nodes[parent] {
                    Node::Array(array) => array.push(index),
                    Node::Object(object) => {
                        object.insert(key.take().expect("validated object key"), index);
                    }
                    _ => unreachable!("validated JSON container"),
                }
            }
            if matches!(node, Node::Array(_) | Node::Object(_)) {
                parents.push(index);
            }
            nodes.push(node);
        }
        Ok(Self { nodes })
    }

    pub fn is_lossless(&self) -> bool {
        self.root().is_lossless()
    }

    pub fn deep_equal(&self, other: &Self) -> bool {
        let mut pairs = vec![(0, 0)];
        while let Some((a, b)) = pairs.pop() {
            match (&self.nodes[a], &other.nodes[b]) {
                (Node::Null, Node::Null) => {}
                (Node::Bool(a), Node::Bool(b)) if a == b => {}
                (Node::Number(a), Node::Number(b)) if a == b => {}
                (Node::Text(a), Node::Text(b)) if a == b => {}
                (Node::Array(a), Node::Array(b)) if a.len() == b.len() => {
                    pairs.extend(a.iter().copied().zip(b.iter().copied()))
                }
                (Node::Object(a), Node::Object(b)) if a.len() == b.len() => {
                    for (key, &left) in a.entries() {
                        if let Some(&right) = b.get(&key.0) {
                            pairs.push((left, right));
                        } else {
                            // deepEqualJson uses JS "in". A parsed ordinary object inherits
                            // __proto__, whose value has no enumerable own properties.
                            let inherited_prototype = key
                                .0
                                .iter()
                                .copied()
                                .eq("__proto__".encode_utf16())
                                && matches!(&self.nodes[left], Node::Object(fields) if fields.is_empty());
                            if !inherited_prototype {
                                return false;
                            }
                        }
                    }
                }
                _ => return false,
            }
        }
        true
    }

    fn encode(&self) -> Result<Box<RawValue>, serde_json::Error> {
        self.encode_at(0)
    }
    fn encode_at(&self, root:usize) -> Result<Box<RawValue>, serde_json::Error> {
        enum Emit<'a> {
            Value(usize),
            Key(&'a WireText),
            Byte(char),
        }
        let mut out = String::new();
        let mut stack = vec![Emit::Value(root)];
        while let Some(item) = stack.pop() {
            match item {
                Emit::Byte(ch) => out.push(ch),
                Emit::Key(key) => {
                    out.push_str(js_text::to_json(&key.0)?.get());
                    out.push(':');
                }
                Emit::Value(index) => match &self.nodes[index] {
                    Node::Null => out.push_str("null"),
                    Node::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
                    Node::Text(text) => out.push_str(js_text::to_json(&text.0)?.get()),
                    Node::Number(n) if !n.is_finite() => out.push_str("null"),
                    Node::Number(n) if *n == 0.0 => out.push('0'),
                    // `JSON.stringify` number text (ask 45): `9`, not `9.0`.
                    Node::Number(n) => out.push_str(&crate::scalar_ops::number_text(*n)),
                    Node::Array(items) => {
                        out.push('[');
                        stack.push(Emit::Byte(']'));
                        for (i, &child) in items.iter().enumerate().rev() {
                            stack.push(Emit::Value(child));
                            if i > 0 {
                                stack.push(Emit::Byte(','));
                            }
                        }
                    }
                    Node::Object(fields) => {
                        out.push('{');
                        stack.push(Emit::Byte('}'));
                        for (i, (key, &child)) in fields.entries().into_iter().enumerate().rev() {
                            stack.push(Emit::Value(child));
                            stack.push(Emit::Key(key));
                            if i > 0 {
                                stack.push(Emit::Byte(','));
                            }
                        }
                    }
                },
            }
        }
        RawValue::from_string(out)
    }
}

impl<'de> Deserialize<'de> for WireJson {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = Box::<RawValue>::deserialize(d)?;
        Self::from_raw(&raw).map_err(serde::de::Error::custom)
    }
}

impl Serialize for JsonRef<'_> {
    fn serialize<S: Serializer>(&self, s:S) -> Result<S::Ok,S::Error> {
        self.doc.encode_at(self.index).map_err(serde::ser::Error::custom)?.serialize(s)
    }
}

impl Serialize for WireJson {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.encode()
            .map_err(serde::ser::Error::custom)?
            .serialize(s)
    }
}

// Input is compact, validated ECMAScript JSON in enumeration order. Format its
// tokens directly so strings with unpaired UTF-16 and large exponents survive.
pub(crate) fn pretty_object(object: &crate::wire::WireMap<Box<RawValue>>) -> String {
    let compact = serde_json::value::to_raw_value(object).expect("validated JSON object");
    let mut chars = compact.get().chars().peekable();
    let mut out = String::new();
    let mut depth = 0usize;
    let mut previous = ' ';
    let indent = |s: &mut String, d: usize| {
        s.push('\n');
        for _ in 0..d {
            s.push_str("  ");
        }
    };
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                out.push(ch);
                while let Some(c) = chars.next() {
                    out.push(c);
                    if c == '\\' {
                        out.push(chars.next().unwrap());
                    } else if c == '"' {
                        break;
                    }
                }
            }
            '{' | '[' => {
                out.push(ch);
                depth += 1;
                if !matches!(chars.peek(), Some('}' | ']')) {
                    indent(&mut out, depth);
                }
            }
            '}' | ']' => {
                depth -= 1;
                if !matches!(previous, '{' | '[') {
                    indent(&mut out, depth);
                }
                out.push(ch);
            }
            ',' => {
                out.push(ch);
                indent(&mut out, depth);
            }
            ':' => out.push_str(": "),
            '-' | '0'..='9' => {
                let mut number = String::from(ch);
                while chars
                    .peek()
                    .is_some_and(|c| matches!(c, '0'..='9' | '.' | 'e' | 'E' | '+' | '-'))
                {
                    number.push(chars.next().unwrap());
                }
                out.push_str(&crate::scalar_ops::number_text(
                    number.parse().expect("JSON number"),
                ));
            }
            _ => out.push(ch),
        }
        previous = ch;
    }
    out.push('\n');
    out
}


#[cfg(test)]
mod number_tests {
    use super::WireJson;
    use serde_json::value::RawValue;

    /// Ask 45: numbers are written as `JSON.stringify` writes them.
    #[test]
    fn numbers_round_trip_in_json_stringify_form() {
        let raw = RawValue::from_string(
            r#"{"a":9,"b":1.5,"c":-0,"d":1e21,"e":0.000001,"f":1e-7,"g":-12,"h":1e20}"#.into(),
        )
        .unwrap();
        let json = WireJson::from_raw(&raw).unwrap();
        assert_eq!(
            serde_json::to_string(&json).unwrap(),
            r#"{"a":9,"b":1.5,"c":0,"d":1e+21,"e":0.000001,"f":1e-7,"g":-12,"h":100000000000000000000}"#
        );
    }
}
