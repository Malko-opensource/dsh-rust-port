//! `src/application-access.ts`: application consent checked before native
//! observations and input. Saved (`Always allow`) and session decisions live in
//! the permission store; a missing answerer refuses; dispatch rechecks the
//! selected handle under the application's lease after any preparation; and
//! revocation cancels owned operations and invalidates their helpers.
//!
//! The host supplies the human answerer ([`AccessQuestions`], the context's
//! `userQuestions`) and the helper connection ([`AccessClient`], `NativeClient`).

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, OnceLock, RwLock};

use indexmap::{IndexMap, IndexSet};
use regex::Regex;
use serde_json::{json, Map, Value};

use super::abort::{abort_error, AbortController, AbortSignal};
use super::application_identity::{
    application_attributes, matching_applications, ApplicationGrant, ApplicationIdentity,
    Attributes,
};
use super::locales::{Display, APPLICATION_ACCESS_DISPLAY, SESSION_APPLICATION_ACCESS_DISPLAY};
use super::native_error::NativeError;
use super::permission_store::{grant_json, plain_error, CuaPermissionStore, PermissionTransaction};
use super::schema::{issues_json, z, Issue, Schema, StrCheck};
use super::system_input::{js_trim, Answer};

/// The question id the original asks under.
pub const QUESTION_ID: &str = "cua-app-access";
pub const ALLOW_SESSION: &str = "Allow for this session";
pub const DENY: &str = "Deny";
pub const ALWAYS_ALLOW: &str = "Always allow";

fn hex_id() -> Schema {
    static HEX: OnceLock<Regex> = OnceLock::new();
    let regex = HEX
        .get_or_init(|| Regex::new("^[a-f0-9]{64}$").expect("regex"))
        .clone();
    Schema::Str(vec![StrCheck::Regex(regex, "/^[a-f0-9]{64}$/".into())])
}

fn without_host_id(value: &Value) -> Option<String> {
    value
        .as_object()
        .is_some_and(|attributes| attributes.contains_key("cua.id"))
        .then(|| "cua.id is assigned by the Host".to_owned())
}

/// `ApplicationAuthorizationResult`: native identity admission before any observation or input.
pub fn authorization_schema() -> Schema {
    z::object(vec![
        ("id", hex_id()),
        ("name", z::string()),
        ("executablePath", z::optional(z::min1())),
        ("persistable", z::boolean()),
        ("iconPath", z::optional(z::min1())),
        (
            "attributes",
            z::optional(Schema::Refine(
                Box::new(z::record(z::min1(), z::array(z::min1()))),
                without_host_id,
            )),
        ),
    ])
}

pub(crate) fn zod_error(issues: &[Issue]) -> NativeError {
    NativeError {
        code: "ZodError".into(),
        message: serde_json::to_string_pretty(&issues_json(issues)).unwrap_or_default(),
    }
}

/// `ApplicationAuthorizationResult.shape.id.parse(id)`.
///
/// # Errors
/// `ZodError` with zod's issues.
pub fn parse_application_id(id: &str) -> Result<String, NativeError> {
    hex_id()
        .parse(&Value::from(id))
        .map(|_| id.to_owned())
        .map_err(|issues| zod_error(&issues))
}

fn attributes_of_value(value: &Value) -> Option<Attributes> {
    value.as_object().map(|object| {
        object
            .iter()
            .map(|(key, values)| {
                let values = values
                    .as_array()
                    .map(|values| {
                        values
                            .iter()
                            .filter_map(|v| v.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                (key.clone(), values)
            })
            .collect()
    })
}

fn attributes_value(attributes: &Attributes) -> Value {
    Value::Object(
        attributes
            .iter()
            .map(|(key, values)| (key.clone(), json!(values)))
            .collect(),
    )
}

fn grant_of_value(value: &Value) -> ApplicationGrant {
    let text = |key: &str| value[key].as_str().map(str::to_owned);
    ApplicationGrant {
        id: text("id").unwrap_or_default(),
        name: text("name").unwrap_or_default(),
        executable_path: text("executablePath"),
        icon_path: text("iconPath"),
    }
}

/// A parsed `ApplicationAuthorizationResult`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuthorizationResult {
    pub id: String,
    pub name: String,
    pub executable_path: Option<String>,
    pub persistable: bool,
    pub icon_path: Option<String>,
    pub attributes: Option<Attributes>,
}

impl AuthorizationResult {
    /// Parse the helper's answer.
    ///
    /// # Errors
    /// `ZodError` with zod's issues.
    pub fn parse(value: &Value) -> Result<Self, NativeError> {
        let value = authorization_schema()
            .parse(value)
            .map_err(|issues| zod_error(&issues))?;
        let grant = grant_of_value(&value);
        Ok(Self {
            id: grant.id,
            name: grant.name,
            executable_path: grant.executable_path,
            persistable: value["persistable"] == true,
            icon_path: grant.icon_path,
            attributes: value.get("attributes").and_then(attributes_of_value),
        })
    }

    /// The grant without `persistable` and `attributes`.
    pub fn grant(&self) -> ApplicationGrant {
        ApplicationGrant {
            id: self.id.clone(),
            name: self.name.clone(),
            executable_path: self.executable_path.clone(),
            icon_path: self.icon_path.clone(),
        }
    }

    fn observation(&self) -> ApplicationIdentity {
        ApplicationIdentity {
            id: self.id.clone(),
            attributes: self.attributes.clone(),
        }
    }
}

/// The live agent asking: `id` is the session-owned `Agent['id']`; `instance` is the
/// agent object's identity (a new agent of the same session has another instance).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AgentRef {
    pub id: String,
    pub instance: u64,
}

/// The helper connection that issued application handles (`NativeClient`).
pub trait AccessClient: Send + Sync {
    fn disposed(&self) -> bool;
    /// Stop accepting work immediately (`invalidate`).
    fn invalidate(&self);
    /// Close and join cleanup (`dispose`).
    ///
    /// # Errors
    /// Cleanup failures.
    fn dispose(&self) -> Result<(), NativeError>;
}

/// The application approval question (`questions.ask({ questions: [...] })`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicationQuestion {
    pub id: &'static str,
    pub question: String,
    pub detail: &'static str,
    /// Option labels in the original's order.
    pub options: Vec<&'static str>,
    pub approve: &'static str,
    pub reject: &'static str,
    pub always: Option<&'static str>,
    pub subject_name: String,
    pub subject_icon: Option<String>,
    pub display: Display,
}

/// Why an ask ended without answers (`UserQuestionError` codes, or another failure).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuestionFailure {
    /// `ASK_CANCELLED`: the user dismissed the question.
    Cancelled,
    /// `DELEGATED_CALLER`: delegated tasks cannot ask.
    Delegated,
    /// Any other failure, rethrown unchanged.
    Other(NativeError),
}

/// The context's `userQuestions` service.
pub trait AccessQuestions: Send + Sync {
    /// Ask the human; `signal` is the calling tool's lifetime.
    ///
    /// # Errors
    /// See [`QuestionFailure`].
    fn ask(
        &self,
        agent: &AgentRef,
        signal: &AbortSignal,
        question: &ApplicationQuestion,
    ) -> Result<Vec<Answer>, QuestionFailure>;
}

/// `CuaApplicationState`: saved grants and refused applications.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApplicationState {
    pub allowed_apps: Vec<ApplicationGrant>,
    pub blocked_apps: Vec<ApplicationGrant>,
    pub persistent_available: bool,
}

struct Selection {
    identity: ApplicationGrant,
    persistent: bool,
    session_id: String,
    revoked: u64,
    revision: u64,
    lifetime: AbortController,
}

struct ClientSelections {
    client: Arc<dyn AccessClient>,
    agent: AgentRef,
    handles: IndexMap<String, Arc<Selection>>,
}

#[derive(Default)]
struct Done {
    settled: Mutex<bool>,
    changed: Condvar,
}

impl Done {
    fn settle(&self) {
        *self.settled.lock().expect("done lock") = true;
        self.changed.notify_all();
    }
    fn wait(&self) {
        let mut settled = self.settled.lock().expect("done lock");
        while !*settled {
            settled = self.changed.wait(settled).expect("done lock");
        }
    }
}

