use crate::{
    atomic_write::write_file_atomic,
    shortcut_config::{self as config, Definition, Document, Edit, PhysicalBinding},
    shortcut_contract,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use uuid::Uuid;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub revision: String,
    pub sequence: u64,
    pub document: Document,
    pub status: &'static str,
    pub error: Option<&'static str>,
    pub using_defaults: bool,
}

#[derive(Default)]
pub struct GuestShortcutSettings {
    pub revision: Option<String>,
    pub recording: bool,
    keys: HashSet<PhysicalBinding>,
}
impl GuestShortcutSettings {
    pub fn matches(&self, binding: &PhysicalBinding) -> bool {
        self.keys.contains(binding)
    }
}

pub struct Preferences {
    file: PathBuf,
    profile: usize,
    snapshot: Snapshot,
    definitions: Option<Vec<Definition>>,
    keys: HashSet<PhysicalBinding>,
    raw: Option<Option<String>>,
    pub recording: bool,
}

impl Preferences {
    pub fn new(user_data: &Path, platform: &str) -> Result<Self, String> {
        let profile = shortcut_contract::PROFILES
            .iter()
            .position(|p| p.strip_prefix("desktop:") == Some(platform))
            .ok_or("Invalid shortcut platform")?;
        Ok(Self {
            file: user_data.join(shortcut_contract::FILE),
            profile,
            raw: None,
            definitions: None,
            keys: HashSet::new(),
            recording: false,
            snapshot: Snapshot {
                revision: Uuid::new_v4().to_string(),
                sequence: 0,
                document: Document::default(),
                status: "loading",
                error: None,
                using_defaults: true,
            },
        })
    }
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }
    pub fn active_revision(&self) -> Option<&str> {
        (self.definitions.as_ref().is_some_and(|v| !v.is_empty())
            && self.snapshot.status != "loading")
            .then_some(self.snapshot.revision.as_str())
    }
    pub fn matches(&self, binding: &PhysicalBinding) -> bool {
        self.keys.contains(binding)
    }

    pub fn guest_settings(&self) -> GuestShortcutSettings {
        GuestShortcutSettings {
            revision: self.active_revision().map(str::to_owned),
            recording: self.recording,
            keys: self.keys.clone(),
        }
    }

    fn accept(&mut self, publish: &mut impl FnMut(&Snapshot)) {
        self.snapshot.sequence += 1;
        self.snapshot.revision = Uuid::new_v4().to_string();
        self.keys.clear();
        if self.snapshot.status != "loading" {
            for row in config::effective(
                self.definitions.as_deref().unwrap_or(&[]),
                &self.snapshot.document,
                self.profile,
            ) {
                if row.issue.is_none() && row.conflicts.is_empty() {
                    self.keys.extend(row.binding);
                }
            }
        }
        publish(&self.snapshot);
    }
    pub fn detach(&mut self) {
        self.definitions = None;
        self.recording = false;
        self.accept(&mut |_| {});
    }

    pub fn get(
        &mut self,
        catalog: &Value,
        mut publish: impl FnMut(&Snapshot),
    ) -> Result<Snapshot, String> {
        self.definitions = Some(config::definitions(catalog)?);
        self.accept(&mut publish);
        let raw = match fs::read(&self.file) {
            Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(_) => {
                if self.snapshot.error != Some("read") {
                    self.snapshot.status = "unreadable";
                    self.snapshot.error = Some("read");
                    self.accept(&mut publish);
                }
                return Ok(self.snapshot.clone());
            }
        };
        if self.raw.as_ref() == Some(&raw) && self.snapshot.error != Some("read") {
            return Ok(self.snapshot.clone());
        }
        let parsed = Document::read(raw.as_deref());
        self.snapshot.status = match parsed {
            Ok(document) => {
                self.snapshot.document = document;
                self.snapshot.using_defaults = raw.is_none();
                self.snapshot.error = None;
                "ready"
            }
            Err(reason) => {
                self.snapshot.error = Some(reason);
                "unreadable"
            }
        };
        self.raw = Some(raw);
        self.accept(&mut publish);
        Ok(self.snapshot.clone())
    }

    pub fn edit(
        &mut self,
        input: &Value,
        revision: &str,
        mut publish: impl FnMut(&Snapshot),
    ) -> Result<Value, String> {
        let edit = Edit::parse(input)?;
        let result = |status: &str| json!({"status":status,"snapshot":self.snapshot});
        let Some(defs) = &self.definitions else {
            return Ok(result("not-ready"));
        };
        if self.snapshot.status == "loading" {
            return Ok(result("not-ready"));
        }
        if revision != self.snapshot.revision {
            return Ok(result("stale"));
        }
        if self.snapshot.status == "unreadable" {
            return Ok(result("unreadable"));
        }
        if edit
            .id()
            .is_some_and(|id| !defs.iter().any(|def| def.id == id && !def.fixed()))
        {
            return Ok(result("not-ready"));
        }
        let next = self.snapshot.document.edited(&edit, self.profile);
        let rows = config::effective(defs, &next, self.profile);
        let invalid = rows.iter().find(|row| {
            edit.id().is_none_or(|id| row.id == id)
                && (row.issue.is_some() || !row.conflicts.is_empty())
        });
        let displaced = match &edit {
            Edit::Set(id, _) => rows.iter().find(|row| row.conflicts.contains(id)),
            _ => None,
        };
        if invalid.is_some() || displaced.is_some() {
            let mut response = result("conflict");
            if let Some(issue) = invalid.and_then(|row| row.issue) {
                response["issue"] = json!(issue);
            }
            response["conflicts"] = if let Some(row) = invalid.filter(|r| !r.conflicts.is_empty()) {
                json!(row.conflicts)
            } else {
                json!(displaced
                    .iter()
                    .map(|row| row.id.as_str())
                    .collect::<Vec<_>>())
            };
            return Ok(response);
        }
        let mut raw = serde_json::to_string_pretty(&next).map_err(|e| e.to_string())?;
        raw.push('\n');
        if write_file_atomic(&self.file, raw.as_bytes(), 0o600, Some(0o700)).is_err() {
            return Ok(result("write-failed"));
        }
        self.raw = Some(Some(raw));
        self.snapshot.document = next;
        self.snapshot.status = "ready";
        self.snapshot.error = None;
        self.snapshot.using_defaults = false;
        self.accept(&mut publish);
        Ok(json!({"status":"saved","snapshot":self.snapshot}))
    }
}
