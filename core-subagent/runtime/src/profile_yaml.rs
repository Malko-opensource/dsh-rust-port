// The include loader's data dialect is YAML 1.2 core with a literal !!js node.
// No expression is evaluated while profile layers are read.
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use yaml_rust2::parser::{Event, Parser, Tag};
use yaml_rust2::scanner::{Marker, TScalarStyle};

#[derive(Clone, Eq, Hash, PartialEq)]
pub(crate) enum PathPart {
    Index(usize),
    Key(String),
}

#[derive(Clone, Copy)]
pub(crate) struct SourcePosition {
    pub(crate) line: usize,
    pub(crate) column: usize,
}

fn source_position(text: &str, marker: Marker) -> SourcePosition {
    let mut line = 1;
    let mut column = 1;
    // The scanner indexes characters. The YAML reference counts UTF-16 units.
    for ch in text.chars().take(marker.index()) {
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += ch.len_utf16();
        }
    }
    SourcePosition { line, column }
}

#[derive(Default)]
struct Locations {
    markers: HashMap<Vec<PathPart>, Marker>,
    anchors: HashMap<usize, Vec<PathPart>>,
    aliases: HashMap<Vec<PathPart>, usize>,
}

pub(crate) struct LocatedDocument {
    pub(crate) value: Value,
    locations: Locations,
}

impl LocatedDocument {
    /// A YAML alias of a mapping points at the same JS object. A field assignment
    /// changes that mapping, while aliases of the old scalar field stay unchanged.
    pub(crate) fn replace_shared_names(&mut self, edits: Vec<(Vec<PathPart>, String)>) {
        if edits.is_empty() {
            return;
        }
        let loc = &self.locations;
        let mut names = HashMap::new();
        for (path, name) in edits {
            let mut canonical = Vec::with_capacity(path.len());
            for part in path {
                canonical.push(part);
                if let Some(target) = loc
                    .aliases
                    .get(&canonical)
                    .and_then(|id| loc.anchors.get(id))
                {
                    canonical.clone_from(target);
                }
            }
            names.insert(canonical, name);
        }
        fn visit(
            value: &mut Value,
            path: &mut Vec<PathPart>,
            loc: &Locations,
            names: &HashMap<Vec<PathPart>, String>,
        ) {
            let alias = loc
                .aliases
                .get(path)
                .and_then(|id| loc.anchors.get(id))
                .map(|target| std::mem::replace(path, target.clone()));
            match value {
                Value::Array(items) => {
                    for (index, item) in items.iter_mut().enumerate() {
                        path.push(PathPart::Index(index));
                        visit(item, path, loc, names);
                        path.pop();
                    }
                }
                Value::Object(fields) => {
                    if let Some(name) = names.get(path) {
                        fields.insert("name".into(), Value::String(name.clone()));
                    }
                    for (key, child) in fields {
                        path.push(PathPart::Key(key.clone()));
                        visit(child, path, loc, names);
                        path.pop();
                    }
                }
                _ => {}
            }
            if let Some(original) = alias {
                *path = original;
            }
        }
        visit(&mut self.value, &mut Vec::new(), loc, &names);
    }

    pub(crate) fn position(&self, text: &str, path: &[PathPart]) -> Option<SourcePosition> {
        let mut current = Vec::new();
        let mut marker = self.locations.markers.get(&current)?;
        for part in path {
            if let Some(id) = self.locations.aliases.get(&current) {
                if let Some(target) = self.locations.anchors.get(id) {
                    current.clone_from(target);
                }
            }
            current.push(part.clone());
            let Some(found) = self.locations.markers.get(&current) else {
                break;
            };
            marker = found;
        }
        Some(source_position(text, *marker))
    }
}

pub(crate) struct LocatedError {
    pub(crate) message: String,
    pub(crate) position: Option<SourcePosition>,
}

struct Document<'a> {
    parser: Parser<std::str::Chars<'a>>,
    anchors: HashMap<usize, Value>,
    expanded: usize,
    marker: Option<Marker>,
    path: Vec<PathPart>,
    locations: Option<Locations>,
}

