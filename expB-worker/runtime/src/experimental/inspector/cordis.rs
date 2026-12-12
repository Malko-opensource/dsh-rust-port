//! `shared/cordis/snapshot.ts`, `shared/cordis/model.ts` and the read side of
//! `worker/inspection/cordis-store.ts`: the composition tree a source publishes as retained state
//! on `cordis/tree`, validated with the original rules and read back without object handles.

use super::json::{exact_keys, exact_object, wire_id};
use super::network_store::{IngestedRecord, SourceDescriptor};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

pub const CORDIS_TREE_TOPIC: &str = "cordis/tree";
pub const CORDIS_TREE_SCHEMA_VERSION: u64 = 0;
pub const CORDIS_TREE_MAX_DEPTH: usize = 256;

struct ParseState {
    count: u64,
    handles: HashSet<String>,
    fiber_uids: HashSet<u64>,
}

/// `parseCordisTreeSnapshot`: returns the snapshot unchanged when valid.
pub fn parse_cordis_tree_snapshot(value: &Value, max_nodes: u64) -> Result<Value, String> {
    let record = exact_object(value, &["schemaVersion", "revision", "objectRegistryId", "root", "truncated"], "Cordis tree")?;
    let revision_ok = record.get("revision").and_then(Value::as_u64).is_some_and(|r| r >= 1 && r <= 9_007_199_254_740_991);
    if record.get("schemaVersion").and_then(Value::as_u64) != Some(CORDIS_TREE_SCHEMA_VERSION)
        || !revision_ok
        || !record.get("truncated").is_some_and(Value::is_boolean)
    {
        return Err("inspector protocol: invalid Cordis tree header".into());
    }
    let mut state = ParseState { count: 0, handles: HashSet::new(), fiber_uids: HashSet::new() };
    let root = record.get("root").unwrap_or(&Value::Null);
    let kind = parse_node(root, &mut state, max_nodes, 0)?;
    if kind != "context" {
        return Err("inspector protocol: Cordis tree root must be a Context".into());
    }
    wire_id(record.get("objectRegistryId").unwrap_or(&Value::Null), "objectRegistryId")?;
    Ok(value.clone())
}

fn parse_node(value: &Value, state: &mut ParseState, max_nodes: u64, depth: usize) -> Result<&'static str, String> {
    if depth > CORDIS_TREE_MAX_DEPTH {
        return Err("inspector protocol: Cordis tree exceeds the depth limit".into());
    }
    state.count += 1;
    if state.count > max_nodes {
        return Err(format!("inspector protocol: Cordis tree exceeds {max_nodes} nodes"));
    }
    let map = value.as_object();
    let kind = match map.and_then(|m| m.get("kind")).and_then(Value::as_str) {
        Some("context") => "context",
        Some("fiber") => "fiber",
        _ => return Err("inspector protocol: Cordis tree node must have a known kind".into()),
    };
    let map = map.expect("kind read from an object");
    let handle = wire_id(map.get("objectHandle").unwrap_or(&Value::Null), "objectHandle")?;
    if !state.handles.insert(handle) {
        return Err("inspector protocol: Cordis tree repeats an object handle".into());
    }
    let children = map
        .get("children")
        .and_then(Value::as_array)
        .ok_or("inspector protocol: Cordis tree node children must be an array")?;
    if kind == "context" {
        exact_keys(map, &["kind", "objectHandle", "children"], "Context tree node")?;
        for child in children {
            parse_node(child, state, max_nodes, depth + 1)?;
        }
        return Ok(kind);
    }
    exact_keys(map, &["kind", "objectHandle", "uid", "children"], "Fiber tree node")?;
    let uid = map
        .get("uid")
        .and_then(Value::as_u64)
        .filter(|u| *u >= 1 && *u <= 9_007_199_254_740_991)
        .ok_or("inspector protocol: Cordis Fiber uid must be a positive safe integer")?;
    if !state.fiber_uids.insert(uid) {
        return Err("inspector protocol: Cordis tree repeats a Fiber uid".into());
    }
    if children.len() != 1 {
        return Err("inspector protocol: Cordis Fiber must own exactly one Context".into());
    }
    if parse_node(&children[0], state, max_nodes, depth + 1)? != "context" {
        return Err("inspector protocol: Cordis Fiber child must be a Context".into());
    }
    Ok(kind)
}

