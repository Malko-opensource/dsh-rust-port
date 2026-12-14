//! The values an environment frame carries, and their `node:v8` encoding (`serialize`/`deserialize` of Node's
//! `DefaultSerializer`, wire format version 15, as Node 24.22.3 writes it).
//!
//! A [`JsGraph`] keeps what the structured clone keeps and JSON does not: `undefined`, `-0`, `NaN`, bigints, strings
//! with lone surrogates (UTF-16 [`JsString`]), holes, typed arrays (Node writes them as host objects, `\` + type index
//! + bytes), and object identity: every object lives once in [`JsGraph::heap`], so two references to one
//! `Uint8Array`, or a cycle, decode to the same [`JsValue::Ref`] and encode as a back-reference (`^`).
//!
//! The encoder writes the bytes V8 writes for the same value, with one choice V8 makes from the array's elements
//! kind: a packed array holding only numbers, one of them outside int32, is written as doubles throughout (`[1.5, 2]`),
//! as a literal of that shape is. Neither side recurses, so nesting has no fixed bound, as in Node.

use std::collections::HashMap;

/// A string as JavaScript holds it: UTF-16 code units, lone surrogates included.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct JsString(pub Vec<u16>);

impl JsString {
    /// The text, when it is well-formed UTF-16.
    pub fn as_string(&self) -> Option<String> {
        String::from_utf16(&self.0).ok()
    }

    /// The text with lone surrogates replaced (`String(value)` written out as UTF-8).
    pub fn to_string_lossy(&self) -> String {
        String::from_utf16_lossy(&self.0)
    }

    pub fn eq_str(&self, text: &str) -> bool {
        self.0.iter().copied().eq(text.encode_utf16())
    }
}

impl From<&str> for JsString {
    fn from(text: &str) -> Self {
        JsString(text.encode_utf16().collect())
    }
}

impl From<String> for JsString {
    fn from(text: String) -> Self {
        JsString::from(text.as_str())
    }
}

/// A bigint: sign and little-endian magnitude bytes without trailing zeros (zero is empty and not negative).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct JsBigInt {
    pub negative: bool,
    pub magnitude: Vec<u8>,
}

impl JsBigInt {
    pub fn new(negative: bool, mut magnitude: Vec<u8>) -> Self {
        while magnitude.last() == Some(&0) {
            magnitude.pop();
        }
        let negative = negative && !magnitude.is_empty();
        JsBigInt {
            negative,
            magnitude,
        }
    }

    pub fn from_i128(value: i128) -> Self {
        JsBigInt::new(value < 0, value.unsigned_abs().to_le_bytes().to_vec())
    }
}

/// A primitive, or a reference to an object in the graph's heap.
#[derive(Clone, Debug, PartialEq)]
pub enum JsValue {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    BigInt(JsBigInt),
    String(JsString),
    /// An index into [`JsGraph::heap`]; equal indices are the same object.
    Ref(usize),
}

/// The constructor an error decodes with (V8's prototype tags).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorPrototype {
    Error,
    EvalError,
    RangeError,
    ReferenceError,
    SyntaxError,
    TypeError,
    UriError,
}

/// Node's `arrayBufferViewTypes` index of a typed array or `DataView`; `Buffer` is 10.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewType(pub u32);

impl ViewType {
    pub const INT8: ViewType = ViewType(0);
    pub const UINT8: ViewType = ViewType(1);
    pub const UINT8_CLAMPED: ViewType = ViewType(2);
    pub const INT16: ViewType = ViewType(3);
    pub const UINT16: ViewType = ViewType(4);
    pub const INT32: ViewType = ViewType(5);
    pub const UINT32: ViewType = ViewType(6);
    pub const FLOAT32: ViewType = ViewType(7);
    pub const FLOAT64: ViewType = ViewType(8);
    pub const DATA_VIEW: ViewType = ViewType(9);
    pub const BUFFER: ViewType = ViewType(10);
    pub const BIG_INT64: ViewType = ViewType(11);
    pub const BIG_UINT64: ViewType = ViewType(12);
    pub const FLOAT16: ViewType = ViewType(13);

    /// `instanceof Uint8Array`: a `Uint8Array` or a `Buffer`.
    pub fn is_uint8_array(self) -> bool {
        self == ViewType::UINT8 || self == ViewType::BUFFER
    }
}

/// One object of a graph.
#[derive(Clone, Debug, PartialEq)]
pub enum JsHeap {
    /// A plain object's own enumerable properties, in property order.
    Object(Vec<(JsString, JsValue)>),
    /// A packed array, and its non-index properties.
    Array {
        items: Vec<JsValue>,
        properties: Vec<(JsString, JsValue)>,
    },
    /// An array with holes: its length, the present indices in ascending order, and its non-index properties.
    SparseArray {
        length: u32,
        items: Vec<(u32, JsValue)>,
        properties: Vec<(JsString, JsValue)>,
    },
    Date(f64),
    /// `source` and V8's flag bits (`g` 1, `i` 2, `m` 4, `y` 8, `u` 16, `s` 32, `l` 64, `d` 128, `v` 256).
    RegExp {
        source: JsString,
        flags: u32,
    },
    Map(Vec<(JsValue, JsValue)>),
    Set(Vec<JsValue>),
    ArrayBuffer(Vec<u8>),
    /// `new ArrayBuffer(length, { maxByteLength })`: its bytes and its maximum length.
    ResizableArrayBuffer {
        bytes: Vec<u8>,
        max_byte_length: u32,
    },
    /// A typed array or `DataView`, with the bytes it views.
    View {
        kind: ViewType,
        bytes: Vec<u8>,
    },
    Error {
        prototype: ErrorPrototype,
        message: Option<JsString>,
        stack: Option<JsString>,
        cause: Option<JsValue>,
    },
    /// `Object(primitive)`: a boxed number, string, boolean or bigint.
    Boxed(JsValue),
}

