//! `worker/cdp/domains/dom/{model,session}.ts`: the read-only Cordis Elements projection. The
//! retained Host and Client composition trees become one semantic document (`#document` >
//! `host`, `clients` > `client` > Context/Fiber entities) with durable backend node ids,
//! connection-local NodeIds, depth-limited delivery, incremental mutations on every store
//! change, search, and the binding between DOM nodes and Runtime objects in both directions.
//! Each DevTools connection projects the store through its own backend (the original shared
//! one backend between unselected connections; backend ids are connection-visible only).

use super::cdp::{self, CdpRequest};
use super::cdp_runtime::{self, check_string_id};
use super::cordis::{CordisSourceView, CordisTreeStore};
use super::frames::safe_integer;
use super::network_domain::NetworkSink;
use super::network_store::SourceDescriptor;
use super::realm_sessions::SessionCtx;
use super::server::SessionSink;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

const READ_ONLY_METHODS: [&str; 8] = [
    "DOM.setAttributeValue", "DOM.setAttributesAsText", "DOM.setNodeName", "DOM.setNodeValue", "DOM.setOuterHTML",
    "DOM.removeNode", "DOM.moveTo", "DOM.copyTo",
];
/// Children levels `DOM.getDocument` serves when the caller omits `depth`.
const DEFAULT_DOCUMENT_DEPTH: u64 = 3;
/// `Number.POSITIVE_INFINITY` depth (`depth: -1`).
const UNBOUNDED: u64 = u64::MAX;

/// `CordisTreeObjectRoute`, reduced to what the projection reads.
#[derive(Clone, Debug)]
struct NodeObject {
    source_id: String,
    generation: String,
    kind: String,
    registry_id: String,
    handle: String,
    fiber: bool,
    connected: bool,
}

/// `CordisDomNode`; children are backend ids in the same document.
#[derive(Clone, Debug)]
struct DomNode {
    name: String,
    attributes: Vec<(String, String)>,
    description: String,
    object: Option<NodeObject>,
    children: Vec<u64>,
}

/// `CordisDomDocument`.
#[derive(Default)]
struct Document {
    root: u64,
    nodes: HashMap<u64, DomNode>,
    parent: HashMap<u64, u64>,
    /// `byBackendId` insertion order (children before their parent).
    order: Vec<u64>,
    /// Connected entities by `objectKey(source, reference)`.
    by_object: HashMap<String, u64>,
}

impl Document {
    fn node(&self, id: u64) -> Option<&DomNode> {
        self.nodes.get(&id)
    }
}

fn object_key(source_id: &str, generation: &str, registry_id: &str, handle: &str) -> String {
    format!("{source_id}\0{generation}\0{registry_id}\0{handle}")
}

fn element_description(name: &str, attributes: &[(String, String)]) -> String {
    let rendered: Vec<String> = attributes
        .iter()
        .map(|(key, value)| if value.is_empty() { key.clone() } else { format!("{key}={}", Value::String(value.clone())) })
        .collect();
    if rendered.is_empty() {
        format!("<{name}>")
    } else {
        format!("<{name} {}>", rendered.join(" "))
    }
}

/// `CordisDomBackend.build`.
struct Builder<'a> {
    ids: &'a mut HashMap<String, u64>,
    next: &'a mut u64,
    retained: HashSet<String>,
    doc: Document,
}