struct ActiveOperation {
    agent: AgentRef,
    client: Arc<dyn AccessClient>,
    identity: Arc<Mutex<ApplicationGrant>>,
    controller: AbortController,
    done: Arc<Done>,
}

struct PendingSelection {
    attributes: Attributes,
    done: Arc<Done>,
}

#[derive(Default)]
struct Inner {
    clients: IndexMap<usize, ClientSelections>,
    active: IndexMap<u64, ActiveOperation>,
    next_operation: u64,
    selections: HashMap<String, IndexMap<String, PendingSelection>>,
}

fn client_key(client: &Arc<dyn AccessClient>) -> usize {
    Arc::as_ptr(client).cast::<()>() as usize
}

fn revoked_error() -> NativeError {
    NativeError::new(
        "APP_ACCESS_REVOKED",
        "Application access was revoked; stop using this application",
    )
}

fn closed_error() -> NativeError {
    NativeError::new(
        "NATIVE_CLOSED",
        "Helper is closed; acquire fresh application handles",
    )
}

fn denied(name: &str) -> NativeError {
    NativeError::new(
        "APP_ACCESS_DENIED",
        &format!(
            "The user denied access to {name}. Do not retry or use another tool to bypass this decision."
        ),
    )
}

fn empty() -> Value {
    json!({"revoked": 0, "sessions": {}})
}

fn applications_of(state: &Value) -> IndexMap<String, Value> {
    state["applications"]
        .as_object()
        .map(|apps| apps.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
        .unwrap_or_default()
}

fn stored_attributes(app: &Value) -> Option<Attributes> {
    app.get("attributes").and_then(attributes_of_value)
}

fn matching(
    apps: &IndexMap<String, Value>,
    identity: &ApplicationIdentity,
) -> Vec<(String, Value)> {
    let parsed: IndexMap<String, (Value, Option<Attributes>)> = apps
        .iter()
        .map(|(id, app)| (id.clone(), (app.clone(), stored_attributes(app))))
        .collect();
    matching_applications(&parsed, identity, |(_, attributes)| attributes.as_ref())
        .into_iter()
        .map(|(id, (app, _))| (id.to_owned(), app.clone()))
        .collect()
}

fn session_of<'a>(app: &'a Value, session_id: &str) -> Option<&'a Value> {
    app["sessions"].get(session_id)
}

/// A stored generation or revision by numeric value: the schema admits integral JSON
/// numbers such as `2.0` or `2e0`, which compare equal to `2` as in JavaScript.
fn number(value: &Value) -> u64 {
    value
        .as_u64()
        .or_else(|| {
            value
                .as_f64()
                .filter(|n| n.fract() == 0.0 && *n >= 0.0)
                .map(|n| n as u64)
        })
        .unwrap_or(0)
}

/// `save`: write `app` and the learned attributes of every connected record; skip
/// the write when nothing changed.
fn save(
    transaction: &mut PermissionTransaction<'_>,
    id: &str,
    app: Value,
    observation: &ApplicationIdentity,
) -> Result<(), NativeError> {
    let current = transaction.state()["applications"].clone();
    let mut applications = applications_of(transaction.state());
    applications.insert(id.to_owned(), app);
    let matches = matching(
        &applications,
        &ApplicationIdentity {
            id: id.to_owned(),
            attributes: observation.attributes.clone(),
        },
    );
    let stored: Vec<(String, Option<Attributes>)> = matches
        .iter()
        .map(|(member, app)| (member.clone(), stored_attributes(app)))
        .collect();
    let mut identities = vec![(observation.id.as_str(), observation.attributes.as_ref())];
    identities.extend(stored.iter().map(|(m, a)| (m.as_str(), a.as_ref())));
    let attributes = attributes_value(&application_attributes(&identities));
    for (member, mut permission) in matches {
        permission["attributes"] = attributes.clone();
        applications.insert(member, permission);
    }
    let next: Map<String, Value> = applications.into_iter().collect();
    if Value::Object(next.clone()) == current {
        return Ok(());
    }
    let mut state = transaction.state().clone();
    state["applications"] = Value::Object(next);
    transaction.save(state)
}

/// Owns application consent and cancels operations when saved access is removed.
pub struct ApplicationAccess {
    store: Arc<CuaPermissionStore>,
    questions: RwLock<Option<Arc<dyn AccessQuestions>>>,
    inner: Mutex<Inner>,
    lifetime: AbortController,
    disposal: Mutex<bool>,
}

/// What `run` and `readCached` hold for one selected handle.
struct Authorized {
    agent: AgentRef,
    client: Arc<dyn AccessClient>,
    selected: Arc<Selection>,
    lifetime: AbortSignal,
}

impl ApplicationAccess {
    /// `new ApplicationAccess(ctx, { store })`; `questions` is the context's `userQuestions`.
    pub fn new(
        store: Arc<CuaPermissionStore>,
        questions: Option<Arc<dyn AccessQuestions>>,
    ) -> Self {
        Self {
            store,
            questions: RwLock::new(questions),
            inner: Mutex::new(Inner::default()),
            lifetime: AbortController::new(),
            disposal: Mutex::new(false),
        }
    }

    /// The `userQuestions` service appeared or went away.
    pub fn set_questions(&self, questions: Option<Arc<dyn AccessQuestions>>) {
        *self.questions.write().expect("questions lock") = questions;
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().expect("access lock")
    }

    /// Cancel consent waits and join owned operations.
    pub fn dispose(&self) {
        let mut disposal = self.disposal.lock().expect("disposal lock");
        if *disposal {
            return;
        }
        *disposal = true;
        self.lifetime.abort(abort_error());
        self.store.drain();
        let dones: Vec<Arc<Done>> = self
            .lock()
            .active
            .values()
            .map(|op| Arc::clone(&op.done))
            .collect();
        for done in dones {
            done.wait();
        }
        self.lock().clients.clear();
    }

    /// Project application decisions without requesting native permissions.
    ///
    /// # Errors
    /// Store failures.
    pub fn status(&self) -> Result<ApplicationState, NativeError> {
        let persistent_available = self.store.persistent();
        self.store.with_state(&self.lifetime.signal(), |t| {
            let applications = applications_of(t.state());
            let mut state = ApplicationState {
                persistent_available,
                ..ApplicationState::default()
            };
            let mut seen = IndexSet::new();
            for id in applications.keys() {
                if seen.contains(id) {
                    continue;
                }
                let group = matching(
                    &applications,
                    &ApplicationIdentity {
                        id: id.clone(),
                        attributes: None,
                    },
                );
                seen.extend(group.iter().map(|(member, _)| member.clone()));
                if let Some(saved) = group.iter().find_map(|(_, app)| app.get("always")) {
                    state.allowed_apps.push(grant_of_value(saved));
                } else if let Some(refused) = group.iter().find_map(|(_, app)| {
                    app["sessions"]
                        .as_object()
                        .and_then(|sessions| sessions.values().find(|s| s["decision"] == "deny"))
                }) {
                    state
                        .blocked_apps
                        .push(grant_of_value(&refused["identity"]));
                }
            }
            Ok(state)
        })
    }

    fn with_applications<T>(
        &self,
        ids: &[String],
        operation: impl FnOnce() -> Result<T, NativeError>,
    ) -> Result<T, NativeError> {
        match ids.split_first() {
            None => operation(),
            Some((id, rest)) => self
                .store
                .with_application(id, &self.lifetime.signal(), || {
                    self.with_applications(rest, operation)
                }),
        }
    }

