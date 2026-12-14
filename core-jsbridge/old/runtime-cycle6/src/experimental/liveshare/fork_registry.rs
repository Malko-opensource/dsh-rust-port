//! Port of `src/host/fork-registry.ts`: the durable record of the child sessions a fork created,
//! with owner-only persistence and a default-deny prompt gate.
//!
//! Every change is committed at once as a read-modify-write under the cross-process writer lock: the
//! file is re-read inside the lock, this process's changes are applied to what it holds, and the
//! result replaces the file atomically. A batch that fails stays pending for the next change. Calls
//! take `&mut self`, so batches commit in call order as the original's promise chain does.
//!
//! Strings in records and operations are held text (`liveshare_protocol::js_string`), as the
//! viewer-supplied JSON carried them: the file is read with `js_json::parse` and written with
//! `js_json::stringify_held_pretty`, so a lone unit survives a rewrite as in the original.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde_json::{Map, Value};

use super::fork_policy::ForkCeiling;
use crate::atomic_write::{with_file_lock, write_file_atomic, LockOptions};
use crate::experimental::liveshare_protocol::js_json::{self, is_js_string, js_str, JsJson};
use crate::experimental::liveshare_protocol::js_string;

/// Trusted creator identity of one child session (`ForkCreator`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkCreator {
    pub provider_id: String,
    pub tenant_id: String,
    pub subject_id: String,
}

impl ForkCreator {
    fn of(value: &Value) -> Self {
        let text = |key: &str| {
            value
                .get(key)
                .and_then(js_str)
                .unwrap_or_default()
                .to_owned()
        };
        Self {
            provider_id: text("providerId"),
            tenant_id: text("tenantId"),
            subject_id: text("subjectId"),
        }
    }

    fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("providerId".into(), self.provider_id.clone().into());
        m.insert("tenantId".into(), self.tenant_id.clone().into());
        m.insert("subjectId".into(), self.subject_id.clone().into());
        Value::Object(m)
    }
}

/// One recorded child session (`ForkRecord`). The stored object is kept whole, as the original
/// keeps the parsed entry (extra keys included), as held JSON (an object).
#[derive(Clone, Debug, PartialEq)]
pub struct ForkRecord(JsJson);

impl ForkRecord {
    /// The record the fork flow writes, in its key order.
    pub fn new(
        child_session_id: &str,
        share_id: &str,
        source_session_id: &str,
        boundary: f64,
        creator: &ForkCreator,
        created_at: &str,
    ) -> Self {
        let mut m = Map::new();
        m.insert("childSessionId".into(), child_session_id.into());
        m.insert("shareId".into(), share_id.into());
        m.insert("sourceSessionId".into(), source_session_id.into());
        m.insert("boundary".into(), number(boundary));
        m.insert("creator".into(), creator.to_value());
        m.insert("createdAt".into(), created_at.into());
        Self(JsJson::from_held(Value::Object(m)))
    }

    fn text(&self, key: &str) -> &str {
        self.0.get(key).and_then(js_str).unwrap_or_default()
    }

    pub fn child_session_id(&self) -> &str {
        self.text("childSessionId")
    }
    pub fn share_id(&self) -> &str {
        self.text("shareId")
    }
    pub fn source_session_id(&self) -> &str {
        self.text("sourceSessionId")
    }
    pub fn boundary(&self) -> f64 {
        self.0
            .get("boundary")
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    }
    pub fn creator(&self) -> ForkCreator {
        ForkCreator::of(self.0.get("creator").unwrap_or(&Value::Null))
    }
    pub fn created_at(&self) -> &str {
        self.text("createdAt")
    }
    pub fn revoked_at(&self) -> Option<&str> {
        self.0.get("revokedAt").and_then(js_str)
    }
    pub fn value(&self) -> &Map<String, Value> {
        self.0.as_object().expect("a fork record is an object")
    }