/// Snapshot node -> `CordisRuntimeNode` (object handles removed).
fn project(node: &Value) -> Value {
    let children: Vec<Value> = node.get("children").and_then(Value::as_array).map(|c| c.iter().map(project).collect()).unwrap_or_default();
    let mut out = Map::new();
    out.insert("kind".into(), node.get("kind").cloned().unwrap_or(Value::Null));
    if let Some(uid) = node.get("uid") {
        out.insert("uid".into(), uid.clone());
    }
    out.insert("children".into(), Value::Array(children));
    Value::Object(out)
}

struct Realm {
    source: SourceDescriptor,
    snapshot: Value,
    disconnected: Option<String>,
}

/// Host and Client composition trees.
pub struct CordisTreeStore {
    max_nodes: u64,
    max_disconnected: usize,
    realms: Vec<Realm>,
}

impl CordisTreeStore {
    pub fn new(max_nodes: u64, max_disconnected: u64) -> Self {
        Self { max_nodes, max_disconnected: max_disconnected as usize, realms: Vec::new() }
    }

    /// Accept the highest valid revision in `records`; returns whether the tree changed.
    pub fn append(&mut self, source: &SourceDescriptor, records: &[IngestedRecord]) -> Result<bool, String> {
        let mut latest: Option<Value> = None;
        for record in records.iter().filter(|r| r.topic == CORDIS_TREE_TOPIC) {
            let candidate = parse_cordis_tree_snapshot(&record.payload, self.max_nodes)?;
            if latest.as_ref().map_or(true, |l| revision(&candidate) > revision(l)) {
                latest = Some(candidate);
            }
        }
        let Some(snapshot) = latest else { return Ok(false) };
        let current = self.realms.iter().position(|r| r.source.source_id == source.source_id);
        if let Some(index) = current {
            let realm = &self.realms[index];
            if realm.source.generation == source.generation && revision(&realm.snapshot) >= revision(&snapshot) {
                return Ok(false);
            }
            self.realms.remove(index);
        }
        self.realms.push(Realm { source: source.clone(), snapshot, disconnected: None });
        Ok(true)
    }

    /// Keep the last tree of a closed source as non-live, within `maxDisconnectedCordisTrees`.
    pub fn close(&mut self, source: &SourceDescriptor, reason: &str) {
        let Some(index) = self.realms.iter().position(|r| r.source.source_id == source.source_id) else { return };
        if self.realms[index].source.generation != source.generation || self.realms[index].disconnected.is_some() {
            return;
        }
        let mut realm = self.realms.remove(index);
        realm.disconnected = Some(reason.into());
        self.realms.push(realm);
        while self.realms.iter().filter(|r| r.disconnected.is_some()).count() > self.max_disconnected {
            let oldest = self.realms.iter().position(|r| r.disconnected.is_some()).expect("counted");
            self.realms.remove(oldest);
        }
    }

    /// `readTree()`: the consumer-neutral `CordisRuntimeTree`.
    pub fn read_tree(&self, selected_client: Option<&str>) -> Value {
        let realm = |r: &Realm| {
            let connection = match &r.disconnected {
                None => json!({ "state": "connected" }),
                Some(reason) => json!({ "state": "disconnected", "reason": reason }),
            };
            json!({
                "source": { "sourceId": r.source.source_id, "kind": r.source.kind, "label": r.source.label },
                "connection": connection, "revision": r.snapshot["revision"], "truncated": r.snapshot["truncated"],
                "root": project(&r.snapshot["root"]),
            })
        };
        let host = self.realms.iter().find(|r| r.source.kind == "host").map(realm).unwrap_or(Value::Null);
        let clients: Vec<Value> = self
            .realms
            .iter()
            .filter(|r| r.source.kind == "client" && selected_client.map_or(true, |id| r.source.source_id == id))
            .map(realm)
            .collect();
        json!({ "schemaVersion": 0, "host": host, "clients": clients })
    }
}