impl Builder<'_> {
    fn id(&mut self, key: &str) -> u64 {
        self.retained.insert(key.to_string());
        if let Some(id) = self.ids.get(key) {
            return *id;
        }
        let id = *self.next;
        *self.next += 1;
        self.ids.insert(key.to_string(), id);
        id
    }

    fn add(&mut self, id: u64, name: &str, attributes: Vec<(String, String)>, description: String, object: Option<NodeObject>, children: Vec<u64>) {
        for child in &children {
            self.doc.parent.insert(*child, id);
        }
        if let Some(object) = object.as_ref().filter(|o| o.connected) {
            let key = object_key(&object.source_id, &object.generation, &object.registry_id, &object.handle);
            self.doc.by_object.insert(key, id);
        }
        self.doc.order.push(id);
        self.doc.nodes.insert(id, DomNode { name: name.into(), attributes, description, object, children });
    }

    fn entity(&mut self, view: &CordisSourceView<'_>, node: &Value) -> u64 {
        let source = view.source;
        let registry = view.snapshot.get("objectRegistryId").and_then(Value::as_str).unwrap_or("");
        let handle = node.get("objectHandle").and_then(Value::as_str).unwrap_or("");
        let id = self.id(&format!("entity:{}", object_key(&source.source_id, &source.generation, registry, handle)));
        let kind = node.get("kind").and_then(Value::as_str).unwrap_or("context").to_string();
        let attributes = match node.get("uid").and_then(Value::as_u64) {
            Some(uid) if kind == "fiber" => vec![("uid".to_string(), uid.to_string())],
            _ => Vec::new(),
        };
        let children: Vec<u64> = node
            .get("children")
            .and_then(Value::as_array)
            .map(|children| children.iter().map(|child| self.entity(view, child)).collect())
            .unwrap_or_default();
        let object = NodeObject {
            source_id: source.source_id.clone(),
            generation: source.generation.clone(),
            kind: source.kind.clone(),
            registry_id: registry.into(),
            handle: handle.into(),
            fiber: kind == "fiber",
            connected: view.connected,
        };
        let description = element_description(&kind, &attributes);
        self.add(id, &kind, attributes, description, Some(object), children);
        id
    }
}

/// One mutation between two projected documents (`CordisDomMutation`).
enum Mutation {
    DocumentUpdated,
    ChildInserted { parent: u64, previous: u64, node: u64 },
    ChildRemoved { parent: u64, node: u64 },
    ChildrenReplaced { parent: u64, children: Vec<u64> },
    AttributeModified { node: u64, name: String, value: String },
    AttributeRemoved { node: u64, name: String },
}

impl Mutation {
    fn parent(&self) -> Option<u64> {
        match self {
            Mutation::ChildInserted { parent, .. } | Mutation::ChildRemoved { parent, .. } | Mutation::ChildrenReplaced { parent, .. } => Some(*parent),
            _ => None,
        }
    }
}

fn diff_document(previous: &Document, current: &Document) -> Vec<Mutation> {
    let mut mutations = Vec::new();
    if diff_node(previous, previous.root, current, current.root, &mut mutations) {
        mutations
    } else {
        vec![Mutation::DocumentUpdated]
    }
}

fn diff_node(pd: &Document, pid: u64, cd: &Document, cid: u64, out: &mut Vec<Mutation>) -> bool {
    let (Some(previous), Some(current)) = (pd.node(pid), cd.node(cid)) else { return false };
    if pid != cid || previous.name != current.name {
        return false;
    }
    let before: HashMap<&str, &str> = previous.attributes.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let after: HashMap<&str, &str> = current.attributes.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    for (name, value) in &current.attributes {
        if before.get(name.as_str()) != Some(&value.as_str()) {
            out.push(Mutation::AttributeModified { node: cid, name: name.clone(), value: value.clone() });
        }
    }
    for (name, _) in &previous.attributes {
        if !after.contains_key(name.as_str()) {
            out.push(Mutation::AttributeRemoved { node: cid, name: name.clone() });
        }
    }
    let previous_set: HashSet<u64> = previous.children.iter().copied().collect();
    let current_set: HashSet<u64> = current.children.iter().copied().collect();
    let retained_before: Vec<u64> = previous.children.iter().copied().filter(|id| current_set.contains(id)).collect();
    let retained_after: Vec<u64> = current.children.iter().copied().filter(|id| previous_set.contains(id)).collect();
    if retained_before != retained_after {
        out.push(Mutation::ChildrenReplaced { parent: cid, children: current.children.clone() });
        return true;
    }
    for child in previous.children.iter().filter(|id| !current_set.contains(id)) {
        out.push(Mutation::ChildRemoved { parent: cid, node: *child });
    }
    for (index, child) in current.children.iter().enumerate() {
        if previous_set.contains(child) {
            continue;
        }
        let previous_sibling = if index == 0 { 0 } else { current.children[index - 1] };
        out.push(Mutation::ChildInserted { parent: cid, previous: previous_sibling, node: *child });
    }
    current.children.iter().filter(|id| previous_set.contains(id)).all(|child| diff_node(pd, *child, cd, *child, out))
}

/// `BoundDomObject`.
struct Bound {
    backend: u64,
    source_id: String,
    generation: String,
}