fn scalar(text: String, style: TScalarStyle, tag: Option<&str>) -> Result<Value, String> {
    if tag == Some("js") {
        return Ok(json!({"__jsExpr":text}));
    }
    if tag == Some("str") || (tag.is_none() && style != TScalarStyle::Plain) {
        return Ok(text.into());
    }
    let kind = crate::dump_contracts::yaml_scalar_tag(&text);
    if let Some(tag) = tag {
        if kind != Some(tag) {
            return Err(format!(
                "YAMLWarning: Unresolved tag: tag:yaml.org,2002:{tag}"
            ));
        }
    }
    match kind {
        Some("null") => Ok(Value::Null),
        Some("bool") => Ok(Value::Bool(text.starts_with(['t', 'T']))),
        Some("int" | "float") => {
            let number =
                crate::scalar_ops::number_from_units(&text.encode_utf16().collect::<Vec<_>>());
            if !number.is_finite() {
                return Err("nonfinite YAML numbers require a native configuration value".into());
            }
            // Configuration schemas consume ordinary integer-valued JS Numbers
            // as integers. Keep negative zero and already-rounded large doubles.
            const MAX_SAFE: f64 = ((1u64 << 53) - 1) as f64;
            if number.fract() == 0.0
                && number.abs() <= MAX_SAFE
                && !(number == 0.0 && number.is_sign_negative())
            {
                Ok(Value::from(number as i64))
            } else {
                Ok(Value::from(number))
            }
        }
        None => Ok(Value::String(text)),
        Some(tag) => Err(format!("unsupported YAML scalar tag: {tag}")),
    }
}

fn yaml_tag(tag: Option<&Tag>) -> Result<Option<&str>, String> {
    match tag {
        Some(t) if t.handle == "tag:yaml.org,2002:" => Ok(Some(&t.suffix)),
        Some(t) => Err(format!("unknown YAML tag {}{}", t.handle, t.suffix)),
        None => Ok(None),
    }
}

impl Document<'_> {
    fn next(&mut self) -> Result<Event, String> {
        match self.parser.next_token() {
            Ok((event, marker)) => {
                self.marker = Some(marker);
                Ok(event)
            }
            Err(error) => {
                self.marker = Some(*error.marker());
                Err(if self.locations.is_some() {
                    error.info().to_owned()
                } else {
                    error.to_string()
                })
            }
        }
    }
    fn child(
        &mut self,
        event: Event,
        depth: usize,
        part: PathPart,
        locate: bool,
    ) -> Result<Value, String> {
        if locate {
            self.path.push(part);
        }
        let value = self.node(event, depth, locate);
        if locate {
            self.path.pop();
        }
        value
    }

    fn node(&mut self, event: Event, depth: usize, locate: bool) -> Result<Value, String> {
        if depth > 128 {
            return Err("YAML nesting limit reached".into());
        }
        if locate {
            let locations = self.locations.as_mut().expect("collecting YAML locations");
            let marker = self.marker.expect("YAML event location");
            locations.markers.insert(self.path.clone(), marker);
            if let Event::Alias(id) = &event {
                locations.aliases.insert(self.path.clone(), *id);
            }
        }
        let (anchor, value) = match event {
            Event::Scalar(s, style, id, tag) => (id, scalar(s, style, yaml_tag(tag.as_ref())?)?),
            Event::SequenceStart(id, tag) => {
                if !matches!(yaml_tag(tag.as_ref())?, None | Some("seq")) {
                    return Err("unexpected YAML sequence tag".into());
                }
                let mut items = Vec::new();
                loop {
                    let event = self.next()?;
                    if event == Event::SequenceEnd {
                        break;
                    }
                    items.push(self.child(
                        event,
                        depth + 1,
                        PathPart::Index(items.len()),
                        locate,
                    )?);
                }
                (id, Value::Array(items))
            }
            Event::MappingStart(id, tag) => {
                if !matches!(yaml_tag(tag.as_ref())?, None | Some("map")) {
                    return Err("unexpected YAML mapping tag".into());
                }
                let mut map = Map::new();
                let mut seen = HashSet::new();
                loop {
                    let key = self.next()?;
                    if key == Event::MappingEnd {
                        break;
                    }
                    // The YAML parser compares scalar keys before document.toJS
                    // coerces them to JS object member names. Alias nodes are distinct keys.
                    if locate && map.is_empty() {
                        // A block mapping starts at its first key. yaml-rust2 can report the
                        // following colon as MappingStart. Flow maps start at the earlier '{'.
                        let first = self.marker.expect("first YAML mapping key");
                        let location = self.locations.as_mut().expect("collecting YAML locations")
                            .markers.get_mut(&self.path).expect("start of YAML mapping");
                        if first.index() < location.index() {
                            *location = first;
                        }
                    }
                    let alias = matches!(key, Event::Alias(_));
                    let (kind, key) = match self.node(key, depth + 1, false)? {
                        Value::String(s) => ("str", s),
                        Value::Number(n) => (
                            "number",
                            crate::scalar_ops::number_text(n.as_f64().expect("finite YAML number")),
                        ),
                        Value::Bool(value) => ("bool", value.to_string()),
                        Value::Null => ("null", String::new()),
                        _ => {
                            return Err(
                                "complex YAML keys require a native configuration key".into()
                            )
                        }
                    };
                    if !alias && !seen.insert((kind, key.clone())) {
                        return Err(format!("duplicate YAML key {key}"));
                    }
                    let event = self.next()?;
                    let value = if locate {
                        self.child(event, depth + 1, PathPart::Key(key.clone()), true)?
                    } else {
                        self.node(event, depth + 1, false)?
                    };
                    map.insert(key, value);
                }
                (id, Value::Object(map))
            }
            Event::Alias(id) => {
                let value = self
                    .anchors
                    .get(&id)
                    .ok_or("unresolved or cyclic YAML alias")?;
                // Charge expanded aliases before cloning, bounding recursive anchor expansion.
                self.expanded = self
                    .expanded
                    .saturating_add(serde_json::to_vec(value).map_err(|e| e.to_string())?.len());
                if self.expanded > 8 * 1024 * 1024 {
                    return Err("YAML alias expansion limit reached".into());
                }
                return Ok(value.clone());
            }
            _ => return Err(format!("unexpected YAML event {event:?}")),
        };
        if anchor != 0 {
            self.anchors.insert(anchor, value.clone());
            if locate {
                self.locations
                    .as_mut()
                    .expect("collecting YAML locations")
                    .anchors
                    .insert(anchor, self.path.clone());
            }
        }
        Ok(value)
    }
}

