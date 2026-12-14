//! `@deepseek-ai/dsh-chunked-list` (packages/util/chunked-list/src/index.ts):
//! persistent append-only lists with bounded copying and JSON checkpoint
//! validation.
//!
//! A list is its newest chunk; `None` is the empty list. Values within a
//! chunk follow insertion order. Appending copies at most one chunk of
//! [`CHUNK_CAPACITY`] values and shares every older chunk, so each earlier
//! head stays a valid, unchanged list.
//!
//! The original's consumer is the subagent catalog projection
//! (`SubagentCatalogState.head`, packages/subagent/subagent/src/catalog.ts),
//! whose checkpoints the persisted projection cache stores. The Rust
//! registry keeps no persisted projection checkpoints yet, so the subagent
//! port holds its facts in a `Vec`; this module is the drop-in for its
//! `head` once checkpoints exist.
use serde_json::{Map, Value};
use std::sync::Arc;

/// Values per chunk (`CHUNK_CAPACITY`).
pub const CHUNK_CAPACITY: usize = 64;

/// Newest chunk of an immutable list (`ChunkedList<T>`).
#[derive(Debug, PartialEq)]
pub struct ChunkedList<T> {
    values: Vec<T>,
    previous: Option<Arc<ChunkedList<T>>>,
}

impl<T> ChunkedList<T> {
    /// This chunk's values in insertion order.
    pub fn values(&self) -> &[T] {
        &self.values
    }
    /// The older chunk, if any.
    pub fn previous(&self) -> Option<&Arc<ChunkedList<T>>> {
        self.previous.as_ref()
    }
}

/// `appendChunkedList(head, value)`: a new list sharing the unchanged older
/// chunks; the input is not modified.
pub fn append<T: Clone>(head: Option<&Arc<ChunkedList<T>>>, value: T) -> Arc<ChunkedList<T>> {
    match head {
        Some(head) if head.values.len() < CHUNK_CAPACITY => {
            let mut values = Vec::with_capacity(head.values.len() + 1);
            values.extend(head.values.iter().cloned());
            values.push(value);
            Arc::new(ChunkedList {
                values,
                previous: head.previous.clone(),
            })
        }
        _ => Arc::new(ChunkedList {
            values: vec![value],
            previous: head.cloned(),
        }),
    }
}

/// `iterateChunkedList(head)`: every value in insertion order, with O(N/64)
/// scratch space.
pub fn iter<T>(head: Option<&Arc<ChunkedList<T>>>) -> impl Iterator<Item = &T> {
    let mut chunks: Vec<&ChunkedList<T>> = Vec::new();
    let mut chunk = head.map(|head| &**head);
    while let Some(current) = chunk {
        chunks.push(current);
        chunk = current.previous.as_deref();
    }
    chunks.into_iter().rev().flat_map(|chunk| chunk.values.iter())
}

/// The JSON checkpoint of a list (`JSON.stringify(head)`); `None` for the
/// empty list (an omitted key).
pub fn to_json<T>(head: Option<&Arc<ChunkedList<T>>>, value: impl Fn(&T) -> Value) -> Option<Value> {
    // Build from the oldest chunk outwards so deep lists need no recursion.
    let mut chunks: Vec<&ChunkedList<T>> = Vec::new();
    let mut chunk = head.map(|head| &**head);
    while let Some(current) = chunk {
        chunks.push(current);
        chunk = current.previous.as_deref();
    }
    let mut out: Option<Value> = None;
    for chunk in chunks.into_iter().rev() {
        let mut map = Map::new();
        map.insert("values".into(), Value::Array(chunk.values.iter().map(&value).collect()));
        if let Some(previous) = out.take() {
            map.insert("previous".into(), previous);
        }
        out = Some(Value::Object(map));
    }
    out
}

/// `chunkedListSchema(valueSchema).parse(checkpoint)`: validate a nonempty
/// list checkpoint, every stored value (`parse_value`) and every chunk size,
/// rejecting unknown fields. Errors name the failing path.
pub fn parse<T>(
    checkpoint: &Value,
    parse_value: impl Fn(&Value) -> Result<T, String>,
) -> Result<Arc<ChunkedList<T>>, String> {
    // Walk newest to oldest, then link oldest first.
    let mut chunks: Vec<Vec<T>> = Vec::new();
    let mut node = checkpoint;
    let mut path = String::new();
    loop {
        let Value::Object(map) = node else {
            return Err(format!("{}: expected object", at(&path)));
        };
        if let Some(key) = map.keys().find(|key| !matches!(key.as_str(), "values" | "previous")) {
            return Err(format!("{}: unrecognized key {key:?}", at(&path)));
        }
        let Some(Value::Array(values)) = map.get("values") else {
            return Err(format!("{}: expected array", at(&format!("{path}.values"))));
        };
        if values.is_empty() || values.len() > CHUNK_CAPACITY {
            return Err(format!(
                "{}: expected 1 to {CHUNK_CAPACITY} values, got {}",
                at(&format!("{path}.values")),
                values.len()
            ));
        }
        let mut parsed = Vec::with_capacity(values.len());
        for (index, value) in values.iter().enumerate() {
            parsed.push(
                parse_value(value).map_err(|error| format!("{}: {error}", at(&format!("{path}.values.{index}"))))?,
            );
        }
        chunks.push(parsed);
        match map.get("previous") {
            None => break,
            Some(previous) => {
                node = previous;
                path.push_str(".previous");
            }
        }
    }
    let mut head: Option<Arc<ChunkedList<T>>> = None;
    for values in chunks.into_iter().rev() {
        head = Some(Arc::new(ChunkedList { values, previous: head }));
    }
    Ok(head.expect("at least one chunk"))
}