    /// Remove saved and session consent and join affected native operations.
    ///
    /// # Errors
    /// Abort, validation, storage, and `AggregateError` when helper cleanup failed.
    pub fn revoke(&self, id: &str) -> Result<(), NativeError> {
        self.lifetime.signal().throw_if_aborted()?;
        let id = parse_application_id(id)?;
        let mut clients: IndexMap<usize, Arc<dyn AccessClient>> = IndexMap::new();
        for client in self.invalidate(&id, None) {
            clients.insert(client_key(&client), client);
        }
        let mut members: IndexSet<String> = IndexSet::from([id.clone()]);
        let identity = ApplicationIdentity {
            id: id.clone(),
            attributes: None,
        };
        loop {
            self.store.with_state(&self.lifetime.signal(), |t| {
                let applications = applications_of(t.state());
                members.extend(
                    matching(&applications, &identity)
                        .into_iter()
                        .map(|(m, _)| m),
                );
                Ok(())
            })?;
            for member in members.clone() {
                for client in self.invalidate(&member, None) {
                    clients.insert(client_key(&client), client);
                }
            }
            let mut sorted: Vec<String> = members.iter().cloned().collect();
            sorted.sort();
            let persistent = self.store.persistent();
            let complete = self.with_applications(&sorted, || {
                self.store.with_state(&self.lifetime.signal(), |t| {
                    let mut applications = applications_of(t.state());
                    if matching(&applications, &identity)
                        .iter()
                        .any(|(member, _)| !members.contains(member))
                    {
                        return Ok(false);
                    }
                    for member in &members {
                        let mut app = applications.get(member).cloned().unwrap_or_else(empty);
                        if app.get("always").is_some() && !persistent {
                            return Err(plain_error(
                                "Application permissions cannot be saved in this composition",
                            ));
                        }
                        let object = app.as_object_mut().expect("application object");
                        object.shift_remove("always");
                        let revoked = number(&object["revoked"]) + 1;
                        object.insert("revoked".into(), revoked.into());
                        if let Some(sessions) = object["sessions"].as_object_mut() {
                            for session in sessions.values_mut() {
                                session["decision"] = "deny".into();
                                session["revision"] = (number(&session["revision"]) + 1).into();
                            }
                        }
                        applications.insert(member.clone(), app);
                    }
                    let mut state = t.state().clone();
                    state["applications"] = Value::Object(applications.into_iter().collect());
                    t.save(state)?;
                    Ok(true)
                })
            })?;
            if complete {
                break;
            }
        }
        let mut failed = false;
        for client in clients.values() {
            failed |= client.dispose().is_err();
        }
        let dones: Vec<Arc<Done>> = self
            .lock()
            .active
            .values()
            .filter(|op| members.contains(&op.identity.lock().expect("identity lock").id))
            .map(|op| Arc::clone(&op.done))
            .collect();
        for done in dones {
            done.wait();
        }
        if failed {
            return Err(NativeError {
                code: "AggregateError".into(),
                message: "Application access was revoked, but helper cleanup failed".into(),
            });
        }
        Ok(())
    }

    /// Clear refusals without granting access or restoring old handles.
    ///
    /// # Errors
    /// Validation and storage failures.
    pub fn retry_approval(&self, id: &str) -> Result<(), NativeError> {
        let id = parse_application_id(id)?;
        self.store.with_state(&self.lifetime.signal(), |t| {
            let mut applications = applications_of(t.state());
            let identity = ApplicationIdentity {
                id: id.clone(),
                attributes: None,
            };
            let mut changed = false;
            for (member, mut app) in matching(&applications, &identity) {
                let Some(sessions) = app["sessions"].as_object_mut() else {
                    continue;
                };
                if !sessions.values().any(|s| s["decision"] == "deny") {
                    continue;
                }
                changed = true;
                for session in sessions.values_mut() {
                    if session["decision"] == "deny" {
                        session["decision"] = "ask".into();
                        session["revision"] = (number(&session["revision"]) + 1).into();
                    }
                }
                applications.insert(member, app);
            }
            if changed {
                let mut state = t.state().clone();
                state["applications"] = Value::Object(applications.into_iter().collect());
                t.save(state)?;
            }
            Ok(())
        })
    }

    /// Obtain consent for a freshly selected native handle. Free text never grants access.
    ///
    /// # Errors
    /// `APP_ACCESS_DENIED`, `APP_ACCESS_REVOKED`, `APP_APPROVAL_UNAVAILABLE`, `NATIVE_CLOSED`,
    /// the abort reason, the answerer's own failure, or a store failure.
    pub fn select(
        &self,
        agent: &AgentRef,
        client: &Arc<dyn AccessClient>,
        handle: &str,
        identity: &AuthorizationResult,
        signal: &AbortSignal,
        icon: Option<&str>,
    ) -> Result<(), NativeError> {
        let observation = identity.observation();
        let shared = Arc::new(Mutex::new(identity.grant()));
        let mut identity = identity.clone();
        self.with_operation(agent, client, Arc::clone(&shared), signal, |signal| {
            self.select_in_order(agent, &observation, || {
                let set_id = |identity: &mut AuthorizationResult, id: String| {
                    shared.lock().expect("identity lock").id = id.clone();
                    identity.id = id;
                };
                signal.throw_if_aborted()?;
                let key = client_key(client);
                let existing = if client.disposed() {
                    None
                } else {
                    self.lock()
                        .clients
                        .get(&key)
                        .and_then(|state| state.handles.get(handle).cloned())
                };
                if let Some(existing) = existing {
                    set_id(&mut identity, existing.identity.id.clone());
                    let permitted = self.store.with_state(signal, |t| {
                        let app = t.state()["applications"].get(&identity.id).cloned();
                        if !Self::permitted(&existing, app.as_ref()) {
                            return Ok(false);
                        }
                        save(t, &identity.id, app.expect("permitted record"), &observation)?;
                        Ok(true)
                    })?;
                    if permitted {
                        return Ok(());
                    }
                    self.invalidate(&identity.id, Some(agent));
                    return Err(NativeError::new(
                        "APP_ACCESS_REVOKED",
                        "Application access changed; acquire a fresh application handle after consent",
                    ));
                }
                let (resolved, observed) = self.store.with_state(signal, |t| {
                    let applications = applications_of(t.state());
                    let matches = matching(&applications, &observation);
                    let session = |app: &Value, decision: &str| {
                        session_of(app, &agent.id).is_some_and(|s| s["decision"] == decision)
                    };
                    let resolved = matches
                        .iter()
                        .find(|(_, app)| identity.persistable && app.get("always").is_some())
                        .or_else(|| matches.iter().find(|(_, app)| session(app, "deny")))
                        .or_else(|| matches.iter().find(|(_, app)| session(app, "allow")))
                        .or_else(|| matches.first())
                        .cloned();
                    Ok(match resolved {
                        Some((id, app)) => (Some(id), app),
                        None => (None, empty()),
                    })
                })?;
                if let Some(id) = resolved {
                    set_id(&mut identity, id);
                }
                let saved = identity.persistable && observed.get("always").is_some();
                let decision = session_of(&observed, &agent.id).map(|s| s["decision"].clone());
                let mut persistent_scope = saved;
                if !saved && decision.as_ref().is_some_and(|d| d == "deny") {
                    return Err(denied(&identity.name));
                }
                if client.disposed() {
                    return Err(closed_error());
                }
                if !saved && !decision.as_ref().is_some_and(|d| d == "allow") {
                    persistent_scope =
                        self.ask(agent, client, signal, &identity, &observation, icon)?;
                }
                if client.disposed() {
                    return Err(closed_error());
                }
                let persistent = self.store.persistent();
                let (revoked, revision) = self.store.with_state(signal, |t| {
                    signal.throw_if_aborted()?;
                    let app = t.state()["applications"]
                        .get(&identity.id)
                        .cloned()
                        .unwrap_or_else(empty);
                    // Generations compare by numeric value (`2.0` equals `2`), as in the pin.
                    let revision_of = |app: &Value| {
                        session_of(app, &agent.id)
                            .map(|s| s.get("revision").map(number))
                    };
                    let revoked_of = |app: &Value| app.get("revoked").map(number);
                    if revoked_of(&app) != revoked_of(&observed)
                        || revision_of(&app) != revision_of(&observed)
                    {
                        return Err(NativeError::new(
                            "APP_ACCESS_REVOKED",
                            "Application consent changed while awaiting approval; select the application again",
                        ));
                    }
                    if persistent_scope && !saved && !persistent {
                        return Err(denied(&identity.name));
                    }
                    let grant = grant_json(&identity.grant());
                    let previous = session_of(&app, &agent.id).cloned();
                    if let Some(previous) = previous
                        .as_ref()
                        .filter(|p| p["decision"] == "allow")
                        .filter(|_| !persistent_scope || app.get("always").is_some())
                    {
                        let result = (number(&app["revoked"]), number(&previous["revision"]));
                        save(t, &identity.id, app, &observation)?;
                        return Ok(result);
                    }
                    let revision = previous.as_ref().map_or(0, |p| number(&p["revision"])) + 1;
                    let mut next = app;
                    if persistent_scope {
                        next["always"] = grant.clone();
                    }
                    next["sessions"][&agent.id] =
                        json!({"identity": grant, "decision": "allow", "revision": revision});
                    let revoked = number(&next["revoked"]);
                    save(t, &identity.id, next, &observation)?;
                    Ok((revoked, revision))
                })?;
                signal.throw_if_aborted()?;
                if client.disposed() {
                    return Err(closed_error());
                }
                let mut inner = self.lock();
                let previous: Vec<usize> = inner
                    .clients
                    .iter()
                    .filter(|(other, state)| state.agent == *agent && **other != key)
                    .map(|(other, _)| *other)
                    .collect();
                for other in previous {
                    if let Some(state) = inner.clients.shift_remove(&other) {
                        for selected in state.handles.values() {
                            selected.lifetime.abort(abort_error());
                        }
                    }
                }
                let state = inner.clients.entry(key).or_insert_with(|| ClientSelections {
                    client: Arc::clone(client),
                    agent: agent.clone(),
                    handles: IndexMap::new(),
                });
                state.handles.insert(
                    handle.to_owned(),
                    Arc::new(Selection {
                        identity: identity.grant(),
                        persistent: persistent_scope,
                        session_id: agent.id.clone(),
                        revoked,
                        revision,
                        lifetime: AbortController::new(),
                    }),
                );
                Ok(())
            })
        })
    }

