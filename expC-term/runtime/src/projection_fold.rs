//! Values used while one pinned TypeScript projection folds a log. Object
//! references are local to that fold. Only the finished JSON leaves the worker.
use super::{definitions::DEFINITIONS, Projection};
use crate::data_values::{Object, Value};
use crate::session_files::Header;
use crate::session_history::Fields;
use crate::wire::{WireMap, WireText};
use indexmap::IndexMap;
use serde::Serialize;
use serde_json::value::{to_raw_value, RawValue};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[path = "projection_fold_contract.rs"]
pub(super) mod compiled;

type Raw = Box<RawValue>;
#[derive(Clone, Default)]
pub(super) struct Js(Option<Value>);
impl Js {
    fn missing() -> Self {
        Self(None)
    }
    fn null() -> Self {
        Self(Some(Value::Null))
    }
    fn boolean(value: bool) -> Self {
        Self(Some(Value::Bool(value)))
    }
    fn text(value: &str) -> Self {
        Self(Some(Value::Text(value.encode_utf16().collect())))
    }
    fn object(object: Object) -> Self {
        Self(Some(Value::Object(Rc::new(RefCell::new(object)))))
    }
    fn nullish(&self) -> bool {
        matches!(self.0, None | Some(Value::Null))
    }
    fn truthy(&self) -> bool {
        match &self.0 {
            None | Some(Value::Null) => false,
            Some(Value::Bool(b)) => *b,
            Some(Value::Number(n)) => *n != 0.0 && !n.is_nan(),
            Some(Value::Text(text)) => !text.is_empty(),
            _ => true,
        }
    }
    fn same(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (None, None) | (Some(Value::Null), Some(Value::Null)) => true,
            (Some(Value::Bool(a)), Some(Value::Bool(b))) => a == b,
            (Some(Value::Number(a)), Some(Value::Number(b))) => a == b,
            (Some(Value::Text(a)), Some(Value::Text(b))) => a == b,
            (Some(Value::Array(a)), Some(Value::Array(b))) => Rc::ptr_eq(a, b),
            (Some(Value::Object(a)), Some(Value::Object(b))) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
    fn field(&self, name: &str) -> Result<Self, String> {
        match &self.0 {
            Some(Value::Object(o)) => Ok(Self(
                o.borrow()
                    .get(&name.encode_utf16().collect::<Vec<_>>())
                    .cloned(),
            )),
            _ if self.nullish() => Err(format!(
                "Cannot read projection field {name} of null or undefined"
            )),
            _ => Ok(Self::missing()),
        }
    }
    fn optional(&self, name: &str) -> Result<Self, String> {
        if self.nullish() {
            Ok(Self::missing())
        } else {
            self.field(name)
        }
    }
    fn from_raw(raw: &RawValue) -> Result<Self, String> {
        let value = match raw.get().as_bytes().first() {
            Some(b'{') => {
                let fields: WireMap<Raw> = serde_json::from_str(raw.get()).map_err(error)?;
                let mut object = Object::default();
                for (key, v) in fields.entries() {
                    if let Some(value) = Self::from_raw(v)?.0 {
                        object.set(key.0.clone(), value);
                    }
                }
                return Ok(Self::object(object));
            }
            Some(b'[') => {
                let values: Vec<Raw> = serde_json::from_str(raw.get()).map_err(error)?;
                let mut result = Vec::with_capacity(values.len());
                for raw in values {
                    result.push(Self::from_raw(&raw)?.0.ok_or("Undefined array member")?);
                }
                Value::Array(Rc::new(RefCell::new(result)))
            }
            Some(b'"') => Value::Text(
                serde_json::from_str::<WireText>(raw.get())
                    .map_err(error)?
                    .0,
            ),
            Some(b'n') => Value::Null,
            Some(b't') => Value::Bool(true),
            Some(b'f') => Value::Bool(false),
            _ => Value::Number(serde_json::from_str(raw.get()).map_err(error)?),
        };
        Ok(Self(Some(value)))
    }
    fn raw(&self) -> Result<Raw, String> {
        match self.0.as_ref().ok_or("Projection returned undefined")? {
            Value::Null => to_raw_value(&()),
            Value::Bool(v) => to_raw_value(v),
            Value::Number(v) => to_raw_value(v),
            Value::Text(v) => to_raw_value(&WireText(v.clone())),
            Value::Array(a) => {
                let values: Vec<_> = a
                    .borrow()
                    .iter()
                    .map(|v| Self(Some(v.clone())).raw())
                    .collect::<Result<_, _>>()?;
                to_raw_value(&values)
            }
            Value::Object(o) => {
                let mut result = WireMap::default();
                let fields = o.borrow();
                for key in fields.own_keys() {
                    if let Some(v) = fields.get(key) {
                        result.insert(WireText(key.to_vec()), Self(Some(v.clone())).raw()?);
                    }
                }
                to_raw_value(&result)
            }
        }
        .map_err(error)
    }
}
fn error(e: serde_json::Error) -> String {
    e.to_string()
}
fn insert(object: &mut Object, name: &str, value: Js) {
    let key: Vec<_> = name.encode_utf16().collect();
    if let Some(value) = value.0 {
        object.set(key, value);
    } else {
        object.delete(&key);
    }
}
fn spread(target: &mut Object, value: Js) -> Result<(), String> {
    if let Some(Value::Object(fields)) = value.0 {
        let fields = fields.borrow();
        for key in fields.own_keys() {
            if let Some(v) = fields.get(key) {
                target.set(key.to_vec(), v.clone());
            }
        }
    } else if !value.nullish() {
        return Err("Expected an object projection spread".into());
    }
    Ok(())
}

pub(super) struct Input {
    fields: Fields,
    decoded: RefCell<HashMap<&'static str, Js>>,
}
impl Input {
    fn new(fields: Fields) -> Self {
        Self {
            fields,
            decoded: RefCell::default(),
        }
    }
    // Unrelated events typically consult only their type. Leave large message bodies on the wire.
    fn text_matches(&self, path: &[&str], text: &str) -> Result<bool, String> {
        let (key, rest) = path.split_first().ok_or("Empty projection field path")?;
        let mut value: Option<&RawValue> = self.fields.get(*key).map(|v| v.as_ref());
        for key in rest {
            let raw = value.filter(|v| v.get() != "null").ok_or_else(|| {
                format!("Cannot read projection field {key} of null or undefined")
            })?;
            // Borrow child slices so consulting data.source.kind never copies the message contents.
            value = if raw.get().starts_with('{') {
                let map: HashMap<WireText, &RawValue> =
                    serde_json::from_str(raw.get()).map_err(error)?;
                map.get(&WireText(key.encode_utf16().collect())).copied()
            } else {
                None
            };
        }
        match value.filter(|v| v.get().starts_with('"')) {
            Some(raw) => Ok(serde_json::from_str::<WireText>(raw.get())
                .map_err(error)?
                .0
                .into_iter()
                .eq(text.encode_utf16())),
            None => Ok(false),
        }
    }
    fn field(&self, key: &'static str) -> Result<Js, String> {
        if let Some(v) = self.decoded.borrow().get(key) {
            return Ok(v.clone());
        }
        let v = self
            .fields
            .get(key)
            .map(|raw| Js::from_raw(raw))
            .transpose()?
            .unwrap_or_default();
        self.decoded.borrow_mut().insert(key, v.clone());
        Ok(v)
    }
}

#[derive(Clone)]
pub struct ProjectionRegistry {
    pub(super) units: Vec<&'static Projection>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectionBaseline {
    pub as_of_seq: i64,
    pub values: IndexMap<&'static str, Raw>,
}
/// Advance the generated selection reducer without retaining its local JS objects.
pub(crate) fn advance_model_selection(raw: Option<&RawValue>, row: Fields) -> Result<Raw, String> {
    let input = Input::new(row);
    let state = match raw {
        Some(raw) => Js::from_raw(raw)?,
        None => compiled::fold_modelSelection_init(&input)?,
    };
    compiled::fold_modelSelection_apply(&state, &input)?.raw()
}

impl ProjectionRegistry {
    pub fn configured(mut enabled: impl FnMut(&str) -> bool) -> Self {
        Self {
            units: DEFINITIONS
                .iter()
                .filter(|unit| enabled(unit.owner))
                .collect(),
        }
    }
    pub fn replay<'a>(
        &self,
        header: &Header,
        events: impl IntoIterator<Item = &'a RawValue>,
    ) -> Result<ProjectionBaseline, String> {
        let mut fields = Fields::new();
        for (key, text) in [("agentPreset", &header.agent_preset), ("cwd", &header.cwd)] {
            if let Some(text) = text {
                fields.insert(key.into(), to_raw_value(text).map_err(error)?);
            }
        }
        let header = Input::new(fields);
        let mut states = self
            .units
            .iter()
            .map(|u| (u.init)(&header))
            .collect::<Result<Vec<_>, _>>()?;
        let mut seq = -1;
        for (i, event) in events.into_iter().enumerate() {
            let input = Input::new(serde_json::from_str(event.get()).map_err(error)?);
            if input
                .fields
                .get("seq")
                .and_then(|v| serde_json::from_str::<f64>(v.get()).ok())
                != Some(i as f64)
            {
                return Err(format!("Projection restore expected event sequence {i}"));
            }
            for (unit, state) in self.units.iter().zip(&mut states) {
                *state = (unit.apply)(state, &input)
                    .map_err(|e| format!("{} at seq {i}: {e}", unit.key))?;
            }
            seq = i as i64;
        }
        let mut values = IndexMap::new();
        for (unit, state) in self.units.iter().zip(states) {
            let view = unit
                .publish(state.raw()?)
                .ok_or_else(|| format!("Invalid {} projection view", unit.key))?;
            values.insert(unit.key, view);
        }
        Ok(ProjectionBaseline {
            as_of_seq: seq,
            values,
        })
    }
}