fn revision(snapshot: &Value) -> u64 {
    snapshot.get("revision").and_then(Value::as_u64).unwrap_or(0)
}

/// One plugin fiber as the host's plugin runtime reports it: `uid` > 0 and the uid of the
/// fiber whose context created it (`None` for children of the root context).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FiberRecord {
    pub uid: u64,
    pub parent: Option<u64>,
}

/// Host-side producer replacing `CordisTreeCollector` (`shared/cordis/collector.ts`) for the
/// Rust plugin host: the root Context owns one Fiber per top-level plugin, each Fiber owns its
/// Context, children sort by uid, and the node and byte limits truncate exactly as the
/// collector did (whole Fibers only, newest-last pruning).
pub struct CordisTreeProducer {
    registry_id: String,
    revision: u64,
    max_nodes: u64,
    max_bytes: usize,
}

impl CordisTreeProducer {
    pub fn new(max_nodes: u64, max_bytes: usize) -> Self {
        Self { registry_id: format!("host-{}", uuid::Uuid::new_v4()), revision: 0, max_nodes, max_bytes }
    }

    /// The next `cordis/tree` snapshot for `fibers`.
    pub fn snapshot(&mut self, fibers: &[FiberRecord]) -> Result<Value, String> {
        let mut sorted: Vec<FiberRecord> = fibers.iter().copied().filter(|f| f.uid > 0).collect();
        sorted.sort_by_key(|f| f.uid);
        let mut count = 0u64;
        let mut truncated = false;
        let mut root = self
            .context("c0".into(), None, &sorted, &mut count, &mut truncated, 0)
            .ok_or("inspector: maxNodes cannot retain the root Context")?;
        self.revision += 1;
        let mut snapshot = json!({
            "schemaVersion": CORDIS_TREE_SCHEMA_VERSION, "revision": self.revision,
            "objectRegistryId": self.registry_id, "root": root.clone(), "truncated": truncated,
        });
        while super::json::json_byte_length(&snapshot) > self.max_bytes {
            if !prune_last(&mut root) {
                break;
            }
            snapshot["root"] = root.clone();
            snapshot["truncated"] = Value::Bool(true);
        }
        if super::json::json_byte_length(&snapshot) > self.max_bytes {
            return Err("inspector: Cordis root exceeds the source-frame byte limit".into());
        }
        Ok(snapshot)
    }

    fn context(
        &self,
        handle: String,
        owner: Option<u64>,
        fibers: &[FiberRecord],
        count: &mut u64,
        truncated: &mut bool,
        depth: usize,
    ) -> Option<Value> {
        if *count >= self.max_nodes || depth > 100 {
            *truncated = true;
            return None;
        }
        *count += 1;
        let mut children = Vec::new();
        for fiber in fibers.iter().filter(|f| f.parent == owner) {
            if *count + 2 > self.max_nodes {
                *truncated = true;
                continue;
            }
            *count += 1;
            let owned = self.context(format!("c{}", fiber.uid), Some(fiber.uid), fibers, count, truncated, depth + 1);
            let Some(owned) = owned else { continue };
            children.push(json!({ "kind": "fiber", "objectHandle": format!("f{}", fiber.uid), "uid": fiber.uid, "children": [owned] }));
        }
        Some(json!({ "kind": "context", "objectHandle": handle, "children": children }))
    }
}

/// `pruneLast`: drop the newest leaf Fiber (with its Context) or Context.
fn prune_last(context: &mut Value) -> bool {
    let Some(children) = context.get_mut("children").and_then(Value::as_array_mut) else { return false };
    let Some(last) = children.last_mut() else { return false };
    let nested = if last["kind"] == "context" {
        prune_last(last)
    } else {
        last.get_mut("children").and_then(|c| c.get_mut(0)).is_some_and(prune_last)
    };
    if !nested {
        children.pop();
    }
    true
}