    /// The human question; returns whether the chosen scope is persistent.
    fn ask(
        &self,
        agent: &AgentRef,
        _client: &Arc<dyn AccessClient>,
        signal: &AbortSignal,
        identity: &AuthorizationResult,
        observation: &ApplicationIdentity,
        icon: Option<&str>,
    ) -> Result<bool, NativeError> {
        let questions = self
            .questions
            .read()
            .expect("questions lock")
            .clone()
            .ok_or_else(|| {
                NativeError::new(
                    "APP_APPROVAL_UNAVAILABLE",
                    "No human answerer is available for application access",
                )
            })?;
        let persistable = identity.persistable && self.store.persistent();
        let display = if persistable {
            APPLICATION_ACCESS_DISPLAY
        } else {
            SESSION_APPLICATION_ACCESS_DISPLAY
        };
        let mut options = vec![ALLOW_SESSION, DENY];
        if persistable {
            options.push(ALWAYS_ALLOW);
        }
        let question = ApplicationQuestion {
            id: QUESTION_ID,
            question: format!(
                "Allow computer use to launch if needed, read, capture, and control {}?",
                identity.name
            ),
            detail: display.detail.en(),
            options,
            approve: ALLOW_SESSION,
            reject: DENY,
            always: persistable.then_some(ALWAYS_ALLOW),
            subject_name: identity.name.clone(),
            subject_icon: icon.map(str::to_owned),
            display,
        };
        let answers = match questions.ask(agent, signal, &question) {
            Ok(answers) => answers,
            Err(QuestionFailure::Cancelled) => {
                self.invalidate(&identity.id, Some(agent));
                if !self.lifetime.signal().aborted() {
                    self.decide(&agent.id, identity, observation, "deny")?;
                }
                return Err(denied(&identity.name));
            }
            Err(QuestionFailure::Delegated) => {
                return Err(NativeError::new(
                    "APP_APPROVAL_UNAVAILABLE",
                    "Application approval is unavailable in delegated tasks; ask the main task to perform this operation",
                ))
            }
            Err(QuestionFailure::Other(error)) => return Err(error),
        };
        signal.throw_if_aborted()?;
        let chosen = answers
            .iter()
            .find(|answer| answer.id == QUESTION_ID)
            .filter(|answer| {
                answer
                    .custom
                    .as_deref()
                    .map_or(true, |c| js_trim(c).is_empty())
                    && answer.selected.len() == 1
            })
            .map(|answer| answer.selected[0].as_str());
        match chosen {
            Some(ALLOW_SESSION) => Ok(false),
            Some(ALWAYS_ALLOW) if identity.persistable && self.store.persistent() => Ok(true),
            _ => {
                self.decide(&agent.id, identity, observation, "deny")?;
                self.invalidate(&identity.id, Some(agent));
                Err(denied(&identity.name))
            }
        }
    }

    /// Enforce live consent at the operation that dispatches native work. `prepare` runs
    /// outside the application lease; dispatch rechecks access under the lease after it settles.
    ///
    /// # Errors
    /// `APP_ACCESS_REQUIRED`, `APP_ACCESS_REVOKED`, `APP_ACCESS_DENIED` (revoked during
    /// dispatch), `NATIVE_CLOSED`, the abort reason, or the callbacks' errors.
    pub fn run<T>(
        &self,
        client: &Arc<dyn AccessClient>,
        handle: &str,
        signal: &AbortSignal,
        dispatch: impl FnOnce(&AbortSignal) -> Result<T, NativeError>,
        prepare: Option<&mut dyn FnMut(&AbortSignal) -> Result<(), NativeError>>,
    ) -> Result<T, NativeError> {
        let authorized = self.authorized_handle(client, handle, signal)?;
        if let Some(prepare) = prepare {
            self.require_access(&authorized)?;
            prepare(&authorized.lifetime)?;
            authorized.lifetime.throw_if_aborted()?;
        }
        let id = authorized.selected.identity.id.clone();
        self.store.with_application(&id, &authorized.lifetime, || {
            self.require_access(&authorized)?;
            self.with_operation(
                &authorized.agent,
                client,
                Arc::new(Mutex::new(authorized.selected.identity.clone())),
                &authorized.lifetime,
                dispatch,
            )
        })
    }

    /// Read helper-owned metadata without queuing behind desktop input; consent is checked
    /// again before delivery.
    ///
    /// # Errors
    /// As [`Self::run`].
    pub fn read_cached<T>(
        &self,
        client: &Arc<dyn AccessClient>,
        handle: &str,
        signal: &AbortSignal,
        read: impl FnOnce(&AbortSignal) -> Result<T, NativeError>,
    ) -> Result<T, NativeError> {
        let authorized = self.authorized_handle(client, handle, signal)?;
        self.with_operation(
            &authorized.agent,
            client,
            Arc::new(Mutex::new(authorized.selected.identity.clone())),
            &authorized.lifetime,
            |operation| {
                self.require_access(&authorized)?;
                let result = read(operation)?;
                self.require_access(&authorized)?;
                Ok(result)
            },
        )
    }

    fn authorized_handle(
        &self,
        client: &Arc<dyn AccessClient>,
        handle: &str,
        signal: &AbortSignal,
    ) -> Result<Authorized, NativeError> {
        let inner = self.lock();
        let Some((state, selected)) = inner
            .clients
            .get(&client_key(client))
            .and_then(|state| state.handles.get(handle).map(|selected| (state, selected)))
        else {
            return Err(NativeError::new(
                "APP_ACCESS_REQUIRED",
                "Select the application with getApp and obtain user consent before reading or controlling it",
            ));
        };
        if selected.lifetime.signal().aborted() {
            return Err(revoked_error());
        }
        let lifetime =
            AbortSignal::any(&[signal, &self.lifetime.signal(), &selected.lifetime.signal()]);
        Ok(Authorized {
            agent: state.agent.clone(),
            client: Arc::clone(client),
            selected: Arc::clone(selected),
            lifetime,
        })
    }

    fn require_access(&self, authorized: &Authorized) -> Result<(), NativeError> {
        let selected = &authorized.selected;
        let permitted = self.store.with_state(&authorized.lifetime, |t| {
            Ok(Self::permitted(
                selected,
                t.state()["applications"].get(&selected.identity.id),
            ))
        })?;
        if !permitted {
            self.invalidate(&selected.identity.id, Some(&authorized.agent));
            return Err(revoked_error());
        }
        if authorized.client.disposed() {
            return Err(closed_error());
        }
        Ok(())
    }