pub(crate) fn document(text: &str) -> Result<Value, String> {
    parse_document(text, false)
        .map(|doc| doc.value)
        .map_err(|error| error.message)
}

pub(crate) fn located_document(text: &str) -> Result<LocatedDocument, LocatedError> {
    parse_document(text, true)
}

fn parse_document(text: &str, locate: bool) -> Result<LocatedDocument, LocatedError> {
    let mut doc = Document {
        parser: Parser::new(text.chars()),
        anchors: HashMap::new(),
        expanded: 0,
        marker: None,
        path: Vec::new(),
        locations: locate.then(Locations::default),
    };
    let parsed = (|| {
        let stream = doc.next()?;
        let start = doc.next()?;
        if locate && stream == Event::StreamStart && start == Event::StreamEnd {
            return Ok(Value::Null);
        }
        if stream != Event::StreamStart || start != Event::DocumentStart {
            return Err("expected a top-level YAML array of loader patch entries".into());
        }
        let start = doc.next()?;
        let value = doc.node(start, 0, locate)?;
        if doc.next()? != Event::DocumentEnd || doc.next()? != Event::StreamEnd {
            return Err("expected a single YAML document".into());
        }
        Ok(value)
    })();
    match parsed {
        Ok(value) => Ok(LocatedDocument {
            value,
            locations: doc.locations.unwrap_or_default(),
        }),
        Err(message) => Err(LocatedError {
            message,
            position: doc
                .marker
                .filter(|_| locate)
                .map(|marker| source_position(text, marker)),
        }),
    }
}

pub(crate) fn patches(text: &str) -> Result<Vec<Map<String, Value>>, String> {
    let Value::Array(entries) = document(text)? else {
        return Err("expected a top-level YAML array of loader patch entries".into());
    };
    entries
        .into_iter()
        .enumerate()
        .map(|(i, e)| match e {
            Value::Object(obj) => Ok(obj),
            _ => Err(format!("overlay entry {} must be a mapping", i + 1)),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finite_scalars_and_mapping_keys_match_the_pinned_include() {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Case {
            yaml: String,
            json: Option<String>,
            #[serde(default)]
            error: bool,
            #[serde(default)]
            negative_zero: bool,
        }
        let inputs: Vec<Case> =
            serde_json::from_str(include_str!("../../tools/profile-yaml-scalar-cases.json"))
                .unwrap();
        for input in inputs {
            let result = document(&input.yaml);
            if input.error {
                assert!(result.is_err(), "{}", input.yaml);
            } else {
                let value = result.unwrap();
                assert_eq!(
                    crate::entry_yaml::snapshot(&value),
                    input.json.unwrap(),
                    "{}",
                    input.yaml
                );
                assert_eq!(
                    value
                        .as_f64()
                        .is_some_and(|n| n == 0.0 && n.is_sign_negative()),
                    input.negative_zero,
                    "{}",
                    input.yaml
                );
            }
        }
    }

    #[test]
    fn preserve_owned_expressions_and_quoted_boolean() {
        let rows = patches("- id: demo\n  disabled: !!js 'ctx.flag'\n  config: 'false'\n").unwrap();
        assert_eq!(rows[0]["disabled"], json!({"__jsExpr":"ctx.flag"}));
        assert_eq!(rows[0]["config"], "false");
        assert!(patches("- id: x\n  id: y\n").is_err());
        assert!(patches("[]\n---\n[]\n").is_err());
    }
}