/// The connection-local half of `CordisDomSession`.
#[derive(Default)]
struct View {
    node_by_backend: HashMap<u64, u64>,
    backend_by_node: HashMap<u64, u64>,
    nodes_sent: HashSet<u64>,
    children_sent: HashSet<u64>,
    bound: HashMap<String, Bound>,
    groups: HashMap<String, HashSet<String>>,
    searches: HashMap<String, Vec<u64>>,
    next_node: u64,
    next_search: u64,
    enabled: bool,
}

fn presentation(node: &DomNode) -> Value {
    let fiber = node.object.as_ref().is_some_and(|o| o.fiber);
    json!({ "subtype": "node", "className": if fiber { "Fiber" } else { "Context" }, "description": node.description })
}

fn decrement(remaining: u64) -> u64 {
    if remaining == UNBOUNDED {
        remaining
    } else {
        remaining.saturating_sub(1)
    }
}

impl View {
    fn node_id(&mut self, backend: u64) -> u64 {
        if let Some(id) = self.node_by_backend.get(&backend) {
            return *id;
        }
        self.next_node += 1;
        let id = self.next_node;
        self.node_by_backend.insert(backend, id);
        self.backend_by_node.insert(id, backend);
        id
    }

    fn sent_node_id(&self, backend: u64) -> Option<u64> {
        if self.nodes_sent.contains(&backend) {
            self.node_by_backend.get(&backend).copied()
        } else {
            None
        }
    }

    fn serialize(&mut self, doc: &Document, backend: u64, parent: u64, remaining: u64, delivery: bool) -> Value {
        let Some(node) = doc.node(backend) else { return Value::Null };
        let node_id = self.node_id(backend);
        let document = node.name == "#document";
        let with_children = remaining > 0;
        if delivery {
            self.nodes_sent.insert(backend);
            if with_children {
                self.children_sent.insert(backend);
            }
        }
        let mut out = Map::new();
        out.insert("nodeId".into(), json!(node_id));
        out.insert("backendNodeId".into(), json!(backend));
        out.insert("nodeType".into(), json!(if document { 9 } else { 1 }));
        out.insert("nodeName".into(), json!(if document { "#document".to_string() } else { node.name.to_uppercase() }));
        out.insert("localName".into(), json!(if document { "" } else { node.name.as_str() }));
        out.insert("nodeValue".into(), json!(""));
        if parent != 0 {
            out.insert("parentId".into(), json!(parent));
        }
        if document {
            out.insert("documentURL".into(), json!("dsh://cordis"));
            out.insert("baseURL".into(), json!("dsh://cordis"));
        }
        out.insert("childNodeCount".into(), json!(node.children.len()));
        if with_children {
            let children: Vec<Value> =
                node.children.iter().map(|child| self.serialize(doc, *child, node_id, decrement(remaining), delivery)).collect();
            out.insert("children".into(), Value::Array(children));
        }
        out.insert("attributes".into(), flat_attributes(node));
        Value::Object(out)
    }

    /// Deliver each child list only once, so frontend node identities survive.
    fn push_child_nodes(&mut self, doc: &Document, backend: u64, depth: u64, sink: &SessionSink) {
        let Some(node) = doc.node(backend) else { return };
        if depth == 0 {
            return;
        }
        if self.children_sent.contains(&backend) {
            for child in &node.children {
                self.push_child_nodes(doc, *child, decrement(depth), sink);
            }
            return;
        }
        let parent = self.node_id(backend);
        self.children_sent.insert(backend);
        let nodes: Vec<Value> = node.children.iter().map(|child| self.serialize(doc, *child, parent, decrement(depth), true)).collect();
        sink.send_event("DOM.setChildNodes", json!({ "parentId": parent, "nodes": nodes }));
    }

    /// Deliver the ancestor levels not yet sent so one node attaches to the frontend tree.
    fn push_node_path(&mut self, doc: &Document, backend: u64, sink: &SessionSink) {
        let mut chain = Vec::new();
        let mut cursor = doc.parent.get(&backend).copied();
        while let Some(parent) = cursor {
            if doc.node(parent).is_none() {
                break;
            }
            chain.insert(0, parent);
            cursor = doc.parent.get(&parent).copied();
        }
        for ancestor in chain {
            self.push_child_nodes(doc, ancestor, 1, sink);
        }
    }

