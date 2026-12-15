//! The shell settings file belongs to the desktop's user data, independently of DSH_HOME.
use crate::atomic_write::{self, LockError};
use crate::wire::{JsonKind, WireMap, WireText};
use crate::wire_json::{pretty_object as pretty, JsonRef, WireJson};
use serde::Serialize;
use serde_json::value::{to_raw_value, RawValue};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[path = "desktop_settings_contract.rs"]
mod contract;

type Object = WireMap<Box<RawValue>>;
const POPUP: &str = "allowTestAuthPopupWindow";
const UNLOCK: &str = "channelUnlocked";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Effect {
    Unchanged,
    Unknown,
    Written,
}
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Problem {
    Read,
    Invalid {
        reason: &'static str,
        #[serde(skip_serializing_if = "Option::is_none")]
        field: Option<&'static str>,
    },
    Write {
        operation: &'static str,
        effect: Effect,
    },
}
#[derive(Debug)]
pub struct SettingsError {
    pub path: PathBuf,
    pub problem: Problem,
    cause: Option<String>,
    permission: bool,
}
impl SettingsError {
    /// Short reason for a failed channel change, as `channelSaveFailure` reports it.
    pub fn channel_save_failure(&self) -> &'static str {
        match self.problem {
            Problem::Write {
                effect: Effect::Unknown,
                ..
            } => "uncertain",
            Problem::Invalid { .. } => "format",
            _ if self.permission => "permission",
            _ => "save",
        }
    }
}
impl std::fmt::Display for SettingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = match self.problem {
            Problem::Read => "read",
            Problem::Invalid { .. } => "invalid",
            Problem::Write { .. } => "write",
        };
        write!(f, "desktop settings: {kind}: {}", self.path.display())
    }
}
impl std::error::Error for SettingsError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Channel(&'static str);
impl Channel {
    pub fn parse(text: &str) -> Option<Self> {
        contract::CHANNELS
            .iter()
            .copied()
            .find(|&c| c == text)
            .map(Self)
    }
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

pub struct PreferencesPatch {
    pub allow_popup: Option<bool>,
    pub channel: Option<Channel>,
    pub unlocked: Option<bool>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelSettings {
    pub channel: &'static str,
    pub unlocked: bool,
    pub config_version: &'static str,
}

pub struct SettingsFile {
    pub path: PathBuf,
}
struct Document {
    root: Object,
    updates: Option<Object>,
}
#[derive(Clone, Copy)]
enum Mutation<'a> {
    Initialize,
    Save(&'a PreferencesPatch),
}

enum MutationError {
    File(SettingsError),
    Io(String, bool),
}
impl From<LockError> for MutationError {
    fn from(e: LockError) -> Self {
        Self::Io(e.to_string(), false)
    }
}
impl From<io::Error> for MutationError {
    fn from(e: io::Error) -> Self {
        Self::Io(e.to_string(), e.kind() == io::ErrorKind::PermissionDenied)
    }
}
impl From<SettingsError> for MutationError {
    fn from(e: SettingsError) -> Self {
        Self::File(e)
    }
}

fn same(text: &WireText, key: &str) -> bool {
    text.0.iter().copied().eq(key.encode_utf16())
}
fn raw<T: Serialize>(v: &T) -> Box<RawValue> {
    to_raw_value(v).expect("serializable settings field")
}
fn member<'a>(obj: &'a Object, key: &str) -> Option<&'a RawValue> {
    obj.get(&key.encode_utf16().collect::<Vec<_>>())
        .map(|v| v.as_ref())
}
// Zod copies declared keys first, then the rest of its loose object. As in
// the original, the two schema objects discard __proto__, nested opaque data does not.
fn loose_object(input: JsonRef<'_>, declared: &[&str]) -> Object {
    let mut result = Object::default();
    for &name in declared {
        if let Some(value) = input.member(name) {
            result.insert(name.into(), raw(&value));
        }
    }
    for key in input.keys().expect("validated settings object") {
        if !same(key, "__proto__") && !declared.iter().any(|k| same(key, k)) {
            result.insert(key.clone(), raw(&input.field(&key.0).unwrap()));
        }
    }
    result
}
impl Document {
    fn empty() -> Self {
        Self {
            root: Object::default(),
            updates: None,
        }
    }
    fn versioned(&self) -> bool {
        member(&self.root, "version").is_some()
    }
    fn field(&self, key: &str) -> Option<&RawValue> {
        self.updates.as_ref().and_then(|u| member(u, key))
    }
    fn boolean(&self, key: &str) -> Result<Option<bool>, ()> {
        self.field(key)
            .map(|r| serde_json::from_str::<bool>(r.get()).map_err(|_| ()))
            .transpose()
    }
    fn channel(&self) -> Result<Option<Channel>, ()> {
        self.field("channel")
            .map(|r| {
                serde_json::from_str::<String>(r.get())
                    .ok()
                    .as_deref()
                    .and_then(Channel::parse)
                    .ok_or(())
            })
            .transpose()
    }
    fn keep_on_init(&self) -> bool {
        self.versioned()
            || self.boolean(POPUP).is_err()
            || self.channel().is_err()
            || self.boolean(UNLOCK).is_err()
    }
    fn commit(&mut self) {
        self.root.insert("version".into(), raw(&contract::VERSION));
        if let Some(u) = &self.updates {
            self.root.insert("updates".into(), raw(u));
        }
    }
    fn migrate(&mut self) {
        if let Some(updates) = self.updates.take() {
            let mut kept = Object::default();
            for (key, value) in updates.entries() {
                if !same(key, UNLOCK) {
                    kept.insert(key.clone(), value.clone());
                }
            }
            if member(&kept, "channel").is_some_and(|r| r.get() == "\"nightly\"") {
                kept.insert("channel".into(), raw(&"stable"));
            }
            self.updates = Some(kept);
        }
        self.commit();
    }
    fn patch(&mut self, patch: &PreferencesPatch) {
        let updates = self.updates.get_or_insert_with(Object::default);
        if let Some(value) = patch.allow_popup {
            updates.insert(POPUP.into(), raw(&value));
        }
        if let Some(value) = patch.channel {
            updates.insert("channel".into(), raw(&value.as_str()));
        }
        if let Some(value) = patch.unlocked {
            updates.insert(UNLOCK.into(), raw(&value));
        }
        self.commit();
    }
}

impl SettingsFile {
    pub fn new(user_data: &Path) -> Self {
        Self {
            path: contract::PATH
                .iter()
                .fold(user_data.to_owned(), |p, s| p.join(s)),
        }
    }
    fn error(&self, problem: Problem, cause: Option<String>) -> SettingsError {
        SettingsError {
            path: self.path.clone(),
            problem,
            cause,
            permission: false,
        }
    }
    fn invalid(&self, reason: &'static str, field: Option<&'static str>) -> SettingsError {
        self.error(Problem::Invalid { reason, field }, None)
    }
    fn read(&self) -> Result<Option<Document>, SettingsError> {
        let bytes = match fs::read(&self.path) {
            Ok(v) => v,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                let mut error = self.error(Problem::Read, Some(e.to_string()));
                error.permission = e.kind() == io::ErrorKind::PermissionDenied;
                return Err(error);
            }
        };
        let json = serde_json::from_str::<WireJson>(&String::from_utf8_lossy(&bytes))
            .map_err(|_| self.invalid("json", None))?;
        let root = json.root();
        if root.kind() != JsonKind::Object
            || root
                .member("version")
                .is_some_and(|v| !v.text().is_some_and(|s| same(s, contract::VERSION)))
            || root
                .member("updates")
                .is_some_and(|v| v.kind() != JsonKind::Object)
        {
            return Err(self.invalid("structure", None));
        }
        let updates = root.member("updates").map(|v| loose_object(v, &[]));
        Ok(Some(Document {
            root: loose_object(root, &["version", "updates"]),
            updates,
        }))
    }
    fn initialize(&self) -> Result<Option<Document>, SettingsError> {
        let current = self.read()?;
        if current.as_ref().is_some_and(Document::keep_on_init) {
            return Ok(current);
        }
        self.mutate(Mutation::Initialize)
    }
    fn mutate(&self, request: Mutation<'_>) -> Result<Option<Document>, SettingsError> {
        let mut effect = Effect::Unchanged;
        let result = (|| {
            atomic_write::mkdir(self.path.parent().unwrap(), Some(0o700))?;
            atomic_write::with_file_lock(&self.path, Default::default(), || {
                let current = self.read()?;
                let mut doc = match (request, current) {
                    (Mutation::Initialize, Some(doc)) if doc.keep_on_init() => {
                        return Ok(Some(doc))
                    }
                    (Mutation::Initialize, None) => {
                        let mut doc = Document::empty();
                        doc.patch(&PreferencesPatch {
                            allow_popup: Some(false),
                            channel: None,
                            unlocked: None,
                        });
                        let contents = pretty(&doc.root);
                        effect = Effect::Unknown;
                        match atomic_write::exclusive(&self.path, 0o600) {
                            Ok(mut file) => file.write_all(contents.as_bytes())?,
                            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                                effect = Effect::Unchanged;
                                return Ok(self.read()?);
                            }
                            Err(e) => return Err(MutationError::from(e)),
                        }
                        effect = Effect::Written;
                        return Ok(Some(doc));
                    }
                    (_, doc) => doc.unwrap_or_else(Document::empty),
                };
                match request {
                    Mutation::Initialize => doc.migrate(),
                    Mutation::Save(patch) => doc.patch(patch),
                }
                let contents = pretty(&doc.root);
                effect = Effect::Unknown;
                atomic_write::write_file_atomic(&self.path, contents.as_bytes(), 0o600, None)?;
                effect = Effect::Written;
                Ok(Some(doc))
            })
        })();
        result.map_err(|e| match e {
            MutationError::File(e) => e,
            MutationError::Io(cause, permission) => {
                let operation = match request {
                    Mutation::Initialize => "initialize",
                    Mutation::Save(_) => "save",
                };
                let mut error = self.error(Problem::Write { operation, effect }, Some(cause));
                error.permission = permission;
                error
            }
        })
    }
    pub fn startup_popup(&self) -> bool {
        let loaded = self.initialize().and_then(|d| {
            d.as_ref()
                .map(|d| d.boolean(POPUP))
                .unwrap_or(Ok(None))
                .map_err(|_| self.invalid("field", Some(POPUP)))
        });
        match loaded {
            Ok(value) => value.unwrap_or(false),
            Err(e) => {
                let _=writeln!(io::stderr().lock(),"desktop settings: {}: using defaults because settings could not be loaded: {e}",self.path.display());
                false
            }
        }
    }
    pub fn load_channel(&self) -> Result<ChannelSettings, SettingsError> {
        let Some(doc) = self.read()? else {
            return Ok(contract::missing_channel());
        };
        let selected = doc
            .channel()
            .map_err(|_| self.invalid("field", Some("channel")))?;
        let unlock = doc
            .boolean(UNLOCK)
            .map_err(|_| self.invalid("field", Some(UNLOCK)))?;
        Ok(contract::channel_settings(
            doc.versioned(),
            unlock,
            selected.map(Channel::as_str),
        ))
    }
    pub fn save_updates(&self, patch: &PreferencesPatch) -> Result<(), SettingsError> {
        self.mutate(Mutation::Save(patch)).map(|_| ())
    }
    pub fn save_channel(&self, channel: Channel) -> Result<(), SettingsError> {
        if let Err(error) = self.save_updates(&PreferencesPatch {
            allow_popup: None,
            channel: Some(channel),
            unlocked: Some(true),
        }) {
            let Problem::Write { effect, .. } = error.problem else {
                return Err(error);
            };
            let entry = serde_json::json!({"time":chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis,true),
                "event":"settings-save-failed","effect":effect,"path":self.path.to_string_lossy(),"reason":error.cause.as_deref().unwrap_or("")});
            let mut log = self.path.as_os_str().to_owned();
            log.push(".save.jsonl");
            let appended = (|| -> io::Result<()> {
                let mut opts = fs::OpenOptions::new();
                opts.create(true).append(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    opts.mode(0o600);
                }
                let mut f = opts.open(log)?;
                f.write_all(format!("{entry}\n").as_bytes())?;
                f.sync_all()
            })();
            if let Err(e) = appended {
                let _ = writeln!(
                    io::stderr().lock(),
                    "desktop settings: could not persist save warning {entry}: {e}"
                );
            }
            if effect != Effect::Written {
                return Err(error);
            }
        }
        Ok(())
    }
}