    /// `{ ...record, revokedAt }`: an existing key keeps its position.
    fn revoked(&self, at: &str) -> Self {
        let mut m = self.0.clone();
        if let Value::Object(map) = m.held_mut() {
            map.insert("revokedAt".into(), at.into());
        }
        Self(m)
    }
}

/// A held number: `Infinity` keeps its sentinel (written as `null`, as `JSON.stringify` does).
fn number(n: f64) -> Value {
    js_json::number_value(n)
}

/// Why one child session may not run a prompt (`ForkPromptRefusal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForkPromptRefusal {
    UnknownChild,
    ViewerMismatch,
    SourceRevoked,
    CeilingUninstalled,
    PrepareFailed,
}

impl ForkPromptRefusal {
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnknownChild => "fork-unknown-child",
            Self::ViewerMismatch => "fork-viewer-mismatch",
            Self::SourceRevoked => "fork-source-revoked",
            Self::CeilingUninstalled => "fork-ceiling-uninstalled",
            Self::PrepareFailed => "fork-prepare-failed",
        }
    }
}

/// `ForkPromptDecision`: `Err((code, message))` when refused.
pub type ForkPromptDecision = Result<(), (ForkPromptRefusal, &'static str)>;

/// One logical fork request this host already served (`ForkOperation`).
#[derive(Clone, Debug, PartialEq)]
pub struct ForkOperation {
    pub key: String,
    /// Empty while the request is only reserved.
    pub child_session_id: String,
    pub boundary: f64,
    pub ready: bool,
    pub status: f64,
    /// `None` is `undefined` (the key is not written). Held JSON.
    pub body: Option<JsJson>,
}

impl ForkOperation {
    fn to_value(&self) -> JsJson {
        let mut m = Map::new();
        m.insert("key".into(), self.key.clone().into());
        m.insert(
            "childSessionId".into(),
            self.child_session_id.clone().into(),
        );
        m.insert("boundary".into(), number(self.boundary));
        m.insert("ready".into(), self.ready.into());
        m.insert("status".into(), number(self.status));
        if let Some(body) = &self.body {
            m.insert("body".into(), js_json::deep_clone(body));
        }
        JsJson::from_held(Value::Object(m))
    }
}

/// An entry with the generation that stands in for the original's object identity.
type Held<T> = (T, u64);

#[derive(Default)]
struct Delta {
    forks: IndexMap<String, Held<ForkRecord>>,
    operations: IndexMap<String, Held<ForkOperation>>,
    revocations: IndexMap<String, String>,
}

/// `ForkRegistry`.
pub struct ForkRegistry {
    file: PathBuf,
    records: IndexMap<String, Held<ForkRecord>>,
    operations: IndexMap<String, Held<ForkOperation>>,
    pending_forks: IndexMap<String, Held<ForkRecord>>,
    pending_operations: IndexMap<String, Held<ForkOperation>>,
    withdrawn_shares: HashMap<String, String>,
    pending_revocations: IndexMap<String, String>,
    enforced: HashMap<String, ForkCeiling>,
    generation: u64,
}

impl ForkRegistry {
    /// `new ForkRegistry(file)`: a file that cannot be read or understood reads as empty.
    pub fn new(file: impl Into<PathBuf>) -> Self {
        let file = file.into();
        let (forks, operations) = read_registry(&file).unwrap_or_default();
        let mut registry = Self {
            file,
            records: IndexMap::new(),
            operations: IndexMap::new(),
            pending_forks: IndexMap::new(),
            pending_operations: IndexMap::new(),
            withdrawn_shares: HashMap::new(),
            pending_revocations: IndexMap::new(),
            enforced: HashMap::new(),
            generation: 0,
        };
        for record in forks {
            let generation = registry.next();
            registry
                .records
                .insert(record.child_session_id().to_owned(), (record, generation));
        }
        for operation in operations {
            let generation = registry.next();
            registry
                .operations
                .insert(operation.key.clone(), (operation, generation));
        }
        registry
    }

    fn next(&mut self) -> u64 {
        self.generation += 1;
        self.generation
    }

    /// `operationOf(key)`.
    pub fn operation_of(&self, key: &str) -> Option<&ForkOperation> {
        self.operations.get(key).map(|(operation, _)| operation)
    }

    /// `recordOperation(operation)`: `Err` when the record could not be written.
    pub fn record_operation(&mut self, operation: ForkOperation) -> Result<(), String> {
        let held = (operation, self.next());
        self.operations.insert(held.0.key.clone(), held.clone());
        self.pending_operations.insert(held.0.key.clone(), held);
        self.persist()
    }

    /// `reserveOperation(key, boundary)`: bind a request to its boundary before a child exists.
    pub fn reserve_operation(&mut self, key: &str, boundary: f64) -> Result<(), String> {
        if self.operations.contains_key(key) {
            return Ok(());
        }
        self.record_operation(ForkOperation {
            key: key.into(),
            child_session_id: String::new(),
            boundary,
            ready: false,
            status: 0.0,
            body: None,
        })
    }

    /// `installEnforcement(child, ceiling)`: `false` when this host never recorded that child.
    pub fn install_enforcement(&mut self, child_session_id: &str, ceiling: ForkCeiling) -> bool {
        if !self.records.contains_key(child_session_id) {
            return false;
        }
        self.enforced.insert(child_session_id.into(), ceiling);
        true
    }

    /// `releaseEnforcement(child)`.
    pub fn release_enforcement(&mut self, child_session_id: &str) {
        self.enforced.remove(child_session_id);
    }

    /// `enforcementInstalled(child)`.
    pub fn enforcement_installed(&self, child_session_id: &str) -> bool {
        self.records
            .get(child_session_id)
            .is_some_and(|(record, _)| record.revoked_at().is_none())
            && self.enforced.contains_key(child_session_id)
    }

    /// `record(record)`: record one child session.
    pub fn record(&mut self, record: ForkRecord) -> Result<(), String> {
        let child = record.child_session_id().to_owned();
        if !self.records.contains_key(&child) {
            self.withdrawn_shares.remove(record.share_id());
        }
        let held = (record, self.next());
        self.records.insert(child.clone(), held.clone());
        self.pending_forks.insert(child, held);
        self.persist()
    }

    /// `find(child)`.
    pub fn find(&self, child_session_id: &str) -> Option<&ForkRecord> {
        self.records.get(child_session_id).map(|(record, _)| record)
    }

    /// `listForCreator(creator)`.
    pub fn list_for_creator(&self, creator: &ForkCreator) -> Vec<&ForkRecord> {
        self.records
            .values()
            .map(|(record, _)| record)
            .filter(|record| record.creator() == *creator)
            .collect()
    }

    /// `listForShare(shareId)`.
    pub fn list_for_share(&self, share_id: &str) -> Vec<&ForkRecord> {
        self.records
            .values()
            .map(|(record, _)| record)
            .filter(|record| record.share_id() == share_id)
            .collect()
    }

    /// `revokeShare(shareId, now)`: mark every child of one share revoked without deleting it.
    pub fn revoke_share(&mut self, share_id: &str, now: &str) -> Result<(), String> {
        let mut changed = false;
        let children: Vec<String> = self
            .records
            .iter()
            .filter(|(_, (r, _))| r.share_id() == share_id && r.revoked_at().is_none())
            .map(|(id, _)| id.clone())
            .collect();
        for child in children {
            let revoked = (self.records[&child].0.revoked(now), self.next());
            self.records.insert(child.clone(), revoked.clone());
            self.pending_forks.insert(child, revoked);
            changed = true;
        }
        if !changed
            && self.withdrawn_shares.contains_key(share_id)
            && !self.pending_revocations.contains_key(share_id)
        {
            return Ok(());
        }
        self.withdrawn_shares.insert(share_id.into(), now.into());
        self.pending_revocations.insert(share_id.into(), now.into());
        self.persist()
    }

    /// `allowsPrompt(child, viewer)`.
    pub fn allows_prompt(
        &self,
        child_session_id: &str,
        viewer: &ForkCreator,
    ) -> ForkPromptDecision {
        let Some((record, _)) = self.records.get(child_session_id) else {
            return Err((
                ForkPromptRefusal::UnknownChild,
                "this session is not a fork of a share",
            ));
        };
        if record.creator() != *viewer {
            return Err((
                ForkPromptRefusal::ViewerMismatch,
                "this fork belongs to another viewer",
            ));
        }
        if record.revoked_at().is_some() {
            return Err((
                ForkPromptRefusal::SourceRevoked,
                "the share this fork came from is no longer active",
            ));
        }
        if !self.enforced.contains_key(child_session_id) {
            return Err((
                ForkPromptRefusal::CeilingUninstalled,
                "read-only execution limits are not installed on this host",
            ));
        }
        Ok(())
    }

    /// `enforcedCeiling(child)`.
    pub fn enforced_ceiling(&self, child_session_id: &str) -> Option<&ForkCeiling> {
        if self.enforcement_installed(child_session_id) {
            self.enforced.get(child_session_id)
        } else {
            None
        }
    }

    fn persist(&mut self) -> Result<(), String> {
        let delta = Delta {
            forks: std::mem::take(&mut self.pending_forks),
            operations: std::mem::take(&mut self.pending_operations),
            revocations: std::mem::take(&mut self.pending_revocations),
        };
        match commit(&self.file, &delta) {
            Ok(()) => Ok(()),
            Err(error) => {
                self.retain(delta);
                Err(error)
            }
        }
    }

    /// Put a failed batch back among the pending changes unless a later change replaced it.
    fn retain(&mut self, delta: Delta) {
        for (child, entry) in delta.forks {
            let current = self.records.get(&child).map(|(_, generation)| *generation);
            if self.pending_forks.contains_key(&child) || current != Some(entry.1) {
                continue;
            }
            self.pending_forks.insert(child, entry);
        }
        for (key, entry) in delta.operations {
            let current = self.operations.get(&key).map(|(_, generation)| *generation);
            if self.pending_operations.contains_key(&key) || current != Some(entry.1) {
                continue;
            }
            self.pending_operations.insert(key, entry);
        }
        for (share_id, revoked_at) in delta.revocations {
            if self.withdrawn_shares.get(&share_id) == Some(&revoked_at) {
                self.pending_revocations.insert(share_id, revoked_at);
            }
        }
    }
}

/// Apply one batch to the file under the cross-process writer lock.
fn commit(file: &Path, delta: &Delta) -> Result<(), String> {
    if let Some(parent) = file.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    with_file_lock(file, LockOptions::default(), || -> Result<(), String> {
        let (base_forks, base_operations) = read_registry(file)?;
        let mut forks: IndexMap<String, ForkRecord> = base_forks
            .into_iter()
            .map(|entry| (entry.child_session_id().to_owned(), entry))
            .collect();
        for (share_id, revoked_at) in &delta.revocations {
            for entry in forks.values_mut() {
                if entry.share_id() == share_id && entry.revoked_at().is_none() {
                    *entry = entry.revoked(revoked_at);
                }
            }
        }
        for (child, (entry, _)) in &delta.forks {
            let revoked_at = forks
                .get(child)
                .and_then(|f| f.revoked_at().map(str::to_owned))
                .or_else(|| entry.revoked_at().map(str::to_owned));
            let merged = match revoked_at {
                None => entry.clone(),
                Some(at) => entry.revoked(&at),
            };
            forks.insert(child.clone(), merged);
        }
        let mut operations: IndexMap<String, ForkOperation> = base_operations
            .into_iter()
            .map(|entry| (entry.key.clone(), entry))
            .collect();
        for (key, (entry, _)) in &delta.operations {
            operations.insert(key.clone(), entry.clone());
        }
        let mut document = Map::new();
        document.insert("version".into(), 1.into());
        document.insert(
            "forks".into(),
            Value::Array(forks.into_values().map(|f| f.0.into_held()).collect()),
        );
        document.insert(
            "operations".into(),
            Value::Array(
                operations
                    .values()
                    .map(|o| o.to_value().into_held())
                    .collect(),
            ),
        );
        let document = JsJson::from_held(Value::Object(document));
        // `JSON.stringify(document, null, 2)` throws before the write when it overflows.
        if js_json::stringify_overflows(&document, true) {
            return Err(format!("RangeError: {}", js_json::STACK_OVERFLOW));
        }
        let content = js_json::stringify_pretty(&document);
        write_file_atomic(file, content.as_bytes(), 0o600, None).map_err(|e| e.to_string())
    })
}

/// `readRegistry(file)`: an absent file reads as empty; one that exists but cannot be understood
/// is refused, so a rewrite never replaces content it could not read.
fn read_registry(file: &Path) -> Result<(Vec<ForkRecord>, Vec<ForkOperation>), String> {
    let bytes = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok((Vec::new(), Vec::new()))
        }
        Err(error) => return Err(error.to_string()),
    };
    let raw = String::from_utf8_lossy(&bytes);
    // Held text, as `JSON.parse` keeps it: a lone unit in a creator or operation field is copied
    // through to the next rewrite.
    let parsed = js_json::parse(&raw).ok_or_else(|| {
        let held = js_string::hold(&raw.encode_utf16().collect::<Vec<_>>());
        crate::experimental::timeline::json::json_parse_error(&held)
            .unwrap_or_else(|| "SyntaxError: Unexpected JSON".into())
    })?;
    let not_a_registry = || {
        format!(
            "liveshare: refusing to rewrite {}: not a version 1 fork registry document",
            file.display()
        )
    };
    // `typeof parsed === 'object'`: an array passes the first check and fails the version.
    if parsed.get("version").and_then(Value::as_f64) != Some(1.0) {
        return Err(not_a_registry());
    }
    let Some(forks) = parsed.get("forks").and_then(Value::as_array) else {
        return Err(not_a_registry());
    };
    let forks = forks
        .iter()
        .filter(|v| v.as_object().is_some_and(is_fork_record))
        .map(|r| ForkRecord(JsJson::from_held(js_json::deep_clone(r))))
        .collect();
    let operations = parsed
        .get("operations")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(read_fork_operation).collect())
        .unwrap_or_default();
    Ok((forks, operations))
}