fn at(path: &str) -> String {
    if path.is_empty() {
        "checkpoint".to_owned()
    } else {
        format!("checkpoint{path}")
    }
}

#[cfg(test)]
mod tests {
    //! packages/util/chunked-list/tests/chunked-list.spec.ts
    use super::*;
    use serde_json::json;

    fn number(value: &Value) -> Result<f64, String> {
        value.as_f64().ok_or_else(|| "expected number".to_owned())
    }

    #[test]
    fn iterates_an_empty_list_and_retains_undefined_values() {
        assert_eq!(iter::<Option<u8>>(None).count(), 0);
        let head = append(None, None::<u8>);
        assert_eq!(iter(Some(&head)).cloned().collect::<Vec<_>>(), vec![None]);
    }

    #[test]
    fn keeps_every_prefix_unchanged_across_chunk_rollovers_and_divergent_appends() {
        let mut head: Option<Arc<ChunkedList<i64>>> = None;
        let mut prefixes = Vec::new();
        for value in 0..200 {
            head = Some(append(head.as_ref(), value));
            prefixes.push(head.clone().unwrap());
        }
        for (index, prefix) in prefixes.iter().enumerate() {
            let values: Vec<i64> = iter(Some(prefix)).copied().collect();
            assert_eq!(values, (0..=index as i64).collect::<Vec<_>>());
        }
        assert!(Arc::ptr_eq(prefixes[64].previous().unwrap(), &prefixes[63]));
        assert!(Arc::ptr_eq(prefixes[65].previous().unwrap(), &prefixes[63]));
        let diverged = append(Some(&prefixes[64]), -1);
        let mut expected: Vec<i64> = (0..65).collect();
        expected.push(-1);
        assert_eq!(iter(Some(&diverged)).copied().collect::<Vec<_>>(), expected);
        assert_eq!(
            iter(Some(&prefixes[65])).copied().collect::<Vec<_>>(),
            (0..66).collect::<Vec<_>>()
        );
    }

    #[test]
    fn retains_stored_objects_by_reference() {
        let value = Arc::new(json!({"id": "first"}));
        let head = append(None, value.clone());
        assert!(Arc::ptr_eq(iter(Some(&head)).next().unwrap(), &value));
    }

    #[test]
    fn restores_json_checkpoints_and_appends_at_and_after_rollover() {
        let mut head: Option<Arc<ChunkedList<f64>>> = None;
        for value in 0..130 {
            let next = append(head.as_ref(), f64::from(value));
            let text = serde_json::to_string(&to_json(Some(&next), |v| json!(v)).unwrap()).unwrap();
            head = Some(parse(&serde_json::from_str(&text).unwrap(), number).unwrap());
        }
        assert_eq!(
            iter(head.as_ref()).copied().collect::<Vec<_>>(),
            (0..130).map(f64::from).collect::<Vec<_>>()
        );
    }

    #[test]
    fn rejects_an_invalid_checkpoint() {
        let zeros = |n: usize| Value::Array(vec![json!(0); n]);
        let cases = [
            json!({"values": []}),
            json!({"values": zeros(65)}),
            json!({"values": ["invalid"]}),
            json!({"values": [0], "extra": true}),
            json!({"values": [0], "previous": {"values": []}}),
            json!({"values": [0], "previous": {"values": zeros(65)}}),
            json!({"values": [0], "previous": {"values": ["invalid"]}}),
            json!({"values": [0], "previous": {"values": [1], "extra": true}}),
        ];
        for checkpoint in cases {
            assert!(parse(&checkpoint, number).is_err(), "accepted {checkpoint}");
        }
        // Boundary: exactly 64 values, and a null `previous` (zod `.optional()` rejects null).
        assert!(parse(&json!({"values": zeros(64)}), number).is_ok());
        assert!(parse(&json!({"values": [0], "previous": null}), number).is_err());
    }
}