/// Startup captures popup consent once and resolves the update channel with a fresh read.
pub struct StartupSettings {
    pub file: SettingsFile,
    pub allow_test_auth_popup_window: bool,
    channel: std::sync::Mutex<Result<ChannelSettings, SettingsError>>,
}
impl StartupSettings {
    pub fn open(user_data: &Path) -> Self {
        let file = SettingsFile::new(user_data);
        let allow_test_auth_popup_window = file.startup_popup();
        let channel = file.load_channel();
        Self {
            file,
            allow_test_auth_popup_window,
            channel: std::sync::Mutex::new(channel),
        }
    }
    pub fn selected_channel(&self) -> Option<ChannelSettings> {
        self.channel.lock().unwrap().as_ref().ok().copied()
    }

    pub fn channel_error(&self) -> Option<&'static str> {
        self.channel.lock().unwrap().as_ref().err().map(configuration_error)
    }

    pub fn reload_channel(&self) {
        let mut channel = self.channel.lock().unwrap();
        *channel = self.file.load_channel();
    }

    /// An unknown save outcome suspends the configuration until it is read again.
    pub fn suspend(&self, error: SettingsError) {
        *self.channel.lock().unwrap() = Err(error);
    }

    pub fn channel_state(&self) -> serde_json::Value {
        match &*self.channel.lock().unwrap() {
            Ok(c) => {
                serde_json::json!({"channel":c.channel,"unlocked":c.unlocked,"changing":false})
            }
            Err(e) => {
                serde_json::json!({"channel":null,"unlocked":false,"changing":false,"error":configuration_error(e)})
            }
        }
    }
}


fn configuration_error(error: &SettingsError) -> &'static str {
    let (kind, reason, field) = match error.problem {
        Problem::Invalid { reason, field } => ("invalid", Some(reason), field),
        Problem::Read => ("read", None, None),
        Problem::Write { .. } => ("write", None, None),
    };
    contract::configuration_failure(kind, reason, field)
}

#[cfg(test)]
mod startup_reload_tests {
    use super::*;

    #[test]
    fn reloads_configuration_without_replacing_the_startup_popup_choice() {
        let dir = tempfile::tempdir().unwrap();
        let file = SettingsFile::new(dir.path());
        std::fs::create_dir_all(file.path.parent().unwrap()).unwrap();
        std::fs::write(&file.path, "invalid json").unwrap();
        let state = StartupSettings::open(dir.path());
        let initial_popup = state.allow_test_auth_popup_window;
        assert_eq!(state.channel_error(), Some("format"));
        std::fs::remove_file(&file.path).unwrap();
        state.reload_channel();
        assert_eq!(state.channel_error(), None);
        assert_eq!(state.channel_state()["channel"], "stable");
        assert_eq!(state.allow_test_auth_popup_window, initial_popup);
    }
}