fn nonempty(record: &Map<String, Value>, key: &str) -> bool {
    record
        .get(key)
        .and_then(js_str)
        .is_some_and(|s| !s.is_empty())
}

fn safe_integer(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_f64)
        .is_some_and(|n| n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0)
}

fn is_fork_record(record: &Map<String, Value>) -> bool {
    nonempty(record, "childSessionId")
        && nonempty(record, "shareId")
        && nonempty(record, "sourceSessionId")
        && safe_integer(record.get("boundary"))
        && record.get("creator").is_some_and(is_fork_creator)
        && record.get("createdAt").is_some_and(is_js_string)
        && record.get("revokedAt").is_none_or(is_js_string)
}

fn is_fork_creator(value: &Value) -> bool {
    // Arrays are objects to `typeof`, and fail the field checks.
    value.as_object().is_some_and(|creator| {
        nonempty(creator, "providerId")
            && creator.get("tenantId").is_some_and(is_js_string)
            && nonempty(creator, "subjectId")
    })
}

/// `readForkOperation(value)`: keeps an older entry's identity and child; drops one that names
/// nothing.
fn read_fork_operation(value: &Value) -> Option<ForkOperation> {
    let operation = value.as_object()?;
    let key = js_str(operation.get("key")?).filter(|k| !k.is_empty())?;
    let child = js_str(operation.get("childSessionId")?)?;
    if !safe_integer(operation.get("boundary")) {
        return None;
    }
    Some(ForkOperation {
        key: key.into(),
        child_session_id: child.into(),
        boundary: operation["boundary"].as_f64().unwrap_or(0.0),
        ready: operation.get("ready") == Some(&Value::Bool(true)),
        // `typeof status === 'number'`: a held `Infinity` stays a number.
        status: operation
            .get("status")
            .and_then(js_json::js_number)
            .unwrap_or(0.0),
        body: operation
            .get("body")
            .map(|body| JsJson::from_held(js_json::deep_clone(body))),
    })
}