    fn select_in_order(
        &self,
        agent: &AgentRef,
        identity: &ApplicationIdentity,
        select: impl FnOnce() -> Result<(), NativeError>,
    ) -> Result<(), NativeError> {
        let done = Arc::new(Done::default());
        let (id, waits) = {
            let mut inner = self.lock();
            let selections = inner.selections.entry(agent.id.clone()).or_default();
            let matches: Vec<(String, Attributes, Arc<Done>)> =
                matching_applications(selections, identity, |pending| Some(&pending.attributes))
                    .into_iter()
                    .map(|(id, pending)| {
                        (
                            id.to_owned(),
                            pending.attributes.clone(),
                            Arc::clone(&pending.done),
                        )
                    })
                    .collect();
            let id = matches
                .first()
                .map_or_else(|| identity.id.clone(), |(id, _, _)| id.clone());
            let mut identities = vec![(identity.id.as_str(), identity.attributes.as_ref())];
            identities.extend(
                matches
                    .iter()
                    .map(|(id, attrs, _)| (id.as_str(), Some(attrs))),
            );
            let attributes = application_attributes(&identities);
            selections.insert(
                id.clone(),
                PendingSelection {
                    attributes,
                    done: Arc::clone(&done),
                },
            );
            (
                id,
                matches
                    .into_iter()
                    .map(|(_, _, done)| done)
                    .collect::<Vec<_>>(),
            )
        };
        for wait in waits {
            wait.wait();
        }
        let result = select();
        done.settle();
        let mut inner = self.lock();
        if let Some(selections) = inner.selections.get_mut(&agent.id) {
            if selections
                .get(&id)
                .is_some_and(|pending| Arc::ptr_eq(&pending.done, &done))
            {
                selections.shift_remove(&id);
            }
            if selections.is_empty() {
                inner.selections.remove(&agent.id);
            }
        }
        result
    }

    fn with_operation<T>(
        &self,
        agent: &AgentRef,
        client: &Arc<dyn AccessClient>,
        identity: Arc<Mutex<ApplicationGrant>>,
        signal: &AbortSignal,
        dispatch: impl FnOnce(&AbortSignal) -> Result<T, NativeError>,
    ) -> Result<T, NativeError> {
        let controller = AbortController::new();
        let done = Arc::new(Done::default());
        let number = {
            let mut inner = self.lock();
            inner.next_operation += 1;
            let number = inner.next_operation;
            inner.active.insert(
                number,
                ActiveOperation {
                    agent: agent.clone(),
                    client: Arc::clone(client),
                    identity,
                    controller: controller.clone(),
                    done: Arc::clone(&done),
                },
            );
            number
        };
        let lifetime = AbortSignal::any(&[signal, &self.lifetime.signal(), &controller.signal()]);
        let result = (|| {
            lifetime.throw_if_aborted()?;
            let result = dispatch(&lifetime)?;
            lifetime.throw_if_aborted()?;
            Ok(result)
        })();
        let result = match (result, controller.signal().reason()) {
            (Err(_), Some(reason)) => Err(reason),
            (result, _) => result,
        };
        self.lock().active.shift_remove(&number);
        done.settle();
        result
    }

    /// Release the disposed agent's handles while retaining its session decisions.
    pub fn forget(&self, agent: &AgentRef) {
        self.lock().clients.retain(|_, state| state.agent != *agent);
    }

    fn permitted(selection: &Selection, app: Option<&Value>) -> bool {
        let Some(app) = app else {
            return false;
        };
        let session = session_of(app, &selection.session_id);
        !selection.lifetime.signal().aborted()
            && number(&app["revoked"]) == selection.revoked
            && if selection.persistent {
                app.get("always").is_some()
            } else {
                session.is_some_and(|s| {
                    s["decision"] == "allow" && number(&s["revision"]) == selection.revision
                })
            }
    }

    fn decide(
        &self,
        session_id: &str,
        identity: &AuthorizationResult,
        observation: &ApplicationIdentity,
        decision: &str,
    ) -> Result<(), NativeError> {
        self.store.with_state(&self.lifetime.signal(), |t| {
            let mut app = t.state()["applications"]
                .get(&identity.id)
                .cloned()
                .unwrap_or_else(empty);
            let revision = session_of(&app, session_id).map_or(0, |s| number(&s["revision"])) + 1;
            let mut stored = Map::new();
            stored.insert("id".into(), identity.id.clone().into());
            stored.insert("name".into(), identity.name.clone().into());
            if let Some(path) = &identity.executable_path {
                stored.insert("executablePath".into(), path.clone().into());
            }
            app["sessions"][session_id] =
                json!({"identity": stored, "decision": decision, "revision": revision});
            let observation = ApplicationIdentity {
                id: identity.id.clone(),
                attributes: observation.attributes.clone(),
            };
            save(t, &identity.id, app, &observation)
        })
    }

    fn invalidate(&self, id: &str, agent: Option<&AgentRef>) -> Vec<Arc<dyn AccessClient>> {
        let mut clients: IndexMap<usize, Arc<dyn AccessClient>> = IndexMap::new();
        {
            let inner = self.lock();
            for (key, state) in &inner.clients {
                for selection in state.handles.values() {
                    if selection.identity.id == id && agent.map_or(true, |a| state.agent.id == a.id)
                    {
                        selection.lifetime.abort(revoked_error());
                        clients.insert(*key, Arc::clone(&state.client));
                    }
                }
            }
            for operation in inner.active.values() {
                let identity = operation.identity.lock().expect("identity lock").clone();
                if identity.id == id && agent.map_or(true, |a| operation.agent.id == a.id) {
                    operation.controller.abort(denied(&identity.name));
                    clients.insert(client_key(&operation.client), Arc::clone(&operation.client));
                }
            }
        }
        for client in clients.values() {
            client.invalidate();
        }
        clients.into_values().collect()
    }
}

/// The scoped tool operation of `index.ts` (`tool.execute`, :398-:453, and `callNative`'s
/// `getApp` tail, :368): `getApp` obtains consent through [`ApplicationAccess::select`]
/// and launches through [`ApplicationAccess::run`]; every request naming an `appHandle`
/// dispatches inside [`ApplicationAccess::run`] (with the system-input route's `prepare`
/// outside the lease); other requests dispatch directly.
///
/// `native(method, params, signal)` is the Host's `callNative` without the `getApp` tail:
/// it sends one request on this Agent's client (with the execution's `callId`) and
/// returns the post-processed result (screenshots, discovery rows, capabilities and
/// observations). `request` is the parsed `{method, params}`.
///
/// # Errors
/// Consent and lease failures, the abort reason, `ZodError` for a malformed `getApp`
/// or `launchApp` reply, `NATIVE_PROTOCOL` when a launch changes the handle, or `native`'s error.
pub fn execute_operation(
    access: &ApplicationAccess,
    agent: &AgentRef,
    client: &Arc<dyn AccessClient>,
    request: &Value,
    signal: &AbortSignal,
    native: &mut dyn FnMut(&str, &Map<String, Value>, &AbortSignal) -> Result<Value, NativeError>,
    prepare: Option<&mut dyn FnMut(&AbortSignal) -> Result<(), NativeError>>,
) -> Result<Value, NativeError> {
    // index.ts:409: a cancelled execution never reaches native dispatch.
    signal.throw_if_aborted()?;
    let method = request["method"].as_str().unwrap_or_default();
    let empty = Map::new();
    let params = request["params"].as_object().unwrap_or(&empty);
    let mut dispatch = |signal: &AbortSignal| -> Result<Value, NativeError> {
        let result = if method == "getApp" {
            select_application(access, agent, client, params, signal, &mut *native)?
        } else {
            native(method, params, signal)?
        };
        signal.throw_if_aborted()?;
        Ok(result)
    };
    match params.get("appHandle") {
        Some(handle) => {
            let handle = handle.as_str().unwrap_or_default().to_owned();
            access.run(client, &handle, signal, dispatch, prepare)
        }
        None => dispatch(signal),
    }
}