/// A value with the objects it reaches.
#[derive(Clone, Debug, PartialEq)]
pub struct JsGraph {
    pub heap: Vec<JsHeap>,
    pub root: JsValue,
}

impl Default for JsGraph {
    fn default() -> Self {
        JsGraph::primitive(JsValue::Undefined)
    }
}

impl JsGraph {
    /// A graph with no objects.
    pub fn primitive(root: JsValue) -> Self {
        JsGraph {
            heap: Vec::new(),
            root,
        }
    }

    /// Add an object and return the reference to it.
    pub fn alloc(&mut self, object: JsHeap) -> JsValue {
        self.heap.push(object);
        JsValue::Ref(self.heap.len() - 1)
    }

    /// The object a value refers to.
    pub fn object(&self, value: &JsValue) -> Option<&JsHeap> {
        match value {
            JsValue::Ref(index) => self.heap.get(*index),
            _ => None,
        }
    }

    /// The own property `key` of a plain object.
    pub fn property<'a>(&'a self, value: &JsValue, key: &str) -> Option<&'a JsValue> {
        match self.object(value)? {
            JsHeap::Object(properties) => properties
                .iter()
                .find(|(k, _)| k.eq_str(key))
                .map(|(_, v)| v),
            _ => None,
        }
    }

    /// A graph holding a JSON value as `JSON.parse` would make it (no sharing).
    pub fn from_json(value: &serde_json::Value) -> Self {
        let mut graph = JsGraph::default();
        graph.root = graph.add_json(value);
        graph
    }

    /// Add a JSON value's objects; returns the value.
    pub fn add_json(&mut self, value: &serde_json::Value) -> JsValue {
        use serde_json::Value;
        match value {
            Value::Null => JsValue::Null,
            Value::Bool(b) => JsValue::Bool(*b),
            Value::Number(n) => JsValue::Number(n.as_f64().unwrap_or(f64::NAN)),
            Value::String(s) => JsValue::String(s.as_str().into()),
            Value::Array(items) => {
                let items = items.iter().map(|v| self.add_json(v)).collect();
                self.alloc(JsHeap::Array {
                    items,
                    properties: Vec::new(),
                })
            }
            Value::Object(map) => {
                let mut properties: Vec<(JsString, JsValue)> = Vec::new();
                for (k, v) in map {
                    let v = self.add_json(v);
                    properties.push((k.as_str().into(), v));
                }
                // Integer-index keys come first, ascending, as in every JavaScript object.
                properties.sort_by_key(|(k, _)| array_index(k).map_or(u64::MAX, u64::from));
                self.alloc(JsHeap::Object(properties))
            }
        }
    }

    /// A graph of `value` (a value of this graph) and the objects it reaches, sharing preserved.
    pub fn extract(&self, value: &JsValue) -> JsGraph {
        let mut out = JsGraph::default();
        let mut moved: HashMap<usize, usize> = HashMap::new();
        out.root = self.copy_into(value, &mut out, &mut moved);
        out
    }

    /// Copy `value` and what it reaches from this graph into `target`; returns the value in `target`. Objects
    /// already in `moved` are shared, not copied again. Iterative, so nesting has no bound.
    pub fn copy_into(
        &self,
        value: &JsValue,
        target: &mut JsGraph,
        moved: &mut HashMap<usize, usize>,
    ) -> JsValue {
        let mut todo: Vec<usize> = Vec::new();
        let root = self.place(value, target, moved, &mut todo);
        while let Some(index) = todo.pop() {
            let mut put =
                |v: &JsValue, target: &mut JsGraph| self.place(v, target, moved, &mut todo);
            let copied = match &self.heap[index] {
                JsHeap::Object(properties) => JsHeap::Object(
                    properties
                        .iter()
                        .map(|(k, v)| (k.clone(), put(v, target)))
                        .collect(),
                ),
                JsHeap::Array { items, properties } => JsHeap::Array {
                    items: items.iter().map(|v| put(v, target)).collect(),
                    properties: properties
                        .iter()
                        .map(|(k, v)| (k.clone(), put(v, target)))
                        .collect(),
                },
                JsHeap::SparseArray {
                    length,
                    items,
                    properties,
                } => JsHeap::SparseArray {
                    length: *length,
                    items: items.iter().map(|(i, v)| (*i, put(v, target))).collect(),
                    properties: properties
                        .iter()
                        .map(|(k, v)| (k.clone(), put(v, target)))
                        .collect(),
                },
                JsHeap::Map(entries) => JsHeap::Map(
                    entries
                        .iter()
                        .map(|(k, v)| (put(k, target), put(v, target)))
                        .collect(),
                ),
                JsHeap::Set(items) => JsHeap::Set(items.iter().map(|v| put(v, target)).collect()),
                JsHeap::Error {
                    prototype,
                    message,
                    stack,
                    cause,
                } => JsHeap::Error {
                    prototype: *prototype,
                    message: message.clone(),
                    stack: stack.clone(),
                    cause: cause.as_ref().map(|c| put(c, target)),
                },
                other => other.clone(),
            };
            let slot = moved[&index];
            target.heap[slot] = copied;
        }
        root
    }

    /// `value` in `target`: a primitive as it is, an object by the slot it has or gets (filled in later).
    fn place(
        &self,
        value: &JsValue,
        target: &mut JsGraph,
        moved: &mut HashMap<usize, usize>,
        todo: &mut Vec<usize>,
    ) -> JsValue {
        let JsValue::Ref(index) = value else {
            return value.clone();
        };
        if let Some(done) = moved.get(index) {
            return JsValue::Ref(*done);
        }
        if self.heap.get(*index).is_none() {
            return JsValue::Undefined;
        }
        let slot = target.heap.len();
        target.heap.push(JsHeap::Boxed(JsValue::Undefined));
        moved.insert(*index, slot);
        todo.push(*index);
        JsValue::Ref(slot)
    }
}