    fn forget_subtree(&mut self, doc: &Document, backend: u64) {
        self.nodes_sent.remove(&backend);
        self.children_sent.remove(&backend);
        if let Some(node) = doc.node(backend) {
            for child in &node.children {
                self.forget_subtree(doc, *child);
            }
        }
    }

    fn parent_node_id(&mut self, doc: &Document, backend: u64) -> u64 {
        match doc.parent.get(&backend) {
            Some(parent) if doc.node(*parent).is_some() => self.node_id(*parent),
            _ => 0,
        }
    }

    fn reset_document(&mut self) {
        self.node_by_backend.clear();
        self.backend_by_node.clear();
        self.bound.clear();
        self.groups.clear();
        self.searches.clear();
        self.nodes_sent.clear();
        self.children_sent.clear();
    }

    fn bind(&mut self, object_id: &str, backend: u64, object: &NodeObject, group: Option<&str>) {
        let binding = Bound { backend, source_id: object.source_id.clone(), generation: object.generation.clone() };
        self.bound.insert(object_id.to_string(), binding);
        if let Some(group) = group {
            self.groups.entry(group.to_string()).or_default().insert(object_id.to_string());
        }
    }

    fn forget_binding(&mut self, object_id: &str) {
        self.bound.remove(object_id);
        self.groups.retain(|_, ids| {
            ids.remove(object_id);
            !ids.is_empty()
        });
    }

    fn send_mutation(&mut self, previous: &Document, current: &Document, mutation: Mutation, sink: &SessionSink) {
        match mutation {
            Mutation::DocumentUpdated => {
                self.reset_document();
                sink.send_event("DOM.documentUpdated", json!({}));
            }
            Mutation::ChildInserted { parent, previous: sibling, node } => {
                let Some(parent_id) = self.sent_node_id(parent) else { return };
                let previous_id = if sibling == 0 { Some(0) } else { self.sent_node_id(sibling) };
                let Some(previous_id) = previous_id else { return };
                // A reconnected source reuses backend ids; the collapsed payload resets them.
                self.forget_subtree(current, node);
                let node = self.serialize(current, node, parent_id, 0, true);
                sink.send_event("DOM.childNodeInserted", json!({ "parentNodeId": parent_id, "previousNodeId": previous_id, "node": node }));
            }
            Mutation::ChildRemoved { parent, node } => {
                let (parent_id, node_id) = (self.sent_node_id(parent), self.sent_node_id(node));
                self.forget_subtree(previous, node);
                if let (Some(parent_id), Some(node_id)) = (parent_id, node_id) {
                    sink.send_event("DOM.childNodeRemoved", json!({ "parentNodeId": parent_id, "nodeId": node_id }));
                }
            }
            Mutation::ChildrenReplaced { parent, children } => {
                let Some(parent_id) = self.sent_node_id(parent) else { return };
                for child in &children {
                    self.forget_subtree(current, *child);
                }
                self.children_sent.insert(parent);
                let nodes: Vec<Value> = children.iter().map(|child| self.serialize(current, *child, parent_id, 0, true)).collect();
                sink.send_event("DOM.setChildNodes", json!({ "parentId": parent_id, "nodes": nodes }));
            }
            Mutation::AttributeModified { node, name, value } => {
                if let Some(node_id) = self.sent_node_id(node) {
                    sink.send_event("DOM.attributeModified", json!({ "nodeId": node_id, "name": name, "value": value }));
                }
            }
            Mutation::AttributeRemoved { node, name } => {
                if let Some(node_id) = self.sent_node_id(node) {
                    sink.send_event("DOM.attributeRemoved", json!({ "nodeId": node_id, "name": name }));
                }
            }
        }
    }

    /// `pruneDocumentState`.
    fn prune(&mut self, doc: &Document) {
        let gone: Vec<(u64, u64)> =
            self.node_by_backend.iter().filter(|(backend, _)| !doc.nodes.contains_key(backend)).map(|(b, n)| (*b, *n)).collect();
        for (backend, node) in gone {
            self.node_by_backend.remove(&backend);
            self.backend_by_node.remove(&node);
            self.nodes_sent.remove(&backend);
        }
        self.children_sent.retain(|backend| doc.nodes.contains_key(backend));
        let stale: Vec<String> = self
            .bound
            .iter()
            .filter(|(_, binding)| {
                let source = doc.node(binding.backend).and_then(|n| n.object.as_ref());
                !source.is_some_and(|s| s.source_id == binding.source_id && s.generation == binding.generation)
            })
            .map(|(id, _)| id.clone())
            .collect();
        for object_id in stale {
            self.forget_binding(&object_id);
        }
        let backend_by_node = &self.backend_by_node;
        for nodes in self.searches.values_mut() {
            nodes.retain(|node| backend_by_node.get(node).is_some_and(|backend| doc.nodes.contains_key(backend)));
        }
    }