/// `callNative`'s `getApp` tail: consent for the returned handle, then `launchApp` under
/// the application lease when the application is not running.
fn select_application(
    access: &ApplicationAccess,
    agent: &AgentRef,
    client: &Arc<dyn AccessClient>,
    params: &Map<String, Value>,
    signal: &AbortSignal,
    native: &mut dyn FnMut(&str, &Map<String, Value>, &AbortSignal) -> Result<Value, NativeError>,
) -> Result<Value, NativeError> {
    let result = native("getApp", params, signal)?;
    let app = super::protocol::app_result;
    let prepared = app().parse(&result).map_err(|issues| zod_error(&issues))?;
    let consent = z::object(vec![
        ("authorization", authorization_schema()),
        (
            "applicationIcon",
            z::optional(super::protocol::application_icon()),
        ),
    ])
    .parse(&result)
    .map_err(|issues| zod_error(&issues))?;
    let authorization = AuthorizationResult::parse(&consent["authorization"])?;
    let handle = prepared["appHandle"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    access.select(
        agent,
        client,
        &handle,
        &authorization,
        signal,
        consent.get("applicationIcon").and_then(Value::as_str),
    )?;
    signal.throw_if_aborted()?;
    let selected = if prepared["running"] == true {
        prepared.clone()
    } else {
        let mut launch = Map::new();
        launch.insert("appHandle".into(), handle.clone().into());
        let launched = access.run(
            client,
            &handle,
            signal,
            |signal| native("launchApp", &launch, signal),
            None,
        )?;
        app()
            .parse(&launched)
            .map_err(|issues| zod_error(&issues))?
    };
    if selected["appHandle"] != prepared["appHandle"] {
        return Err(NativeError::new(
            "NATIVE_PROTOCOL",
            "Launched application has another handle",
        ));
    }
    Ok(selected)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::Duration;

    use super::super::permission_store::{
        import_legacy, PermissionStorage, ProfileLocks, ProfileStore,
    };
    use super::*;

    struct Client {
        disposed: AtomicBool,
    }
    impl AccessClient for Client {
        fn disposed(&self) -> bool {
            self.disposed.load(Ordering::SeqCst)
        }
        fn invalidate(&self) {
            self.disposed.store(true, Ordering::SeqCst);
        }
        fn dispose(&self) -> Result<(), NativeError> {
            self.invalidate();
            Ok(())
        }
    }
    fn client() -> Arc<dyn AccessClient> {
        Arc::new(Client {
            disposed: AtomicBool::new(false),
        })
    }

    type Reply = Box<dyn Fn() -> Result<Vec<Answer>, QuestionFailure> + Send + Sync>;
    struct Questions {
        asked: AtomicUsize,
        replies: Mutex<Vec<Reply>>,
        choice: Mutex<String>,
    }
    impl AccessQuestions for Questions {
        fn ask(
            &self,
            _: &AgentRef,
            _: &AbortSignal,
            question: &ApplicationQuestion,
        ) -> Result<Vec<Answer>, QuestionFailure> {
            assert_eq!(question.id, QUESTION_ID);
            self.asked.fetch_add(1, Ordering::SeqCst);
            let reply = {
                let mut replies = self.replies.lock().unwrap();
                (!replies.is_empty()).then(|| replies.remove(0))
            };
            match reply {
                Some(reply) => reply(),
                None => Ok(vec![Answer {
                    id: QUESTION_ID.into(),
                    selected: vec![self.choice.lock().unwrap().clone()],
                    custom: None,
                }]),
            }
        }
    }

    struct Fixture {
        store: Arc<CuaPermissionStore>,
        questions: Arc<Questions>,
        access: ApplicationAccess,
        client: Arc<dyn AccessClient>,
        agent: AgentRef,
    }

    fn setup(choice: &str, writable: bool, initial: &[ApplicationGrant]) -> Fixture {
        let store = Arc::new(CuaPermissionStore::memory(initial));
        store.set_persistent_for_test(Some(writable));
        let questions = Arc::new(Questions {
            asked: AtomicUsize::new(0),
            replies: Mutex::new(Vec::new()),
            choice: Mutex::new(choice.into()),
        });
        let access = ApplicationAccess::new(
            Arc::clone(&store),
            Some(Arc::clone(&questions) as Arc<dyn AccessQuestions>),
        );
        Fixture {
            store,
            questions,
            access,
            client: client(),
            agent: AgentRef {
                id: "cua-access-test".into(),
                instance: 1,
            },
        }
    }

    fn identity() -> AuthorizationResult {
        AuthorizationResult::parse(&json!({"id": "a".repeat(64), "name": "Test application",
            "executablePath": "/Applications/Fixture.app/Contents/MacOS/Fixture", "persistable": true}))
        .unwrap()
    }

    const HANDLE: &str = "fixture-app";

    impl Fixture {
        fn select(&self, client: &Arc<dyn AccessClient>, handle: &str) -> Result<(), NativeError> {
            self.access.select(
                &self.agent,
                client,
                handle,
                &identity(),
                &AbortSignal::never(),
                None,
            )
        }
        fn run(&self, client: &Arc<dyn AccessClient>, value: &str) -> Result<String, NativeError> {
            let value = value.to_owned();
            self.access
                .run(client, HANDLE, &AbortSignal::never(), |_| Ok(value), None)
        }
        fn grants(&self) -> Vec<ApplicationGrant> {
            self.store
                .with_state(&AbortSignal::never(), |t| {
                    Ok(applications_of(t.state())
                        .values()
                        .filter_map(|app| app.get("always").map(grant_of_value))
                        .collect())
                })
                .unwrap()
        }
        /// The fixture's external writer: replaces the saved grant list.
        fn save(&self, grants: &[ApplicationGrant]) {
            self.store
                .with_state(&AbortSignal::never(), |t| {
                    let mut applications = applications_of(t.state());
                    for app in applications.values_mut() {
                        if app.get("always").is_some() {
                            app.as_object_mut().unwrap().shift_remove("always");
                            app["revoked"] = (number(&app["revoked"]) + 1).into();
                        }
                    }
                    for grant in grants {
                        let entry = applications.entry(grant.id.clone()).or_insert_with(empty);
                        entry["always"] = grant_json(grant);
                    }
                    let mut state = t.state().clone();
                    state["applications"] = Value::Object(applications.into_iter().collect());
                    t.save(state)
                })
                .unwrap();
        }
    }

    fn code<T: std::fmt::Debug>(result: Result<T, NativeError>) -> String {
        result.unwrap_err().code
    }

    // application-access.spec.ts:170
    #[test]
    fn refuses_raw_handle_dispatch_until_consent() {
        let f = setup(ALLOW_SESSION, true, &[]);
        let called = AtomicBool::new(false);
        let result = f.access.run(
            &f.client,
            HANDLE,
            &AbortSignal::never(),
            |_| {
                called.store(true, Ordering::SeqCst);
                Ok(())
            },
            None,
        );
        assert_eq!(code(result), "APP_ACCESS_REQUIRED");
        assert!(!called.load(Ordering::SeqCst));
    }

    // :316 and :324
    #[test]
    fn a_denial_or_cancellation_is_asked_once_for_the_task() {
        let f = setup(DENY, true, &[]);
        assert_eq!(code(f.select(&f.client, HANDLE)), "APP_ACCESS_DENIED");
        assert_eq!(code(f.select(&f.client, HANDLE)), "APP_ACCESS_DENIED");
        assert_eq!(f.questions.asked.load(Ordering::SeqCst), 1);
        assert!(f.grants().is_empty());

        let f = setup(ALLOW_SESSION, true, &[]);
        f.questions
            .replies
            .lock()
            .unwrap()
            .push(Box::new(|| Err(QuestionFailure::Cancelled)));
        assert_eq!(code(f.select(&f.client, HANDLE)), "APP_ACCESS_DENIED");
        assert_eq!(code(f.select(&client(), HANDLE)), "APP_ACCESS_DENIED");
        assert_eq!(f.questions.asked.load(Ordering::SeqCst), 1);
        let state = f.access.status().unwrap();
        assert_eq!(state.blocked_apps.len(), 1);
        f.access.retry_approval(&"a".repeat(64)).unwrap();
        f.select(&client(), HANDLE).unwrap();
        assert_eq!(f.questions.asked.load(Ordering::SeqCst), 2);
    }

    // :332, :438 and :491: an unavailable answerer never grants access.
    #[test]
    fn a_missing_or_failing_answerer_refuses() {
        let f = setup(ALWAYS_ALLOW, false, &[]);
        f.access.set_questions(None);
        let error = f.select(&f.client, HANDLE).unwrap_err();
        assert_eq!(error.code, "APP_APPROVAL_UNAVAILABLE");
        assert_eq!(
            error.message,
            "APP_APPROVAL_UNAVAILABLE: No human answerer is available for application access"
        );
        f.access
            .set_questions(Some(Arc::clone(&f.questions) as Arc<dyn AccessQuestions>));
        // Not persistable here, so `Always allow` is a forged answer.
        assert_eq!(code(f.select(&f.client, HANDLE)), "APP_ACCESS_DENIED");
        assert!(f.grants().is_empty());

        let f = setup(ALLOW_SESSION, true, &[]);
        f.questions.replies.lock().unwrap().push(Box::new(|| {
            Err(QuestionFailure::Other(NativeError::new(
                "NO_PROVIDER",
                "no answerer",
            )))
        }));
        f.questions
            .replies
            .lock()
            .unwrap()
            .push(Box::new(|| Err(QuestionFailure::Delegated)));
        assert_eq!(
            f.select(&f.client, HANDLE).unwrap_err().message,
            "NO_PROVIDER: no answerer"
        );
        let delegated = f.select(&f.client, HANDLE).unwrap_err();
        assert_eq!(delegated.code, "APP_APPROVAL_UNAVAILABLE");
        assert!(delegated.message.contains("delegated tasks"));
        assert!(f.grants().is_empty());
    }

    // :341
    #[test]
    fn refuses_a_forged_always_allow_for_a_nonpersistable_application() {
        let f = setup(ALWAYS_ALLOW, true, &[]);
        let mut nonpersistable = identity();
        nonpersistable.persistable = false;
        let error = f.access.select(
            &f.agent,
            &f.client,
            HANDLE,
            &nonpersistable,
            &AbortSignal::never(),
            None,
        );
        assert_eq!(code(error), "APP_ACCESS_DENIED");
        assert!(f.grants().is_empty());
    }

    // :177 and :270: saved and session consent are reused without asking again.
    #[test]
    fn reuses_saved_and_session_decisions() {
        let f = setup(ALWAYS_ALLOW, true, &[]);
        f.select(&f.client, HANDLE).unwrap();
        let other = AgentRef {
            id: "cua-second-version".into(),
            instance: 2,
        };
        let second = client();
        f.access
            .select(
                &other,
                &second,
                "other",
                &identity(),
                &AbortSignal::never(),
                None,
            )
            .unwrap();
        assert_eq!(f.questions.asked.load(Ordering::SeqCst), 1);
        assert_eq!(f.grants().len(), 1);
        assert_eq!(f.run(&f.client, "first").unwrap(), "first");

        let f = setup(ALLOW_SESSION, true, &[]);
        f.select(&f.client, HANDLE).unwrap();
        let replacement = client();
        f.select(&replacement, HANDLE).unwrap();
        assert_eq!(f.questions.asked.load(Ordering::SeqCst), 1);
        assert!(f.grants().is_empty(), "session consent is not global");
        assert_eq!(f.run(&replacement, "ok").unwrap(), "ok");
        // The same agent moved to a new helper; the old handles were released.
        assert_eq!(code(f.run(&f.client, "old")), "APP_ACCESS_REQUIRED");
    }

    // :456
    #[test]
    fn enforces_a_removed_saved_grant_from_fresh_storage_before_dispatch() {
        let f = setup(ALWAYS_ALLOW, true, &[]);
        f.select(&f.client, HANDLE).unwrap();
        f.save(&[]);
        let called = AtomicBool::new(false);
        let result = f.access.run(
            &f.client,
            HANDLE,
            &AbortSignal::never(),
            |_| {
                called.store(true, Ordering::SeqCst);
                Ok(())
            },
            None,
        );
        assert_eq!(code(result), "APP_ACCESS_REVOKED");
        assert!(!called.load(Ordering::SeqCst));
        assert!(f.client.disposed());
    }

    // Codex blocker: dispatch rechecks the handle under the application lease after
    // preparation, which runs outside the lease.
    #[test]
    fn dispatch_rechecks_access_after_preparation() {
        let f = setup(ALWAYS_ALLOW, true, &[]);
        f.select(&f.client, HANDLE).unwrap();
        let called = AtomicBool::new(false);
        let mut prepare = |_: &AbortSignal| {
            f.save(&[]);
            Ok(())
        };
        let result = f.access.run(
            &f.client,
            HANDLE,
            &AbortSignal::never(),
            |_| {
                called.store(true, Ordering::SeqCst);
                Ok(())
            },
            Some(&mut prepare),
        );
        assert_eq!(code(result), "APP_ACCESS_REVOKED");
        assert!(!called.load(Ordering::SeqCst));
    }

    // :466
    #[test]
    fn cancels_native_work_when_saved_consent_is_revoked() {
        let f = Arc::new(setup(ALWAYS_ALLOW, true, &[]));
        f.select(&f.client, HANDLE).unwrap();
        let (entered, started) = std::sync::mpsc::channel();
        let running = Arc::clone(&f);
        let pending = std::thread::spawn(move || {
            running.access.run(
                &running.client,
                HANDLE,
                &AbortSignal::never(),
                |signal| {
                    entered.send(()).unwrap();
                    assert!(signal.wait(Duration::from_secs(10)));
                    Err::<(), _>(NativeError::new("Error", "native cancelled"))
                },
                None,
            )
        });
        started.recv_timeout(Duration::from_secs(10)).unwrap();
        f.access.revoke(&"a".repeat(64)).unwrap();
        assert_eq!(code(pending.join().unwrap()), "APP_ACCESS_DENIED");
        assert!(f.client.disposed());
        assert_eq!(code(f.run(&f.client, "again")), "APP_ACCESS_REVOKED");
        f.save(&[identity().grant()]);
        let replacement = client();
        f.select(&replacement, HANDLE).unwrap();
        assert_eq!(code(f.run(&f.client, "old")), "APP_ACCESS_REQUIRED");
        assert_eq!(f.run(&replacement, "fresh").unwrap(), "fresh");
        f.access.forget(&f.agent);
        assert_eq!(code(f.run(&replacement, "gone")), "APP_ACCESS_REQUIRED");
    }

    // :156
    #[test]
    fn queues_concurrent_selections_sharing_an_attribute_behind_one_approval() {
        let f = Arc::new(setup(ALWAYS_ALLOW, true, &[]));
        let (asked, waiting) = std::sync::mpsc::channel::<()>();
        let (answer, answered) = std::sync::mpsc::channel::<()>();
        let asked = Mutex::new(asked);
        let answered = Mutex::new(answered);
        f.questions.replies.lock().unwrap().push(Box::new(move || {
            asked.lock().unwrap().send(()).unwrap();
            answered
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10))
                .unwrap();
            Ok(vec![Answer {
                id: QUESTION_ID.into(),
                selected: vec![ALWAYS_ALLOW.into()],
                custom: None,
            }])
        }));
        let alias = |letter: &str| {
            let mut alias = identity();
            alias.id = letter.repeat(64);
            alias.attributes = Some(
                [("windows.aumid".to_owned(), vec!["A".to_owned()])]
                    .into_iter()
                    .collect(),
            );
            alias
        };
        let first = {
            let (f, alias) = (Arc::clone(&f), alias("a"));
            std::thread::spawn(move || {
                f.access.select(
                    &f.agent,
                    &f.client,
                    HANDLE,
                    &alias,
                    &AbortSignal::never(),
                    None,
                )
            })
        };
        waiting.recv_timeout(Duration::from_secs(10)).unwrap();
        let second = {
            let (f, alias) = (Arc::clone(&f), alias("b"));
            std::thread::spawn(move || {
                f.access.select(
                    &f.agent,
                    &f.client,
                    "second",
                    &alias,
                    &AbortSignal::never(),
                    None,
                )
            })
        };
        std::thread::sleep(Duration::from_millis(30));
        answer.send(()).unwrap();
        first.join().unwrap().unwrap();
        second.join().unwrap().unwrap();
        assert_eq!(f.questions.asked.load(Ordering::SeqCst), 1);
    }

    #[derive(Default)]
    struct Locks {
        held: Mutex<HashSet<PathBuf>>,
        changed: Condvar,
        taken: Mutex<Vec<String>>,
    }
    struct Guard(Arc<Locks>, PathBuf);
    impl Drop for Guard {
        fn drop(&mut self) {
            self.0.held.lock().unwrap().remove(&self.1);
            self.0.changed.notify_all();
        }
    }
    struct SharedLocks(Arc<Locks>);
    impl ProfileLocks for SharedLocks {
        fn lock(
            &self,
            path: &Path,
            _: &AbortSignal,
            _: Duration,
        ) -> Result<Box<dyn Send>, NativeError> {
            let mut held = self.0.held.lock().unwrap();
            while held.contains(path) {
                held = self.0.changed.wait(held).unwrap();
            }
            held.insert(path.to_owned());
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            self.0.taken.lock().unwrap().push(name);
            Ok(Box::new(Guard(Arc::clone(&self.0), path.to_owned())))
        }
    }
    #[derive(Default)]
    struct Domain(Mutex<HashMap<String, Value>>);
    impl PermissionStorage for Domain {
        fn read(&self, domain: &str) -> Result<Option<Value>, NativeError> {
            Ok(self.0.lock().unwrap().get(domain).cloned())
        }
        fn write(&self, domain: &str, value: &Value) -> Result<(), NativeError> {
            self.0.lock().unwrap().insert(domain.into(), value.clone());
            Ok(())
        }
    }

    // permission-store.ts: a configured profile without storage is an error; with
    // storage, decisions persist and dispatch runs under the application lease.
    #[test]
    fn profile_store_requires_storage_and_leases_dispatch() {
        let dir = tempfile::tempdir().unwrap();
        let locks = Arc::new(Locks::default());
        let profile = ProfileStore {
            directory: dir.path().to_owned(),
            locks: Arc::new(SharedLocks(Arc::clone(&locks))),
        };
        let store = Arc::new(CuaPermissionStore::new(
            Some(profile),
            None,
            &[],
            Duration::from_secs(1),
        ));
        assert!(!store.persistent());
        let questions = Arc::new(Questions {
            asked: AtomicUsize::new(0),
            replies: Mutex::new(Vec::new()),
            choice: Mutex::new(ALWAYS_ALLOW.into()),
        });
        let access = ApplicationAccess::new(Arc::clone(&store), Some(questions));
        let agent = AgentRef {
            id: "session".into(),
            instance: 1,
        };
        let helper = client();
        let error = access
            .select(
                &agent,
                &helper,
                HANDLE,
                &identity(),
                &AbortSignal::never(),
                None,
            )
            .unwrap_err();
        assert_eq!(
            error.message,
            "Profile application permissions require storageDomain"
        );

        let domain = Arc::new(Domain::default());
        store.set_storage(Some(Arc::clone(&domain) as Arc<dyn PermissionStorage>));
        assert!(store.persistent());
        access
            .select(
                &agent,
                &helper,
                HANDLE,
                &identity(),
                &AbortSignal::never(),
                None,
            )
            .unwrap();
        let stored = domain.0.lock().unwrap().values().next().cloned().unwrap();
        assert_eq!(stored["migrated"], true);
        assert_eq!(
            stored["applications"]["a".repeat(64)]["always"]["name"],
            "Test application"
        );
        locks.taken.lock().unwrap().clear();
        let leased = access
            .run(
                &helper,
                HANDLE,
                &AbortSignal::never(),
                |_| Ok(locks.held.lock().unwrap().len()),
                None,
            )
            .unwrap();
        assert_eq!(leased, 1, "the application lease is held during dispatch");
        assert_eq!(
            *locks.taken.lock().unwrap(),
            [
                format!("cua-application-{}", "a".repeat(64)),
                "cua-permissions".into()
            ]
        );
        let _ = import_legacy(&[]);
    }

    // index.ts:368/453: getApp selects (asking once), launches under the lease, and handle
    // requests dispatch through `run`; a denied application never reaches native dispatch.
    #[test]
    fn operations_route_through_select_and_run() {
        let f = setup(ALLOW_SESSION, true, &[]);
        let calls = Mutex::new(Vec::<String>::new());
        let mut native = |method: &str, params: &Map<String, Value>, _: &AbortSignal| {
            calls.lock().unwrap().push(method.to_owned());
            Ok(match method {
                "getApp" => {
                    json!({"appHandle": HANDLE, "name": "Test application", "running": false,
                    "authorization": {"id": "a".repeat(64), "name": "Test application", "persistable": true}})
                }
                "launchApp" => {
                    json!({"appHandle": params["appHandle"], "name": "Test application", "running": true})
                }
                _ => json!({"ok": method}),
            })
        };
        let never = AbortSignal::never();
        let run = |request: Value,
                   native: &mut dyn FnMut(
            &str,
            &Map<String, Value>,
            &AbortSignal,
        ) -> Result<Value, NativeError>| {
            execute_operation(
                &f.access, &f.agent, &f.client, &request, &never, native, None,
            )
        };
        let unselected = run(
            json!({"method": "getState", "params": {"appHandle": HANDLE}}),
            &mut native,
        );
        assert_eq!(unselected.unwrap_err().code, "APP_ACCESS_REQUIRED");
        let selected = run(
            json!({"method": "getApp", "params": {"selector": "Test application"}}),
            &mut native,
        )
        .unwrap();
        assert_eq!(
            selected,
            json!({"appHandle": HANDLE, "name": "Test application", "running": true})
        );
        assert_eq!(f.questions.asked.load(Ordering::SeqCst), 1);
        assert_eq!(
            run(
                json!({"method": "getState", "params": {"appHandle": HANDLE}}),
                &mut native
            )
            .unwrap(),
            json!({"ok": "getState"})
        );
        assert_eq!(
            run(json!({"method": "listApps", "params": {}}), &mut native).unwrap(),
            json!({"ok": "listApps"})
        );
        assert_eq!(
            *calls.lock().unwrap(),
            ["getApp", "launchApp", "getState", "listApps"]
        );

        let denied = setup(DENY, true, &[]);
        let mut refused = |method: &str, _: &Map<String, Value>, _: &AbortSignal| {
            assert_eq!(method, "getApp", "a denied application never launches");
            Ok(
                json!({"appHandle": HANDLE, "name": "Test application", "running": false,
                "authorization": {"id": "a".repeat(64), "name": "Test application", "persistable": true}}),
            )
        };
        let error = execute_operation(
            &denied.access,
            &denied.agent,
            &denied.client,
            &json!({"method": "getApp", "params": {"selector": "Test application"}}),
            &never,
            &mut refused,
            None,
        )
        .unwrap_err();
        assert_eq!(error.code, "APP_ACCESS_DENIED");

        // index.ts:409: an aborted execution never reaches native dispatch.
        let aborted = AbortController::new();
        aborted.abort(abort_error());
        let mut untouched =
            |_: &str, _: &Map<String, Value>, _: &AbortSignal| -> Result<Value, NativeError> {
                panic!("native dispatch after abort")
            };
        let error = execute_operation(
            &f.access,
            &f.agent,
            &f.client,
            &json!({"method": "listApps", "params": {}}),
            &aborted.signal(),
            &mut untouched,
            None,
        )
        .unwrap_err();
        assert_eq!(error.code, "AbortError");
    }

    #[test]
    fn generations_compare_by_numeric_value() {
        assert_eq!(number(&json!(2.0)), 2);
        assert_eq!(number(&serde_json::from_str::<Value>("2e0").unwrap()), 2);
        assert_eq!(number(&json!(7)), 7);
    }
}