/// The array index a key names (`0` to `2**32 - 2`), only in its canonical form (`ToString(ToUint32(key)) === key`):
/// decimal digits without a sign, a leading zero or anything else, so `"+1"`, `"01"` and `"1.0"` are plain keys.
pub fn array_index(key: &JsString) -> Option<u32> {
    let text = key.as_string()?;
    if text.is_empty()
        || text.len() > 10
        || !text.bytes().all(|b| b.is_ascii_digit())
        || (text.len() > 1 && text.starts_with('0'))
    {
        return None;
    }
    let n: u64 = text.parse().ok()?;
    (n <= 4_294_967_294).then_some(n as u32)
}

/// The format version written; versions 13 to 15 are read.
pub const VERSION: u32 = 15;

const DECODE_FAILED: &str = "Unable to deserialize cloned data.";
/// V8 13.6's `FixedArray::kMaxLength` (Node 24.22.3); a dense array declaring more is refused.
const MAX_ARRAY_LENGTH: usize = 134_217_728;
const BAD_VERSION: &str =
    "Unable to deserialize cloned data due to invalid or unsupported version.";

/// `v8.serialize(value)`.
pub fn serialize(graph: &JsGraph) -> Result<Vec<u8>, String> {
    let mut writer = Writer {
        out: vec![0xFF],
        ids: HashMap::new(),
        graph,
    };
    writer.varint(VERSION as u64);
    writer.run(&graph.root)?;
    Ok(writer.out)
}

struct Writer<'a> {
    out: Vec<u8>,
    ids: HashMap<usize, u32>,
    graph: &'a JsGraph,
}