    fn release_source_objects(&mut self, source: &SourceDescriptor) {
        let owned: Vec<String> = self
            .bound
            .iter()
            .filter(|(_, b)| b.source_id == source.source_id && b.generation == source.generation)
            .map(|(id, _)| id.clone())
            .collect();
        for object_id in owned {
            self.forget_binding(&object_id);
        }
    }
}

fn flat_attributes(node: &DomNode) -> Value {
    Value::Array(node.attributes.iter().flat_map(|(k, v)| [json!(k), json!(v)]).collect())
}

/// `CordisDomBackend` (per connection) plus `CordisDomSession`.
pub(super) struct DomSession {
    selection: Option<String>,
    backend_ids: HashMap<String, u64>,
    next_backend: u64,
    document: Document,
    view: View,
}

impl DomSession {
    pub fn new(cordis: &CordisTreeStore, selection: Option<&str>) -> Self {
        let mut session = Self {
            selection: selection.map(str::to_string),
            backend_ids: HashMap::new(),
            next_backend: 1,
            document: Document::default(),
            view: View::default(),
        };
        session.document = session.build(cordis);
        session
    }

    fn includes(&self, source: &SourceDescriptor) -> bool {
        self.selection.as_deref().map_or(true, |id| source.kind == "host" || source.source_id == id)
    }

    fn build(&mut self, cordis: &CordisTreeStore) -> Document {
        let views: Vec<CordisSourceView<'_>> = cordis.views().collect();
        let selection = self.selection.clone();
        let mut b = Builder { ids: &mut self.backend_ids, next: &mut self.next_backend, retained: HashSet::new(), doc: Document::default() };
        let root = b.id("document");
        let host = b.id("host");
        let mut host_children = Vec::new();
        if let Some(view) = views.iter().find(|v| v.source.kind == "host") {
            host_children.push(b.entity(view, &view.snapshot["root"]));
        }
        b.add(host, "host", Vec::new(), "<host>".into(), None, host_children);
        let clients = b.id("clients");
        let mut client_ids = Vec::new();
        for view in views.iter().filter(|v| v.source.kind == "client") {
            if selection.as_deref().is_some_and(|id| view.source.source_id != id) {
                continue;
            }
            let attributes = if view.connected { Vec::new() } else { vec![("disconnected".to_string(), String::new())] };
            let client = b.id(&format!("client:{}", view.source.source_id));
            let entity = b.entity(view, &view.snapshot["root"]);
            let description = element_description("client", &attributes);
            b.add(client, "client", attributes, description, None, vec![entity]);
            client_ids.push(client);
        }
        b.add(clients, "clients", Vec::new(), "<clients>".into(), None, client_ids);
        b.add(root, "#document", Vec::new(), "#document".into(), None, vec![host, clients]);
        let Builder { retained, mut doc, .. } = b;
        self.backend_ids.retain(|key, _| retained.contains(key));
        doc.root = root;
        doc
    }

    /// The Cordis store changed (`trees.subscribe`): rebuild, release objects of disconnected
    /// sources, and send the incremental mutations to an enabled document.
    pub fn store_changed(&mut self, cordis: &CordisTreeStore, disconnected: &[SourceDescriptor], sink: &SessionSink) {
        let current = self.build(cordis);
        let previous = std::mem::replace(&mut self.document, current);
        for source in disconnected {
            if self.includes(source) {
                self.view.release_source_objects(source);
            }
        }
        let mutations = diff_document(&previous, &self.document);
        if mutations.is_empty() {
            return;
        }
        let (view, document) = (&mut self.view, &self.document);
        if view.enabled {
            let mut changed: Vec<u64> = Vec::new();
            for mutation in mutations {
                match mutation.parent() {
                    Some(parent) if !view.children_sent.contains(&parent) => {
                        if !changed.contains(&parent) {
                            changed.push(parent);
                        }
                    }
                    _ => view.send_mutation(&previous, document, mutation, sink),
                }
            }
            for backend in changed {
                let (Some(node_id), Some(node)) = (view.sent_node_id(backend), document.node(backend)) else { continue };
                sink.send_event("DOM.childNodeCountUpdated", json!({ "nodeId": node_id, "childNodeCount": node.children.len() }));
            }
        }
        view.prune(document);
    }

