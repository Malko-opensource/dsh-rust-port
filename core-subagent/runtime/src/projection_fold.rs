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

/// One registered unit: generated from a pinned TypeScript definition, or a
/// native adapter over a spine `ProjectionDefinition`.
#[derive(Clone)]
pub(crate) enum Unit {
    Generated(&'static Projection),
    Native(std::sync::Arc<dyn super::native::Unit>),
}
impl Unit {
    pub(crate) fn key(&self) -> &'static str {
        match self {
            Self::Generated(unit) => unit.key,
            Self::Native(unit) => unit.key(),
        }
    }
    pub(crate) fn version(&self) -> u64 {
        match self {
            Self::Generated(unit) => unit.version,
            Self::Native(unit) => unit.version(),
        }
    }
    pub(crate) fn summary(&self) -> bool {
        match self {
            Self::Generated(unit) => unit.summary,
            Self::Native(unit) => unit.summary(),
        }
    }
}

/// A unit's state between events: wire text for generated folds (so the
/// cursor is `Send`), the definition's own value for native ones.
enum UnitState {
    Generated(Raw),
    Native(super::native::State),
}

#[derive(Clone)]
pub struct ProjectionRegistry {
    pub(super) units: Vec<Unit>,
    /// The plugin host's `sessionProjections`: its client-visible units join
    /// the configured ones while they are registered ([`Self::with_live`]).
    live: Option<std::sync::Arc<crate::plugin_host::registries::projections::SessionProjections>>,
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
        let mut units: Vec<Unit> = DEFINITIONS
            .iter()
            .filter(|unit| enabled(unit.owner))
            .map(Unit::Generated)
            .collect();
        units.extend(
            super::native::units()
                .into_iter()
                .filter(|unit| enabled(unit.owner()))
                .map(Unit::Native),
        );
        Self { units, live: None }
    }

    /// Serve the client-visible units registered on the plugin host's
    /// `sessionProjections` too (`register(definition)` with `wire`), read at
    /// each fold: a unit registered later joins the next cursor or replay; a
    /// released one leaves it. A configured unit of the same key wins (it
    /// also reads persisted checkpoints). A cursor keeps the units it started
    /// with.
    pub fn with_live(
        mut self,
        projections: std::sync::Arc<crate::plugin_host::registries::projections::SessionProjections>,
    ) -> Self {
        self.live = Some(projections);
        self
    }

    /// The configured units, then the live ones of other keys.
    fn current(&self) -> Vec<Unit> {
        let Some(live) = &self.live else {
            return self.units.clone();
        };
        let mut units = self.units.clone();
        for unit in live.wire_units() {
            if !units.iter().any(|known| known.key() == unit.key()) {
                units.push(Unit::Native(unit));
            }
        }
        units
    }

    /// Register one more native unit after the current ones (`register(definition)`).
    pub fn with_native(mut self, unit: std::sync::Arc<dyn super::native::Unit>) -> Self {
        self.units.retain(|existing| existing.key() != unit.key());
        self.units.push(Unit::Native(unit));
        self
    }
    /// Whether a unit with `key` is registered.
    pub fn has(&self, key: &str) -> bool {
        self.current().iter().any(|unit| unit.key() == key)
    }

    /// Keys of the units whose views a Session list row carries (`summaryKeys()`).
    pub fn summary_keys(&self) -> Vec<&'static str> {
        self.current().iter().filter(|unit| unit.summary()).map(Unit::key).collect()
    }

    pub fn replay<'a>(
        &self,
        header: &Header,
        events: impl IntoIterator<Item = &'a RawValue>,
    ) -> Result<ProjectionBaseline, String> {
        let (_, baseline) = self.cursor(header, events)?;
        Ok(baseline)
    }

    /// [`Self::replay`] of one Session snapshot, with its fork-inherited event count.
    pub fn replay_snapshot(
        &self,
        header: &Header,
        snapshot: &crate::session_history::Snapshot,
    ) -> Result<ProjectionBaseline, String> {
        let (_, baseline) = self.cursor_at(header, snapshot.inherited_count() as u64, snapshot.event_wires())?;
        Ok(baseline)
    }

    /// [`Self::cursor`] of one Session snapshot, with its fork-inherited event count.
    pub fn cursor_snapshot(
        &self,
        header: &Header,
        snapshot: &crate::session_history::Snapshot,
    ) -> Result<(ProjectionCursor, ProjectionBaseline), String> {
        self.cursor_at(header, snapshot.inherited_count() as u64, snapshot.event_wires())
    }

    /// [`Self::cursor_snapshot`] over the first `count` events only.
    pub fn cursor_prefix(
        &self,
        header: &Header,
        snapshot: &crate::session_history::Snapshot,
        count: usize,
    ) -> Result<(ProjectionCursor, ProjectionBaseline), String> {
        self.cursor_at(header, snapshot.inherited_count() as u64, snapshot.event_wires().take(count))
    }

    /// [`Self::cursor`] of a log carried by a signal, with its fork-inherited event count.
    pub fn cursor_events<'a>(
        &self,
        header: &Header,
        inherited_event_count: u64,
        events: impl IntoIterator<Item = &'a RawValue>,
    ) -> Result<(ProjectionCursor, ProjectionBaseline), String> {
        self.cursor_at(header, inherited_event_count, events)
    }

    /// Fold a Session's log and keep the unit states for [`Self::advance`].
    pub fn cursor<'a>(
        &self,
        header: &Header,
        events: impl IntoIterator<Item = &'a RawValue>,
    ) -> Result<(ProjectionCursor, ProjectionBaseline), String> {
        self.cursor_at(header, 0, events)
    }

    fn cursor_at<'a>(
        &self,
        header: &Header,
        inherited_event_count: u64,
        events: impl IntoIterator<Item = &'a RawValue>,
    ) -> Result<(ProjectionCursor, ProjectionBaseline), String> {
        let units = self.current();
        let native = units.iter().any(|unit| matches!(unit, Unit::Native(_)));
        // The original passes `SessionHeader` to `init`; only native units read it.
        let header_value =
            if native { serde_json::to_value(header).map_err(error)? } else { serde_json::Value::Null };
        let mut fields = Fields::new();
        for (key, text) in [("agentPreset", &header.agent_preset), ("cwd", &header.cwd)] {
            if let Some(text) = text {
                fields.insert(key.into(), to_raw_value(text).map_err(error)?);
            }
        }
        let header = Input::new(fields);
        enum Folding {
            Generated(Js),
            Native(super::native::State),
        }
        let mut states = units
            .iter()
            .map(|unit| match unit {
                Unit::Generated(unit) => (unit.init)(&header).map(Folding::Generated),
                Unit::Native(unit) => Ok(Folding::Native(unit.init(&header_value, inherited_event_count))),
            })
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
            // Only an event some native unit folds is decoded as a JSON value:
            // wire text such as an unpaired surrogate escape elsewhere stays valid.
            let value: Option<serde_json::Value> = match native_reader(&units, &input) {
                true => Some(serde_json::from_str(event.get()).map_err(error)?),
                false => None,
            };
            for (unit, state) in units.iter().zip(&mut states) {
                match (unit, state) {
                    (Unit::Generated(unit), Folding::Generated(state)) => {
                        *state = (unit.apply)(state, &input)
                            .map_err(|e| format!("{} at seq {i}: {e}", unit.key))?;
                    }
                    (Unit::Native(unit), Folding::Native(state)) => {
                        if let Some(value) = value.as_ref().filter(|_| reads(unit.as_ref(), &input)) {
                            unit.apply(state, value).map_err(|e| format!("{} at seq {i}: {e}", unit.key()))?;
                        }
                    }
                    _ => unreachable!("unit and state kinds agree"),
                }
            }
            seq = i as i64;
        }
        let mut values = IndexMap::new();
        let mut kept = Vec::with_capacity(states.len());
        for (unit, state) in units.iter().zip(states) {
            match (unit, state) {
                (Unit::Generated(unit), Folding::Generated(state)) => {
                    let raw = state.raw()?;
                    let view = unit
                        .publish(raw.clone())
                        .ok_or_else(|| format!("Invalid {} projection view", unit.key))?;
                    values.insert(unit.key, view);
                    kept.push(UnitState::Generated(raw));
                }
                (Unit::Native(unit), Folding::Native(state)) => {
                    values.insert(unit.key(), unit.view(&state)?);
                    kept.push(UnitState::Native(state));
                }
                _ => unreachable!("unit and state kinds agree"),
            }
        }
        Ok((
            ProjectionCursor { units, states: kept, seq, frozen_from: None, failure: None },
            ProjectionBaseline { as_of_seq: seq, values },
        ))
    }

    /// Drive one committed event (`SessionProjectionRegistry.drive`): every unit
    /// whose state changed by identity publishes its new view, in unit order.
    ///
    /// A unit whose fold or view fails stops the event there, as the
    /// original's throw does: the changes of the units before it are still
    /// returned (its `finally` publishes them), and from then on only those
    /// earlier units fold; the failing unit and every later one stay at their
    /// last good state (the original's catch-up re-throws on every later
    /// event). The failure is reported once through
    /// [`ProjectionCursor::take_failure`]. `Err` is a framing error only.
    pub fn advance(
        &self,
        cursor: &mut ProjectionCursor,
        event: &RawValue,
    ) -> Result<Vec<(&'static str, Raw)>, String> {
        let input = Input::new(serde_json::from_str(event.get()).map_err(error)?);
        let seq = cursor.seq + 1;
        if input
            .fields
            .get("seq")
            .and_then(|v| serde_json::from_str::<f64>(v.get()).ok())
            != Some(seq as f64)
        {
            return Err(format!("Projection drive expected event sequence {seq}"));
        }
        if cursor.units.len() != cursor.states.len() {
            return Err("Projection cursor does not match its registry".into());
        }
        let mut changes = Vec::new();
        let mut value: Option<serde_json::Value> = None;
        let live = cursor.frozen_from.unwrap_or(cursor.units.len());
        for (index, (unit, slot)) in cursor.units.iter().zip(&mut cursor.states).enumerate().take(live) {
            let folded: Result<Option<(&'static str, Raw)>, String> = (|| match (unit, slot) {
                (Unit::Generated(unit), UnitState::Generated(raw)) => {
                    let state = Js::from_raw(raw)?;
                    let next = (unit.apply)(&state, &input)
                        .map_err(|e| format!("{} at seq {seq}: {e}", unit.key))?;
                    // Identity views republish the state; record views build a new
                    // object. Either way a changed state reference is a changed view.
                    if next.same(&state) {
                        return Ok(None);
                    }
                    let next = next.raw()?;
                    let view = unit
                        .publish(next.clone())
                        .ok_or_else(|| format!("Invalid {} projection view", unit.key))?;
                    *raw = next;
                    Ok(Some((unit.key, view)))
                }
                (Unit::Native(unit), UnitState::Native(state)) => {
                    if !reads(unit.as_ref(), &input) {
                        return Ok(None);
                    }
                    if value.is_none() {
                        value = Some(serde_json::from_str(event.get()).map_err(error)?);
                    }
                    let changed = unit
                        .apply(state, value.as_ref().expect("event value"))
                        .map_err(|e| format!("{} at seq {seq}: {e}", unit.key()))?;
                    Ok(if changed { Some((unit.key(), unit.view(state)?)) } else { None })
                }
                _ => Err("Projection cursor does not match its registry".into()),
            })();
            match folded {
                Ok(Some(change)) => changes.push(change),
                Ok(None) => {}
                Err(failure) => {
                    cursor.frozen_from = Some(index);
                    cursor.failure = Some(failure);
                    break;
                }
            }
        }
        cursor.seq = seq;
        Ok(changes)
    }
}

/// Unit states between committed events, kept as wire text so the cursor is `Send`.
pub struct ProjectionCursor {
    /// The units the cursor started with ([`ProjectionRegistry::with_live`]).
    units: Vec<Unit>,
    states: Vec<UnitState>,
    seq: i64,
    /// The first unit whose fold failed; it and every later unit no longer fold.
    frozen_from: Option<usize>,
    /// A fold failure not yet reported.
    failure: Option<String>,
}
impl ProjectionCursor {
    pub fn seq(&self) -> i64 {
        self.seq
    }
    /// The fold failure the last [`ProjectionRegistry::advance`] hit, once.
    pub fn take_failure(&mut self) -> Option<String> {
        self.failure.take()
    }
}

/// The committed event's `type`, when it is a string.
fn event_type(input: &Input) -> Option<String> {
    serde_json::from_str::<String>(input.fields.get("type")?.get()).ok()
}

fn reads(unit: &dyn super::native::Unit, input: &Input) -> bool {
    event_type(input).is_some_and(|name| unit.reads(&name))
}

fn native_reader(units: &[Unit], input: &Input) -> bool {
    units.iter().any(|unit| matches!(unit, Unit::Native(unit) if reads(unit.as_ref(), input)))
}