/// What is left to write, innermost last: the codec keeps its own stack, so nesting has no bound but memory.
enum Emit<'a> {
    Value(&'a JsValue),
    /// An element of an array written as doubles.
    Double(f64),
    Key(&'a JsString),
    /// A sparse array's index key.
    Number(f64),
    Byte(u8),
    Varint(u64),
}

fn varint_len(mut n: u64) -> usize {
    let mut len = 1;
    while n >= 0x80 {
        n >>= 7;
        len += 1;
    }
    len
}

impl<'a> Writer<'a> {
    fn varint(&mut self, mut n: u64) {
        loop {
            let byte = (n & 0x7F) as u8;
            n >>= 7;
            if n == 0 {
                self.out.push(byte);
                return;
            }
            self.out.push(byte | 0x80);
        }
    }

    fn double(&mut self, n: f64) {
        self.out.extend_from_slice(&n.to_le_bytes());
    }

    fn number(&mut self, n: f64) {
        if n.fract() == 0.0
            && n >= i32::MIN as f64
            && n <= i32::MAX as f64
            && !(n == 0.0 && n.is_sign_negative())
        {
            self.out.push(b'I');
            let v = n as i32;
            self.varint(((v << 1) ^ (v >> 31)) as u32 as u64);
        } else {
            self.out.push(b'N');
            self.double(n);
        }
    }

    fn string(&mut self, s: &JsString) {
        if s.0.iter().all(|u| *u <= 0xFF) {
            self.out.push(b'"');
            self.varint(s.0.len() as u64);
            self.out.extend(s.0.iter().map(|u| *u as u8));
        } else {
            let bytes = s.0.len() * 2;
            if (self.out.len() + 1 + varint_len(bytes as u64)) & 1 == 1 {
                self.out.push(0);
            }
            self.out.push(b'c');
            self.varint(bytes as u64);
            for unit in &s.0 {
                self.out.extend_from_slice(&unit.to_le_bytes());
            }
        }
    }

    fn bigint(&mut self, b: &JsBigInt) {
        let words = b.magnitude.len().div_ceil(8);
        self.varint((((words * 8) as u64) << 1) | b.negative as u64);
        let mut digits = b.magnitude.clone();
        digits.resize(words * 8, 0);
        self.out.extend_from_slice(&digits);
    }

    fn key(&mut self, key: &JsString) {
        match array_index(key) {
            Some(index) => self.number(index as f64),
            None => self.string(key),
        }
    }

    /// Write `root` and everything it reaches, depth first in V8's order.
    fn run(&mut self, root: &'a JsValue) -> Result<(), String> {
        let mut todo = vec![Emit::Value(root)];
        while let Some(next) = todo.pop() {
            match next {
                Emit::Value(value) => self.value(value, &mut todo)?,
                Emit::Double(n) => {
                    self.out.push(b'N');
                    self.double(n);
                }
                Emit::Key(key) => self.key(key),
                Emit::Number(n) => self.number(n),
                Emit::Byte(b) => self.out.push(b),
                Emit::Varint(n) => self.varint(n),
            }
        }
        Ok(())
    }

    fn value(&mut self, value: &'a JsValue, todo: &mut Vec<Emit<'a>>) -> Result<(), String> {
        match value {
            JsValue::Undefined => self.out.push(b'_'),
            JsValue::Null => self.out.push(b'0'),
            JsValue::Bool(true) => self.out.push(b'T'),
            JsValue::Bool(false) => self.out.push(b'F'),
            JsValue::Number(n) => self.number(*n),
            JsValue::BigInt(b) => {
                self.out.push(b'Z');
                self.bigint(b);
            }
            JsValue::String(s) => self.string(s),
            JsValue::Ref(index) => return self.object(*index, todo),
        }
        Ok(())
    }

    /// Write an object's head now and queue its contents and tail (pushed last first).
    fn object(&mut self, index: usize, todo: &mut Vec<Emit<'a>>) -> Result<(), String> {
        if let Some(id) = self.ids.get(&index) {
            self.out.push(b'^');
            let id = *id as u64;
            self.varint(id);
            return Ok(());
        }
        let graph: &'a JsGraph = self.graph;
        let object = graph
            .heap
            .get(index)
            .ok_or_else(|| format!("JsGraph has no object {index}"))?;
        let id = self.ids.len() as u32;
        self.ids.insert(index, id);
        let properties = |todo: &mut Vec<Emit<'a>>, properties: &'a [(JsString, JsValue)]| {
            for (k, v) in properties.iter().rev() {
                todo.push(Emit::Value(v));
                todo.push(Emit::Key(k));
            }
        };
        match object {
            JsHeap::Object(props) => {
                self.out.push(b'o');
                todo.push(Emit::Varint(props.len() as u64));
                todo.push(Emit::Byte(b'{'));
                properties(todo, props);
            }
            JsHeap::Array {
                items,
                properties: props,
            } => {
                self.out.push(b'A');
                self.varint(items.len() as u64);
                let doubles = items.iter().all(|v| matches!(v, JsValue::Number(_)))
                    && items.iter().any(|v| {
                        matches!(v, JsValue::Number(n) if n.fract() != 0.0
                            || *n < i32::MIN as f64
                            || *n > i32::MAX as f64
                            || (*n == 0.0 && n.is_sign_negative()))
                    });
                todo.push(Emit::Varint(items.len() as u64));
                todo.push(Emit::Varint(props.len() as u64));
                todo.push(Emit::Byte(b'$'));
                properties(todo, props);
                for item in items.iter().rev() {
                    match item {
                        JsValue::Number(n) if doubles => todo.push(Emit::Double(*n)),
                        _ => todo.push(Emit::Value(item)),
                    }
                }
            }
            JsHeap::SparseArray {
                length,
                items,
                properties: props,
            } => {
                self.out.push(b'a');
                self.varint(*length as u64);
                todo.push(Emit::Varint(*length as u64));
                todo.push(Emit::Varint((items.len() + props.len()) as u64));
                todo.push(Emit::Byte(b'@'));
                properties(todo, props);
                for (i, v) in items.iter().rev() {
                    todo.push(Emit::Value(v));
                    todo.push(Emit::Number(f64::from(*i)));
                }
            }
            JsHeap::Date(t) => {
                self.out.push(b'D');
                self.double(*t);
            }
            JsHeap::RegExp { source, flags } => {
                self.out.push(b'R');
                self.string(source);
                self.varint(*flags as u64);
            }
            JsHeap::Map(entries) => {
                self.out.push(b';');
                todo.push(Emit::Varint(entries.len() as u64 * 2));
                todo.push(Emit::Byte(b':'));
                for (k, v) in entries.iter().rev() {
                    todo.push(Emit::Value(v));
                    todo.push(Emit::Value(k));
                }
            }
            JsHeap::Set(items) => {
                self.out.push(b'\'');
                todo.push(Emit::Varint(items.len() as u64));
                todo.push(Emit::Byte(b','));
                for v in items.iter().rev() {
                    todo.push(Emit::Value(v));
                }
            }
            JsHeap::ArrayBuffer(bytes) => {
                self.out.push(b'B');
                self.varint(bytes.len() as u64);
                self.out.extend_from_slice(bytes);
            }
            JsHeap::ResizableArrayBuffer {
                bytes,
                max_byte_length,
            } => {
                self.out.push(b'~');
                self.varint(bytes.len() as u64);
                self.varint(u64::from(*max_byte_length));
                self.out.extend_from_slice(bytes);
            }
            JsHeap::View { kind, bytes } => {
                self.out.push(b'\\');
                self.varint(kind.0 as u64);
                self.varint(bytes.len() as u64);
                self.out.extend_from_slice(bytes);
            }
            JsHeap::Error {
                prototype,
                message,
                stack,
                cause,
            } => {
                self.out.push(b'r');
                let tag = match prototype {
                    ErrorPrototype::Error => None,
                    ErrorPrototype::EvalError => Some(b'E'),
                    ErrorPrototype::RangeError => Some(b'R'),
                    ErrorPrototype::ReferenceError => Some(b'F'),
                    ErrorPrototype::SyntaxError => Some(b'S'),
                    ErrorPrototype::TypeError => Some(b'T'),
                    ErrorPrototype::UriError => Some(b'U'),
                };
                if let Some(tag) = tag {
                    self.out.push(tag);
                }
                if let Some(message) = message {
                    self.out.push(b'm');
                    self.string(message);
                }
                if let Some(stack) = stack {
                    self.out.push(b's');
                    self.string(stack);
                }
                todo.push(Emit::Byte(b'.'));
                if let Some(cause) = cause {
                    todo.push(Emit::Value(cause));
                    todo.push(Emit::Byte(b'c'));
                }
            }
            JsHeap::Boxed(inner) => match inner {
                JsValue::Number(n) => {
                    self.out.push(b'n');
                    self.double(*n);
                }
                JsValue::Bool(true) => self.out.push(b'y'),
                JsValue::Bool(false) => self.out.push(b'x'),
                JsValue::BigInt(b) => {
                    self.out.push(b'z');
                    self.bigint(b);
                }
                JsValue::String(s) => {
                    self.out.push(b's');
                    self.string(s);
                }
                _ => return Err("A boxed value is a number, string, boolean or bigint".into()),
            },
        }
        Ok(())
    }
}

/// `v8.deserialize(bytes)`: the value, with Node's messages for what it refuses. Bytes after the value are ignored.
/// The reader keeps its own stack of open objects, so nesting has no bound but memory.
pub fn deserialize(bytes: &[u8]) -> Result<JsGraph, String> {
    let mut reader = Reader {
        bytes,
        at: 0,
        graph: JsGraph::default(),
        ids: Vec::new(),
    };
    if reader.byte() != Some(0xFF) {
        return Err(BAD_VERSION.into());
    }
    let version = reader.varint().ok_or(BAD_VERSION)?;
    if !(13..=VERSION).contains(&version) {
        return Err(BAD_VERSION.into());
    }
    let root = reader.run()?;
    reader.graph.root = root;
    Ok(reader.graph)
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    graph: JsGraph,
    /// Heap index of each object id, in the order objects begin.
    ids: Vec<usize>,
}

enum Read {
    Value(JsValue),
    /// An object that is still being read.
    Open(Open),
    /// An end tag where a value or key may stand.
    End(u8),
    Hole,
}

/// An object whose contents are being read, with what has been read so far.
enum Open {
    /// Key/value pairs until `end` (`{` object, `$` dense array after its elements, `@` sparse array).
    Pairs {
        index: usize,
        kind: PairsOf,
        end: u8,
        pairs: Vec<(JsString, JsValue)>,
        key: Option<JsString>,
    },
    Map {
        index: usize,
        entries: Vec<(JsValue, JsValue)>,
        key: Option<JsValue>,
        read: usize,
    },
    Set {
        index: usize,
        items: Vec<JsValue>,
        read: usize,
    },
    Error {
        index: usize,
        prototype: ErrorPrototype,
        message: Option<JsString>,
        stack: Option<JsString>,
        cause: Option<JsValue>,
        /// The value after `c` comes next.
        awaiting_cause: bool,
    },
}

enum PairsOf {
    Object,
    /// A dense array's elements, all read before its properties.
    Array {
        length: usize,
        items: Vec<Option<JsValue>>,
    },
    Sparse {
        length: u32,
    },
}

impl Reader<'_> {
    fn byte(&mut self) -> Option<u8> {
        let b = *self.bytes.get(self.at)?;
        self.at += 1;
        Some(b)
    }

    fn peek_tag(&mut self) -> Option<u8> {
        while self.bytes.get(self.at) == Some(&0) {
            self.at += 1;
        }
        self.bytes.get(self.at).copied()
    }

    /// V8 `ReadVarint<uint32_t>`, which every varint of the format is read as: at most five bytes, their low 32
    /// bits. A sixth byte is left unread even after a continuation bit, so `8080808080 24` is 0 followed by `$`.
    fn varint(&mut self) -> Option<u32> {
        let mut value: u32 = 0;
        let mut shift = 0;
        loop {
            if shift >= 32 {
                return Some(value);
            }
            let b = self.byte()?;
            value |= u32::from(b & 0x7F).wrapping_shl(shift);
            shift += 7;
            if b & 0x80 == 0 {
                return Some(value);
            }
        }
    }

    fn count(&mut self) -> Result<usize, String> {
        self.varint()
            .map(|n| n as usize)
            .ok_or_else(|| DECODE_FAILED.into())
    }

    fn take(&mut self, n: usize) -> Result<&[u8], String> {
        if n > self.bytes.len() - self.at {
            return Err(DECODE_FAILED.into());
        }
        let slice = &self.bytes[self.at..self.at + n];
        self.at += n;
        Ok(slice)
    }

    fn double(&mut self) -> Result<f64, String> {
        let bytes = self.take(8)?;
        Ok(f64::from_le_bytes(bytes.try_into().expect("eight bytes")))
    }

    fn string_body(&mut self, tag: u8) -> Result<JsString, String> {
        let len = self.count()?;
        match tag {
            b'"' => Ok(JsString(
                self.take(len)?.iter().map(|b| *b as u16).collect(),
            )),
            b'c' => {
                if len % 2 == 1 {
                    return Err(DECODE_FAILED.into());
                }
                let raw = self.take(len)?;
                Ok(JsString(
                    raw.chunks_exact(2)
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .collect(),
                ))
            }
            _ => {
                let raw = self.take(len)?;
                Ok(JsString::from(String::from_utf8_lossy(raw).as_ref()))
            }
        }
    }

    fn string(&mut self) -> Result<JsString, String> {
        match self.peek_tag() {
            Some(tag @ (b'"' | b'c' | b'S')) => {
                self.at += 1;
                self.string_body(tag)
            }
            _ => Err(DECODE_FAILED.into()),
        }
    }

    fn bigint(&mut self) -> Result<JsBigInt, String> {
        let bitfield = self.varint().ok_or(DECODE_FAILED)?;
        let len = (bitfield >> 1) as usize;
        let digits = self.take(len)?.to_vec();
        Ok(JsBigInt::new(bitfield & 1 == 1, digits))
    }

    fn begin(&mut self, placeholder: JsHeap) -> usize {
        self.graph.heap.push(placeholder);
        let index = self.graph.heap.len() - 1;
        self.ids.push(index);
        index
    }

    fn key(&mut self, value: JsValue) -> Result<JsString, String> {
        match value {
            JsValue::String(s) => Ok(s),
            JsValue::Number(n) => Ok(crate::scalar_ops::number_text(n).as_str().into()),
            _ => Err(DECODE_FAILED.into()),
        }
    }

    /// The root value: read tags, keeping the objects still open on a stack; a finished value goes to the
    /// innermost open object, or is the result when none is open.
    fn run(&mut self) -> Result<JsValue, String> {
        let mut open: Vec<Open> = Vec::new();
        loop {
            let read = match open.last_mut() {
                // An error's fields are tags of their own; only a cause is a value.
                Some(Open::Error {
                    prototype,
                    message,
                    stack,
                    awaiting_cause,
                    ..
                }) if !*awaiting_cause => match self.byte().ok_or(DECODE_FAILED)? {
                    b'E' => {
                        *prototype = ErrorPrototype::EvalError;
                        continue;
                    }
                    b'R' => {
                        *prototype = ErrorPrototype::RangeError;
                        continue;
                    }
                    b'F' => {
                        *prototype = ErrorPrototype::ReferenceError;
                        continue;
                    }
                    b'S' => {
                        *prototype = ErrorPrototype::SyntaxError;
                        continue;
                    }
                    b'T' => {
                        *prototype = ErrorPrototype::TypeError;
                        continue;
                    }
                    b'U' => {
                        *prototype = ErrorPrototype::UriError;
                        continue;
                    }
                    b'm' => {
                        *message = Some(self.string()?);
                        continue;
                    }
                    b's' => {
                        *stack = Some(self.string()?);
                        continue;
                    }
                    b'c' => {
                        *awaiting_cause = true;
                        continue;
                    }
                    b'.' => Read::End(b'.'),
                    _ => return Err(DECODE_FAILED.into()),
                },
                _ => self.read()?,
            };
            let done = match read {
                Read::Open(object) => {
                    open.push(object);
                    continue;
                }
                Read::Value(value) => value,
                Read::Hole => match open.last_mut() {
                    Some(Open::Pairs {
                        kind: PairsOf::Array { length, items },
                        ..
                    }) if items.len() < *length => {
                        items.push(None);
                        continue;
                    }
                    _ => return Err(DECODE_FAILED.into()),
                },
                Read::End(tag) => {
                    let object = open.pop().ok_or(DECODE_FAILED)?;
                    self.close(object, tag)?
                }
            };
            match open.last_mut() {
                None => return Ok(done),
                Some(object) => self.add(object, done)?,
            }
        }
    }

    /// One value read into an open object.
    fn add(&mut self, object: &mut Open, value: JsValue) -> Result<(), String> {
        match object {
            Open::Pairs {
                kind: PairsOf::Array { length, items },
                ..
            } if items.len() < *length => items.push(Some(value)),
            Open::Pairs { pairs, key, .. } => match key.take() {
                None => *key = Some(self.key(value)?),
                // A repeated key keeps its first position and takes the last value.
                Some(k) => match pairs.iter_mut().find(|(p, _)| *p == k) {
                    Some(slot) => slot.1 = value,
                    None => pairs.push((k, value)),
                },
            },
            Open::Map {
                entries, key, read, ..
            } => match key.take() {
                None => *key = Some(value),
                Some(k) => {
                    *read += 2;
                    match entries.iter_mut().find(|(e, _)| same_value_zero(e, &k)) {
                        Some(slot) => slot.1 = value,
                        None => entries.push((k, value)),
                    }
                }
            },
            Open::Set { items, read, .. } => {
                *read += 1;
                if !items.iter().any(|item| same_value_zero(item, &value)) {
                    items.push(value);
                }
            }
            Open::Error {
                cause,
                awaiting_cause,
                ..
            } => {
                *cause = Some(value);
                *awaiting_cause = false;
            }
        }
        Ok(())
    }

    /// An open object meets an end tag: check it and the counts after it, and store the object.
    fn close(&mut self, object: Open, tag: u8) -> Result<JsValue, String> {
        let (index, heap) = match object {
            Open::Pairs {
                index,
                kind,
                end,
                pairs,
                key,
            } => {
                if tag != end || key.is_some() {
                    return Err(DECODE_FAILED.into());
                }
                match kind {
                    PairsOf::Object => {
                        if self.count()? != pairs.len() {
                            return Err(DECODE_FAILED.into());
                        }
                        (index, JsHeap::Object(pairs))
                    }
                    PairsOf::Array { length, items } => {
                        if items.len() < length
                            || self.count()? != pairs.len()
                            || self.count()? != length
                        {
                            return Err(DECODE_FAILED.into());
                        }
                        let heap = if items.iter().all(Option::is_some) {
                            JsHeap::Array {
                                items: items.into_iter().flatten().collect(),
                                properties: pairs,
                            }
                        } else {
                            JsHeap::SparseArray {
                                length: length as u32,
                                items: items
                                    .into_iter()
                                    .enumerate()
                                    .filter_map(|(i, v)| v.map(|v| (i as u32, v)))
                                    .collect(),
                                properties: pairs,
                            }
                        };
                        (index, heap)
                    }
                    PairsOf::Sparse { length } => {
                        let count = pairs.len();
                        let mut items: Vec<(u32, JsValue)> = Vec::new();
                        let mut properties = Vec::new();
                        for (k, v) in pairs {
                            match array_index(&k) {
                                Some(i) => items.push((i, v)),
                                None => properties.push((k, v)),
                            }
                        }
                        items.sort_by_key(|(i, _)| *i);
                        if self.count()? != count || self.varint() != Some(length) {
                            return Err(DECODE_FAILED.into());
                        }
                        let length = items.last().map_or(length, |(i, _)| length.max(i + 1));
                        (
                            index,
                            JsHeap::SparseArray {
                                length,
                                items,
                                properties,
                            },
                        )
                    }
                }
            }
            Open::Map {
                index,
                entries,
                key,
                read,
            } => {
                if tag != b':' || key.is_some() || self.count()? != read {
                    return Err(DECODE_FAILED.into());
                }
                (index, JsHeap::Map(entries))
            }
            Open::Set { index, items, read } => {
                if tag != b',' || self.count()? != read {
                    return Err(DECODE_FAILED.into());
                }
                (index, JsHeap::Set(items))
            }
            Open::Error {
                index,
                prototype,
                message,
                stack,
                cause,
                awaiting_cause,
            } => {
                // `.` ends an error only between its fields, not where its cause should be.
                if tag != b'.' || awaiting_cause {
                    return Err(DECODE_FAILED.into());
                }
                (
                    index,
                    JsHeap::Error {
                        prototype,
                        message,
                        stack,
                        cause,
                    },
                )
            }
        };
        self.graph.heap[index] = heap;
        Ok(JsValue::Ref(index))
    }

    /// One tag and what follows it, up to the contents of an object.
    fn read(&mut self) -> Result<Read, String> {
        let tag = self.peek_tag().ok_or(DECODE_FAILED)?;
        self.at += 1;
        let value = match tag {
            b'_' => JsValue::Undefined,
            b'0' => JsValue::Null,
            b'T' => JsValue::Bool(true),
            b'F' => JsValue::Bool(false),
            b'I' => {
                let z = self.varint().ok_or(DECODE_FAILED)? as u32;
                JsValue::Number(((z >> 1) as i32 ^ -((z & 1) as i32)) as f64)
            }
            b'U' => JsValue::Number(self.varint().ok_or(DECODE_FAILED)? as u32 as f64),
            b'N' => JsValue::Number(self.double()?),
            b'Z' => JsValue::BigInt(self.bigint()?),
            b'"' | b'c' | b'S' => JsValue::String(self.string_body(tag)?),
            b'-' => return Ok(Read::Hole),
            b'{' | b'$' | b'@' | b':' | b',' => return Ok(Read::End(tag)),
            b'^' => {
                let id = self.count()?;
                let index = *self.ids.get(id).ok_or(DECODE_FAILED)?;
                JsValue::Ref(index)
            }
            b'o' => {
                let index = self.begin(JsHeap::Object(Vec::new()));
                return Ok(Read::Open(Open::Pairs {
                    index,
                    kind: PairsOf::Object,
                    end: b'{',
                    pairs: Vec::new(),
                    key: None,
                }));
            }
            b'A' => {
                // V8 `ReadDenseJSArray`: a `uint32_t` length, refused when it exceeds the bytes left or
                // `FixedArray::kMaxLength`.
                let length = self.varint().ok_or(DECODE_FAILED)? as usize;
                if length > self.bytes.len() - self.at || length > MAX_ARRAY_LENGTH {
                    return Err(DECODE_FAILED.into());
                }
                let index = self.begin(JsHeap::Array {
                    items: Vec::new(),
                    properties: Vec::new(),
                });
                return Ok(Read::Open(Open::Pairs {
                    index,
                    kind: PairsOf::Array {
                        length,
                        // Grown as elements arrive: open arrays declare lengths against the same remaining bytes.
                        items: Vec::new(),
                    },
                    end: b'$',
                    pairs: Vec::new(),
                    key: None,
                }));
            }
            b'a' => {
                let length = self.varint().ok_or(DECODE_FAILED)?;
                let index = self.begin(JsHeap::SparseArray {
                    length,
                    items: Vec::new(),
                    properties: Vec::new(),
                });
                return Ok(Read::Open(Open::Pairs {
                    index,
                    kind: PairsOf::Sparse { length },
                    end: b'@',
                    pairs: Vec::new(),
                    key: None,
                }));
            }
            b'D' => {
                let t = self.double()?;
                let index = self.begin(JsHeap::Date(t));
                JsValue::Ref(index)
            }
            b'R' => {
                let index = self.begin(JsHeap::Date(0.0));
                let source = self.string()?;
                let flags = self.varint().ok_or(DECODE_FAILED)? as u32;
                if flags >= 512 {
                    return Err(DECODE_FAILED.into());
                }
                self.graph.heap[index] = JsHeap::RegExp { source, flags };
                JsValue::Ref(index)
            }
            b';' => {
                let index = self.begin(JsHeap::Map(Vec::new()));
                return Ok(Read::Open(Open::Map {
                    index,
                    entries: Vec::new(),
                    key: None,
                    read: 0,
                }));
            }
            b'\'' => {
                let index = self.begin(JsHeap::Set(Vec::new()));
                return Ok(Read::Open(Open::Set {
                    index,
                    items: Vec::new(),
                    read: 0,
                }));
            }
            b'B' => {
                let len = self.count()?;
                let bytes = self.take(len)?.to_vec();
                JsValue::Ref(self.begin(JsHeap::ArrayBuffer(bytes)))
            }
            b'~' => {
                // V8 `ReadJSArrayBuffer` for a resizable buffer: the length may not exceed the maximum.
                let len = self
                    .varint()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or(DECODE_FAILED)?;
                let max_byte_length = self
                    .varint()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or(DECODE_FAILED)?;
                if len > max_byte_length {
                    return Err(DECODE_FAILED.into());
                }
                let bytes = self.take(len as usize)?.to_vec();
                JsValue::Ref(self.begin(JsHeap::ResizableArrayBuffer {
                    bytes,
                    max_byte_length,
                }))
            }
            b'\\' => {
                // Node's `DefaultDeserializer._readHostObject`.
                let index = self.begin(JsHeap::Boxed(JsValue::Undefined));
                let kind = self
                    .varint()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or("ReadUint32() failed")?;
                let len = self
                    .varint()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or("ReadUint32() failed")? as usize;
                if len > self.bytes.len() - self.at {
                    return Err("ReadRawBytes() failed".into());
                }
                let mut bytes = self.take(len)?.to_vec();
                let width = match kind {
                    0..=2 | 9 | 10 => 1,
                    3 | 4 | 13 => 2,
                    5..=7 => 4,
                    8 | 11 | 12 => 8,
                    _ => {
                        return Err(
                            "Cannot read properties of undefined (reading 'BYTES_PER_ELEMENT')"
                                .into(),
                        )
                    }
                };
                // `new ctor(buffer, offset, byteLength / BYTES_PER_ELEMENT)`: a partial element is dropped.
                bytes.truncate(len - len % width);
                self.graph.heap[index] = JsHeap::View {
                    kind: ViewType(kind),
                    bytes,
                };
                JsValue::Ref(index)
            }
            b'r' => {
                let index = self.begin(JsHeap::Boxed(JsValue::Undefined));
                return Ok(Read::Open(Open::Error {
                    index,
                    prototype: ErrorPrototype::Error,
                    message: None,
                    stack: None,
                    cause: None,
                    awaiting_cause: false,
                }));
            }
            b'n' => {
                let n = self.double()?;
                JsValue::Ref(self.begin(JsHeap::Boxed(JsValue::Number(n))))
            }
            b'y' => JsValue::Ref(self.begin(JsHeap::Boxed(JsValue::Bool(true)))),
            b'x' => JsValue::Ref(self.begin(JsHeap::Boxed(JsValue::Bool(false)))),
            b'z' => {
                let b = self.bigint()?;
                JsValue::Ref(self.begin(JsHeap::Boxed(JsValue::BigInt(b))))
            }
            b's' => {
                let s = self.string()?;
                JsValue::Ref(self.begin(JsHeap::Boxed(JsValue::String(s))))
            }
            _ => return Err(DECODE_FAILED.into()),
        };
        Ok(Read::Value(value))
    }
}

/// `SameValueZero` for primitives, identity for objects (Map keys and Set members).
fn same_value_zero(a: &JsValue, b: &JsValue) -> bool {
    match (a, b) {
        (JsValue::Number(x), JsValue::Number(y)) => x == y || (x.is_nan() && y.is_nan()),
        _ => a == b,
    }
}

/// The `node:v8` codec of frames and messages.
#[derive(Clone, Copy, Debug, Default)]
pub struct NodeV8Codec;

impl super::FrameCodec for NodeV8Codec {
    fn encode(&self, frame: &JsGraph) -> Result<Vec<u8>, String> {
        serialize(frame)
    }

    fn decode(&self, payload: &[u8]) -> Result<JsGraph, String> {
        deserialize(payload)
    }
}