    /// `bindObject`: recognise a Runtime object of a Client realm as a current Cordis node.
    pub fn bind_object(&mut self, object_id: &str, source_id: &str, generation: &str, reference: &Value, group: Option<&str>) -> Option<Value> {
        let registry = reference.get("registryId").and_then(Value::as_str)?;
        let handle = reference.get("handle").and_then(Value::as_str)?;
        let backend = *self.document.by_object.get(&object_key(source_id, generation, registry, handle))?;
        let node = self.document.node(backend)?;
        let object = node.object.as_ref()?;
        self.view.bind(object_id, backend, object, group);
        Some(presentation(node))
    }

    /// `releaseObject` (before the Runtime owner releases it).
    pub fn release_object(&mut self, object_id: &Value) -> Result<(), String> {
        let Some(object_id) = object_id.as_str() else { return Ok(()) };
        check_string_id(object_id, "objectId")?;
        self.view.bound.remove(object_id);
        for ids in self.view.groups.values_mut() {
            ids.remove(object_id);
        }
        Ok(())
    }

    /// `releaseObjectGroup`.
    pub fn release_object_group(&mut self, group: &Value) {
        let Some(group) = group.as_str() else { return };
        if let Some(ids) = self.view.groups.remove(group) {
            for id in ids {
                self.view.bound.remove(&id);
            }
        }
    }

    fn from_node_id(&self, value: Option<&Value>) -> Result<u64, String> {
        let node_id = positive_id(value, "nodeId")?;
        self.view
            .backend_by_node
            .get(&node_id)
            .copied()
            .filter(|backend| self.document.nodes.contains_key(backend))
            .ok_or_else(|| "Cordis NodeId is not available in this document".to_string())
    }

    fn select_node(&self, params: &Map<String, Value>) -> Result<u64, String> {
        if params.contains_key("nodeId") {
            return self.from_node_id(params.get("nodeId"));
        }
        if params.contains_key("backendNodeId") {
            let backend = positive_id(params.get("backendNodeId"), "backendNodeId")?;
            if self.document.nodes.contains_key(&backend) {
                return Ok(backend);
            }
        }
        if let Some(object_id) = params.get("objectId").and_then(Value::as_str) {
            check_string_id(object_id, "objectId")?;
            if let Some(binding) = self.view.bound.get(object_id) {
                if self.document.nodes.contains_key(&binding.backend) {
                    return Ok(binding.backend);
                }
            }
        }
        Err("Cordis node is not available".into())
    }
}

/// `cdpNodeId` / `cdpBackendNodeId`.
fn positive_id(value: Option<&Value>, name: &str) -> Result<u64, String> {
    match value.and_then(|v| safe_integer(Some(v))) {
        None => Err(format!("{name} must be an integer")),
        Some(n) if n < 1 => Err(format!("inspector CDP: {name} must be a positive integer")),
        Some(n) => Ok(n as u64),
    }
}

/// `depthParam`.
fn depth_param(value: Option<&Value>, fallback: u64) -> Result<u64, String> {
    let Some(value) = value else { return Ok(fallback) };
    match safe_integer(Some(value)) {
        Some(-1) => Ok(UNBOUNDED),
        Some(n) if n >= 1 => Ok(n as u64),
        _ => Err("depth must be -1 or a positive integer".into()),
    }
}

fn string_param<'a>(params: &'a Map<String, Value>, name: &str) -> Result<&'a str, String> {
    params.get(name).and_then(Value::as_str).ok_or_else(|| format!("{name} must be a string"))
}

fn non_negative(params: &Map<String, Value>, name: &str) -> Result<usize, String> {
    match safe_integer(params.get(name)) {
        Some(n) if n >= 0 => Ok(n as usize),
        _ => Err(format!("{name} must be a non-negative integer")),
    }
}

