import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
"""Wire native projection units into the registry overrides (projection_fold.rs, projection_cache.rs)."""
import re
B = f'{FACTORY}/dsh-rust-port-checks/core-session-host/overrides/runtime/src/'

def edit(path, pairs):
    s = open(B + path).read()
    for old, new in pairs:
        assert s.count(old) == 1, (path, old[:80], s.count(old))
        s = s.replace(old, new)
    open(B + path, 'w').write(s)

edit('projection_cache.rs', [
    ('#[path = "projection_fold.rs"]\nmod fold;',
     '#[path = "projection_fold.rs"]\nmod fold;\n#[path = "projection_native.rs"]\npub mod native;'),
    ('''pub struct ProjectionCache {
    backend: DomainStorage,
    units: Vec<&'static Projection>,
}''', '''pub struct ProjectionCache {
    backend: DomainStorage,
    units: Vec<CacheUnit>,
}

/// One summary unit as the checkpoint reader sees it: its key, its state
/// version (a persisted row of another version is skipped), and its reader.
pub(crate) struct CacheUnit {
    pub(crate) key: &'static str,
    pub(crate) version: u64,
    unit: fold::Unit,
}
impl CacheUnit {
    pub(crate) fn read(&self, raw: &RawValue) -> Option<Raw> {
        match &self.unit {
            fold::Unit::Generated(unit) => unit.read(raw),
            fold::Unit::Native(unit) => unit.read(raw),
        }
    }
}'''),
    ('''        let units = registry
            .units
            .into_iter()
            .filter(|unit| unit.summary)
            .collect();''', '''        let units = registry
            .units
            .into_iter()
            .filter(|unit| unit.summary())
            .map(|unit| CacheUnit { key: unit.key(), version: unit.version(), unit })
            .collect();'''),
    ("    pub(crate) units: &'a [&'static Projection],", "    pub(crate) units: &'a [CacheUnit],"),
])

