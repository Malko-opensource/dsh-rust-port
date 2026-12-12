pub fn project_form(schema: &Value, value: &Value) -> Value {
    // INFALLIBLE: own data always projects to a value.
    project_source(schema, Source::Data(value), None).unwrap_or(Value::Null)
}

/// `projectForm` keeping the functions an inherited member read reaches, each
/// as the string `marker`, so that `edit` can reject them where the original's
/// `cloneJsonShaped` does.
fn project_form_with_functions(schema: &Value, value: &Value, marker: &str) -> Value {
    project_source(schema, Source::Data(value), Some(marker)).unwrap_or(Value::Null)
}

/// `Array.prototype` methods: the functions a `Reflect.get` on an array reaches.
fn array_method(key: &str) -> bool {
    matches!(
        key,
        "at" | "concat"
            | "copyWithin"
            | "entries"
            | "every"
            | "fill"
            | "filter"
            | "find"
            | "findIndex"
            | "findLast"
            | "findLastIndex"
            | "flat"
            | "flatMap"
            | "forEach"
            | "includes"
            | "indexOf"
            | "join"
            | "keys"
            | "lastIndexOf"
            | "map"
            | "pop"
            | "push"
            | "reduce"
            | "reduceRight"
            | "reverse"
            | "shift"
            | "slice"
            | "some"
            | "sort"
            | "splice"
            | "toLocaleString"
            | "toReversed"
            | "toSorted"
            | "toSpliced"
            | "toString"
            | "unshift"
            | "values"
            | "with"
    )
}

/// A value reached by `Reflect.get`: own data, one of the two prototypes a
/// `__proto__` read reaches from JSON-shaped data, or an inherited method.
#[derive(Clone, Copy)]
enum Source<'a> {
    Data(&'a Value),
    /// `Array.prototype`: `length` 0, its own `__proto__` is `Object.prototype`.
    ArrayPrototype,
    /// `Object.prototype`: no data properties, its `__proto__` is `null`.
    ObjectPrototype,
    /// An array's `length`.
    Length(usize),
    /// An inherited method (`constructor`, `toString`, `map`, ...): a function.
    Function,
}

impl<'a> Source<'a> {
    fn get(self, key: &str) -> Option<Source<'a>> {
        let inherited = crate::plugin_config::inherits;
        match self {
            Source::Data(value) => {
                if let Some(array) = value.as_array() {
                    return match key {
                        "length" => Some(Source::Length(array.len())),
                        "__proto__" => Some(Source::ArrayPrototype),
                        _ => match index_of(key) {
                            Some(index) => array.get(index).map(Source::Data),
                            None if array_method(key) || inherited(key) => Some(Source::Function),
                            None => None,
                        },
                    };
                }
                match value.as_object()?.get(key) {
                    None if key == "__proto__" => Some(Source::ObjectPrototype),
                    None if inherited(key) => Some(Source::Function),
                    own => own.map(Source::Data),
                }
            }
            Source::ArrayPrototype if key == "length" => Some(Source::Length(0)),
            Source::ArrayPrototype if key == "__proto__" => Some(Source::ObjectPrototype),
            Source::ArrayPrototype if array_method(key) || inherited(key) => Some(Source::Function),
            Source::ObjectPrototype if key == "__proto__" => Some(Source::Data(&Value::Null)),
            Source::ObjectPrototype if inherited(key) => Some(Source::Function),
            Source::ArrayPrototype | Source::ObjectPrototype | Source::Length(_) | Source::Function => None,
        }
    }

    /// The JSON value; a function is `marker`, or absent without one.
    fn value(self, marker: Option<&str>) -> Option<Value> {
        match self {
            Source::Data(value) => Some(value.clone()),
            Source::ArrayPrototype => Some(Value::Array(Vec::new())),
            Source::ObjectPrototype => Some(Value::Object(Map::new())),
            Source::Length(length) => Some(Value::from(length)),
            Source::Function => marker.map(Value::from),
        }
    }
}

/// `projectForm`. A field whose value is a function is kept as `marker` when
/// one is given, and dropped otherwise (as `JSON.stringify` drops it).
fn project_source(schema: &Value, source: Source<'_>, marker: Option<&str>) -> Option<Value> {
    let (container, expression) = match source {
        Source::Data(value) => (
            value.is_array() || value.is_object(),
            value
                .as_object()
                .is_some_and(|o| o.len() == 1 && o.get("__jsExpr").is_some_and(Value::is_string)),
        ),
        Source::ArrayPrototype | Source::ObjectPrototype => (true, false),
        Source::Length(_) | Source::Function => (false, false),
    };
    if schema["type"] != "object" || !container || expression {
        return source.value(marker);
    }
    let mut result = Map::new();
    if let Some(fields) = schema["dict"].as_object() {
        for (key, child) in ordered_fields(fields) {
            if let Some(entry) = source.get(key) {
                if let Some(projected) = project_source(child, entry, marker) {
                    result.insert(key.clone(), projected);
                }
            }
        }
    }
    Some(Value::Object(result))
}

/// `cloneJsonShaped`'s rejection of a function: the first `marker` in
/// property order, reported at its `$.a.b[0]` path.
fn reject_functions(value: &Value, marker: &str, path: &str) -> Result<(), String> {
    match value {
        Value::String(text) if text == marker => Err(format!("Config {path} contains a function")),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .try_for_each(|(index, item)| reject_functions(item, marker, &format!("{path}[{index}]"))),
        Value::Object(map) => ordered_fields(map)
            .into_iter()
            .try_for_each(|(key, item)| reject_functions(item, marker, &format!("{path}.{key}"))),
        _ => Ok(()),
    }
}