fn outer_html(doc: &Document, backend: u64, indent: &str) -> String {
    let Some(node) = doc.node(backend) else { return String::new() };
    let attributes: String = node.attributes.iter().map(|(k, v)| format!(" {k}={}", Value::String(v.clone()))).collect();
    if node.children.is_empty() {
        return format!("{indent}<{}{attributes} />", node.name);
    }
    let inner = format!("{indent}  ");
    let children: Vec<String> = node.children.iter().map(|child| outer_html(doc, *child, &inner)).collect();
    format!("{indent}<{}{attributes}>\n{}\n{indent}</{}>", node.name, children.join("\n"), node.name)
}

fn searchable(node: &DomNode) -> String {
    let attributes: Vec<&str> = node.attributes.iter().flat_map(|(k, v)| [k.as_str(), v.as_str()]).collect();
    format!("{} {} {}", node.name, node.description, attributes.join(" ")).to_lowercase()
}

/// `CordisDomSession.handle` for every `DOM.*` method.
pub(super) fn handle(ctx: &mut SessionCtx<'_>, request: &CdpRequest) {
    match execute(ctx, request) {
        Ok(Some(result)) => ctx.respond(request.id, Ok(result)),
        Ok(None) => {}
        Err(message) => ctx.respond(request.id, Err(message)),
    }
}

fn execute(ctx: &mut SessionCtx<'_>, request: &CdpRequest) -> Result<Option<Value>, String> {
    let method = request.method.as_str();
    if READ_ONLY_METHODS.contains(&method) {
        return Err("Cordis DOM projection is read-only".into());
    }
    let params = &request.params;
    let sink: &SessionSink = ctx.sink;
    let dom = &mut ctx.state.dom;
    let result = match method {
        "DOM.enable" => {
            dom.view.enabled = true;
            json!({})
        }
        "DOM.disable" => {
            dom.view.enabled = false;
            dom.view.reset_document();
            json!({})
        }
        "DOM.getDocument" => {
            let depth = depth_param(params.get("depth"), DEFAULT_DOCUMENT_DEPTH)?;
            dom.view.enabled = true;
            dom.view.nodes_sent.clear();
            dom.view.children_sent.clear();
            let root = dom.view.serialize(&dom.document, dom.document.root, 0, depth, true);
            json!({ "root": root })
        }
        "DOM.requestChildNodes" => {
            let node = dom.from_node_id(params.get("nodeId"))?;
            let depth = depth_param(params.get("depth"), 1)?;
            dom.view.push_child_nodes(&dom.document, node, depth, sink);
            json!({})
        }
        "DOM.describeNode" => {
            let node = dom.select_node(params)?;
            let parent = dom.view.parent_node_id(&dom.document, node);
            let depth = depth_param(params.get("depth"), 1)?;
            json!({ "node": dom.view.serialize(&dom.document, node, parent, depth, false) })
        }
        "DOM.getAttributes" => {
            let node = dom.from_node_id(params.get("nodeId"))?;
            json!({ "attributes": dom.document.node(node).map(flat_attributes).unwrap_or_else(|| json!([])) })
        }
        "DOM.getOuterHTML" => {
            let node = dom.select_node(params)?;
            json!({ "outerHTML": outer_html(&dom.document, node, "") })
        }
        "DOM.pushNodesByBackendIdsToFrontend" => {
            let Some(Value::Array(ids)) = params.get("backendNodeIds") else { return Err("backendNodeIds must be an array".into()) };
            let mut node_ids = Vec::with_capacity(ids.len());
            for value in ids {
                let backend = safe_integer(Some(value)).filter(|n| *n >= 1).map(|n| n as u64);
                match backend.filter(|b| dom.document.nodes.contains_key(b)) {
                    Some(backend) => {
                        dom.view.push_node_path(&dom.document, backend, sink);
                        node_ids.push(json!(dom.view.node_id(backend)));
                    }
                    None => node_ids.push(json!(0)),
                }
            }
            json!({ "nodeIds": node_ids })
        }
        "DOM.resolveNode" => {
            let node = dom.select_node(params)?;
            let group = match params.get("objectGroup") {
                None => None,
                Some(Value::String(group)) => Some(group.clone()),
                Some(_) => return Err("objectGroup must be a string".into()),
            };
            resolve_node(ctx, request.id, node, group)?;
            return Ok(None);
        }
        "DOM.requestNode" => {
            let object_id = string_param(params, "objectId")?;
            check_string_id(object_id, "objectId")?;
            let Some(binding) = dom.view.bound.get(object_id) else { return Err("RemoteObject is not a current Cordis node".into()) };
            let backend = binding.backend;
            if !dom.document.nodes.contains_key(&backend) {
                return Err("Cordis node is no longer available".into());
            }
            dom.view.push_node_path(&dom.document, backend, sink);
            json!({ "nodeId": dom.view.node_id(backend) })
        }
        "DOM.performSearch" => {
            let query = string_param(params, "query")?.to_lowercase();
            let matches: Vec<u64> = dom
                .document
                .order
                .iter()
                .copied()
                .filter(|b| dom.document.node(*b).is_some_and(|n| n.name != "#document" && searchable(n).contains(&query)))
                .collect();
            let nodes: Vec<u64> = matches.into_iter().map(|b| dom.view.node_id(b)).collect();
            dom.view.next_search += 1;
            let search_id = format!("cordis-search-{}", dom.view.next_search);
            let count = nodes.len();
            dom.view.searches.insert(search_id.clone(), nodes);
            json!({ "searchId": search_id, "resultCount": count })
        }
        "DOM.getSearchResults" => {
            let ids = dom.view.searches.get(string_param(params, "searchId")?).cloned().unwrap_or_default();
            let from = non_negative(params, "fromIndex")?.min(ids.len());
            let to = non_negative(params, "toIndex")?.min(ids.len());
            let node_ids: Vec<u64> = if from < to { ids[from..to].to_vec() } else { Vec::new() };
            for node_id in &node_ids {
                let backend = dom.view.backend_by_node.get(node_id).copied();
                if let Some(backend) = backend.filter(|b| dom.document.nodes.contains_key(b)) {
                    dom.view.push_node_path(&dom.document, backend, sink);
                }
            }
            json!({ "nodeIds": node_ids })
        }
        "DOM.discardSearchResults" => {
            let search_id = string_param(params, "searchId")?.to_string();
            dom.view.searches.remove(&search_id);
            json!({})
        }
        "DOM.setInspectedNode" => {
            dom.from_node_id(params.get("nodeId"))?;
            json!({})
        }
        "DOM.getBoxModel" | "DOM.getNodeForLocation" => return Err("Cordis semantic nodes do not have browser layout geometry".into()),
        _ => return Err(format!("Method not found: {method}")),
    };
    Ok(Some(result))
}