edit('projection_fold.rs', [
    ('''#[derive(Clone)]
pub struct ProjectionRegistry {
    pub(super) units: Vec<&'static Projection>,
}''', '''/// One registered unit: generated from a pinned TypeScript definition, or a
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
}'''),
    ('''        Self {
            units: DEFINITIONS
                .iter()
                .filter(|unit| enabled(unit.owner))
                .collect(),
        }
    }''', '''        let mut units: Vec<Unit> = DEFINITIONS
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
        Self { units }
    }

    /// Register one more native unit after the current ones (`register(definition)`).
    pub fn with_native(mut self, unit: std::sync::Arc<dyn super::native::Unit>) -> Self {
        self.units.retain(|existing| existing.key() != unit.key());
        self.units.push(Unit::Native(unit));
        self
    }'''),
    ('''        self.units.iter().filter(|unit| unit.summary).map(|unit| unit.key).collect()''',
     '''        self.units.iter().filter(|unit| unit.summary()).map(Unit::key).collect()'''),
    ('''    pub fn replay<'a>(
        &self,
        header: &Header,
        events: impl IntoIterator<Item = &'a RawValue>,
    ) -> Result<ProjectionBaseline, String> {
        let (_, baseline) = self.cursor(header, events)?;
        Ok(baseline)
    }

    /// Fold a Session's log and keep the unit states for [`Self::advance`].
    pub fn cursor<'a>(
        &self,
        header: &Header,
        events: impl IntoIterator<Item = &'a RawValue>,
    ) -> Result<(ProjectionCursor, ProjectionBaseline), String> {''', '''    pub fn replay<'a>(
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
        let native = self.units.iter().any(|unit| matches!(unit, Unit::Native(_)));
        // The original passes `SessionHeader` to `init`; only native units read it.
        let header_value =
            if native { serde_json::to_value(header).map_err(error)? } else { serde_json::Value::Null };'''),
    ('''        let mut states = self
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
        let mut raws = Vec::with_capacity(states.len());
        for (unit, state) in self.units.iter().zip(states) {
            let raw = state.raw()?;
            let view = unit
                .publish(raw.clone())
                .ok_or_else(|| format!("Invalid {} projection view", unit.key))?;
            values.insert(unit.key, view);
            raws.push(raw);
        }
        Ok((
            ProjectionCursor { states: raws, seq },
            ProjectionBaseline { as_of_seq: seq, values },
        ))''', '''        enum Folding {
            Generated(Js),
            Native(super::native::State),
        }
        let mut states = self
            .units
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
            let value: Option<serde_json::Value> =
                if native { Some(serde_json::from_str(event.get()).map_err(error)?) } else { None };
            for (unit, state) in self.units.iter().zip(&mut states) {
                match (unit, state) {
                    (Unit::Generated(unit), Folding::Generated(state)) => {
                        *state = (unit.apply)(state, &input)
                            .map_err(|e| format!("{} at seq {i}: {e}", unit.key))?;
                    }
                    (Unit::Native(unit), Folding::Native(state)) => {
                        unit.apply(state, value.as_ref().expect("native event value"))
                            .map_err(|e| format!("{} at seq {i}: {e}", unit.key()))?;
                    }
                    _ => unreachable!("unit and state kinds agree"),
                }
            }
            seq = i as i64;
        }
        let mut values = IndexMap::new();
        let mut kept = Vec::with_capacity(states.len());
        for (unit, state) in self.units.iter().zip(states) {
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
            ProjectionCursor { states: kept, seq },
            ProjectionBaseline { as_of_seq: seq, values },
        ))'''),
    ('''        let mut changes = Vec::new();
        for (unit, raw) in self.units.iter().zip(&mut cursor.states) {
            let state = Js::from_raw(raw)?;
            let next = (unit.apply)(&state, &input)
                .map_err(|e| format!("{} at seq {seq}: {e}", unit.key))?;
            // Identity views republish the state; record views build a new
            // object. Either way a changed state reference is a changed view.
            if next.same(&state) {
                continue;
            }
            *raw = next.raw()?;
            let view = unit
                .publish(raw.clone())
                .ok_or_else(|| format!("Invalid {} projection view", unit.key))?;
            changes.push((unit.key, view));
        }''', '''        let mut changes = Vec::new();
        let mut value: Option<serde_json::Value> = None;
        for (unit, slot) in self.units.iter().zip(&mut cursor.states) {
            match (unit, slot) {
                (Unit::Generated(unit), UnitState::Generated(raw)) => {
                    let state = Js::from_raw(raw)?;
                    let next = (unit.apply)(&state, &input)
                        .map_err(|e| format!("{} at seq {seq}: {e}", unit.key))?;
                    // Identity views republish the state; record views build a new
                    // object. Either way a changed state reference is a changed view.
                    if next.same(&state) {
                        continue;
                    }
                    *raw = next.raw()?;
                    let view = unit
                        .publish(raw.clone())
                        .ok_or_else(|| format!("Invalid {} projection view", unit.key))?;
                    changes.push((unit.key, view));
                }
                (Unit::Native(unit), UnitState::Native(state)) => {
                    if value.is_none() {
                        value = Some(serde_json::from_str(event.get()).map_err(error)?);
                    }
                    let changed = unit
                        .apply(state, value.as_ref().expect("event value"))
                        .map_err(|e| format!("{} at seq {seq}: {e}", unit.key()))?;
                    if changed {
                        changes.push((unit.key(), unit.view(state)?));
                    }
                }
                _ => return Err("Projection cursor does not match its registry".into()),
            }
        }'''),
    ('''pub struct ProjectionCursor {
    states: Vec<Raw>,
    seq: i64,
}''', '''pub struct ProjectionCursor {
    states: Vec<UnitState>,
    seq: i64,
}'''),
])
print("ok")