#[cfg(test)]
mod tests {
    use super::super::fork_policy::read_only_fork_ceiling;
    use super::*;
    use serde_json::json;

    fn creator(subject: &str) -> ForkCreator {
        ForkCreator {
            provider_id: "feishu".into(),
            tenant_id: "tenant-a".into(),
            subject_id: subject.into(),
        }
    }

    fn record(child: &str) -> ForkRecord {
        ForkRecord::new(
            child,
            "share-1",
            "session-1",
            42.0,
            &creator("ou_viewer"),
            "2026-09-11T00:00:00.000Z",
        )
    }

    fn with(child: &str, extra: Value) -> ForkRecord {
        let mut r = record(child);
        for (k, v) in extra.as_object().unwrap() {
            r.0.held_mut()[k] = v.clone();
        }
        r
    }

    fn file() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("forks.json");
        (dir, file)
    }

    fn refused(decision: ForkPromptDecision) -> &'static str {
        decision.unwrap_err().0.code()
    }

    fn saved(file: &Path) -> Value {
        js_json::parse(&std::fs::read_to_string(file).unwrap())
            .unwrap()
            .into_held()
    }

    // readonly-fork-registry.spec.ts
    #[test]
    fn prompts_need_this_childs_installed_ceiling() {
        let (_dir, file) = file();
        let mut forks = ForkRegistry::new(&file);
        let viewer = creator("ou_viewer");
        forks.record(record("child-1")).unwrap();
        forks.record(record("child-2")).unwrap();
        assert_eq!(
            refused(forks.allows_prompt("child-1", &viewer)),
            "fork-ceiling-uninstalled"
        );
        assert!(forks.install_enforcement("child-1", read_only_fork_ceiling()));
        assert_eq!(forks.allows_prompt("child-1", &viewer), Ok(()));
        assert_eq!(
            refused(forks.allows_prompt("child-2", &viewer)),
            "fork-ceiling-uninstalled"
        );
        let reopened = ForkRegistry::new(&file);
        assert_eq!(reopened.find("child-1").unwrap().share_id(), "share-1");
        assert_eq!(
            refused(reopened.allows_prompt("child-1", &viewer)),
            "fork-ceiling-uninstalled"
        );
        forks.release_enforcement("child-1");
        assert_eq!(
            refused(forks.allows_prompt("child-1", &viewer)),
            "fork-ceiling-uninstalled"
        );
        assert!(!forks.install_enforcement("child-none", read_only_fork_ceiling()));
        forks.install_enforcement("child-1", read_only_fork_ceiling());
        assert_eq!(
            refused(forks.allows_prompt("child-1", &creator("ou_other"))),
            "fork-viewer-mismatch"
        );
        assert_eq!(
            refused(forks.allows_prompt("missing", &viewer)),
            "fork-unknown-child"
        );
    }

    #[test]
    fn listing_and_revocation_keep_history() {
        let (_dir, file) = file();
        let mut forks = ForkRegistry::new(&file);
        forks.record(record("child-1")).unwrap();
        let mut other = record("child-2");
        other.0.held_mut()["creator"] = creator("ou_other").to_value();
        forks.record(other).unwrap();
        let ids = |list: Vec<&ForkRecord>| {
            list.iter()
                .map(|r| r.child_session_id().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            ids(forks.list_for_creator(&creator("ou_viewer"))),
            ["child-1"]
        );
        assert_eq!(
            ids(forks.list_for_creator(&creator("ou_other"))),
            ["child-2"]
        );
        assert_eq!(ids(forks.list_for_share("share-1")), ["child-1", "child-2"]);
        forks.install_enforcement("child-1", read_only_fork_ceiling());
        forks
            .revoke_share("share-1", "2026-09-11T01:00:00.000Z")
            .unwrap();
        assert_eq!(
            forks.find("child-1").unwrap().revoked_at(),
            Some("2026-09-11T01:00:00.000Z")
        );
        assert_eq!(
            refused(forks.allows_prompt("child-1", &creator("ou_viewer"))),
            "fork-source-revoked"
        );
        assert!(std::fs::read_to_string(&file).unwrap().contains("child-1"));
        assert_eq!(forks.list_for_share("share-1").len(), 2);
    }

    // fork-registry-errors.spec.ts
    #[test]
    fn unusable_files_read_as_empty_and_are_never_replaced() {
        for contents in ["{not json", "null", "[]", r#"{"version":2,"forks":[]}"#] {
            let (_dir, file) = file();
            std::fs::write(&file, contents).unwrap();
            let mut registry = ForkRegistry::new(&file);
            assert!(registry.find("child").is_none());
            assert!(registry.record(record("child")).is_err(), "{contents}");
            assert_eq!(std::fs::read_to_string(&file).unwrap(), contents);
        }
        let (_dir, file) = file();
        let ok = record("valid").0.into_held();
        let mut half = ok.clone();
        half["boundary"] = json!(1.5);
        std::fs::write(&file, json!({
            "version": 1,
            "forks": [null, {}, half, {"creator": {"providerId": "p"}}, with("invalid-creator", json!({"creator": null})).0.into_held(),
                with("invalid-creator", json!({"creator": "owner"})).0.into_held(), with("valid", json!({"revokedAt": 42})).0.into_held(), ok],
            "operations": [null, {}, {"key": ""}, {"key": "no-child"}, {"key": "bad-boundary", "childSessionId": "", "boundary": 1.5},
                {"key": "nostatus", "childSessionId": "child", "boundary": 1},
                {"key": "ok", "childSessionId": "child", "boundary": 2, "ready": true, "status": 200, "body": {"ok": true}}],
        }).to_string()).unwrap();
        let registry = ForkRegistry::new(&file);
        assert!(registry.find("valid").is_some());
        assert!(registry.find("invalid-creator").is_none());
        assert_eq!(registry.operation_of("nostatus").unwrap().status, 0.0);
        assert_eq!(
            registry.operation_of("ok"),
            Some(&ForkOperation {
                key: "ok".into(),
                child_session_id: "child".into(),
                boundary: 2.0,
                ready: true,
                status: 200.0,
                body: Some(JsJson::from_plain(json!({"ok": true}))),
            })
        );
        assert!(
            registry.operation_of("no-child").is_none()
                && registry.operation_of("bad-boundary").is_none()
        );
    }

    /// Codex a6: `1e400` is a number to `typeof`: no identity field, and a status that stays a
    /// number (`Infinity`), not 0.
    #[test]
    fn held_infinity_is_a_number_on_load() {
        let (_dir, file) = file();
        let fork = |field: &str| {
            let mut fork = json!({"childSessionId": "c", "shareId": "s", "sourceSessionId": "o",
                "boundary": 1, "creator": {"providerId": "p", "tenantId": "t", "subjectId": "u"},
                "createdAt": "now"});
            if field.contains('.') {
                fork["creator"][field.split('.').nth(1).unwrap()] = json!("INF");
            } else if !field.is_empty() {
                fork[field] = json!("INF");
            }
            fork
        };
        for field in [
            "childSessionId",
            "shareId",
            "sourceSessionId",
            "createdAt",
            "revokedAt",
            "creator.providerId",
            "creator.tenantId",
            "creator.subjectId",
        ] {
            let text = json!({"version": 1, "forks": [fork(field)], "operations": []})
                .to_string()
                .replace("\"INF\"", "1e400");
            std::fs::write(&file, text).unwrap();
            assert!(ForkRegistry::new(&file).find("c").is_none(), "{field}");
        }
        let text = json!({"version": 1, "forks": [fork("")], "operations": [
            {"key": "k", "childSessionId": "c", "boundary": 1, "status": "INF"},
            {"key": "INF", "childSessionId": "c", "boundary": 1},
            {"key": "j", "childSessionId": "INF", "boundary": 1}]})
        .to_string()
        .replace("\"INF\"", "1e400");
        std::fs::write(&file, text).unwrap();
        let registry = ForkRegistry::new(&file);
        assert!(registry.find("c").is_some());
        assert_eq!(registry.operation_of("k").unwrap().status, f64::INFINITY);
        assert!(registry.operation_of("j").is_none());
    }

    #[test]
    fn failed_batches_are_retried_with_the_next_change() {
        let (_dir, file) = file();
        let mut registry = ForkRegistry::new(&file);
        std::fs::create_dir(&file).unwrap();
        assert!(registry.record(record("first")).is_err());
        std::fs::remove_dir(&file).unwrap();
        registry.record(record("second")).unwrap();
        let ids: Vec<_> = saved(&file)["forks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["childSessionId"].clone())
            .collect();
        assert_eq!(ids, [json!("first"), json!("second")]);

        // A withdrawal is written once, even with no known child.
        let (_dir2, file) = self::file();
        let mut registry = ForkRegistry::new(&file);
        registry
            .revoke_share("share-1", "2026-02-01T00:00:00.000Z")
            .unwrap();
        assert!(std::fs::read_to_string(&file)
            .unwrap()
            .contains("\"version\": 1"));
        std::fs::remove_file(&file).unwrap();
        registry
            .revoke_share("share-1", "2026-02-01T00:00:00.000Z")
            .unwrap();
        assert!(!file.exists());

        // A failed withdrawal is retried; one a new child superseded is not replayed over it.
        let (_dir3, file) = self::file();
        let mut registry = ForkRegistry::new(&file);
        registry.record(record("child")).unwrap();
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        assert!(registry
            .revoke_share("share-1", "2026-02-01T00:00:00.000Z")
            .is_err());
        assert!(registry.record(record("new-child")).is_err());
        std::fs::remove_dir(&file).unwrap();
        registry.record(record("new-child")).unwrap();
        let forks = saved(&file)["forks"].clone();
        let revoked = |id: &str| {
            forks
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["childSessionId"] == id)
                .unwrap()
                .get("revokedAt")
                .cloned()
        };
        assert_eq!(revoked("child"), Some(json!("2026-02-01T00:00:00.000Z")));
        assert_eq!(revoked("new-child"), None);
    }

    #[test]
    fn changes_merge_with_another_processs_entries() {
        let (_dir, file) = file();
        let mut registry = ForkRegistry::new(&file);
        std::fs::write(&file, json!({"version": 1, "forks": [record("other-process").0.into_held(), with("already-revoked", json!({"revokedAt": "2026-01-01T00:00:00.000Z"})).0.into_held()]}).to_string()).unwrap();
        registry
            .revoke_share("share-1", "2026-02-01T00:00:00.000Z")
            .unwrap();
        let at: Vec<_> = saved(&file)["forks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["revokedAt"].clone())
            .collect();
        assert_eq!(
            at,
            [
                json!("2026-02-01T00:00:00.000Z"),
                json!("2026-01-01T00:00:00.000Z")
            ]
        );

        let (_dir2, file) = self::file();
        std::fs::write(&file, json!({"version": 1, "forks": [with("a", json!({"revokedAt": "2026-01-01T00:00:00.000Z"})).0.into_held()]}).to_string()).unwrap();
        let mut registry = ForkRegistry::new(&file);
        registry.record(with("a", json!({"boundary": 9}))).unwrap();
        let first = saved(&file)["forks"][0].clone();
        assert_eq!(
            (first["boundary"].clone(), first["revokedAt"].clone()),
            (json!(9), json!("2026-01-01T00:00:00.000Z"))
        );
        registry.record(record("added")).unwrap();
        assert_eq!(saved(&file)["forks"].as_array().unwrap().len(), 2);
    }
}