/// `resolveNode`: evaluate the realm-registry lookup in the realm that owns the node.
fn resolve_node(ctx: &mut SessionCtx<'_>, id: u64, backend: u64, group: Option<String>) -> Result<(), String> {
    let node = ctx.state.dom.document.node(backend).cloned().ok_or("Cordis node is not available")?;
    let Some(object) = node.object.clone() else { return Err("Structural Cordis node has no live Runtime object".into()) };
    if !object.connected {
        return Err("Cordis realm is disconnected".into());
    }
    if object.kind == "host" {
        return Err(cdp::native_error("DOM.resolveNode"));
    }
    let Some(realm) = ctx.state.by_source(&object.source_id, &object.generation) else {
        return Err("Cordis realm is no longer connected".into());
    };
    let context_id = realm.context_id();
    // `realmObjectExpression`.
    let expression = format!(
        "globalThis[Symbol.for(\"dsh.inspector.realm-object-registries\")]?.get({})?.resolve({})",
        Value::String(object.registry_id.clone()),
        Value::String(object.handle.clone())
    );
    let bind_group = group.clone();
    cdp_runtime::resolve_object(ctx, context_id, expression, group, move |ctx, result| {
        let response = result.and_then(|remote| {
            let Some(object_id) = remote.get("objectId").and_then(Value::as_str) else {
                return Err("Cordis object lookup returned no RemoteObjectId".to_string());
            };
            check_string_id(object_id, "objectId")?;
            ctx.state.dom.view.bind(object_id, backend, &object, bind_group.as_deref());
            let mut out = remote.as_object().cloned().unwrap_or_default();
            if let Value::Object(fields) = presentation(&node) {
                out.extend(fields);
            }
            Ok(json!({ "object": Value::Object(out) }))
        });
        ctx.respond(id, response);
    });
    Ok(())
}
