//! `src/access.ts`: browser controls for the provider's application decisions
//! and native permission work. The `cuaAccess` remote service registration
//! (cordis/typert) and the PTC configuration methods (`ptcRuntime`,
//! `configEditor`) are host glue; this module keeps the permission parsing,
//! icon-path collection and the serialized native control that reopens a
//! disposed helper.

use std::sync::{Arc, Mutex};

use indexmap::IndexSet;
use serde_json::{json, Map, Value};

use super::abort::{abort_error, AbortController, AbortSignal};
use super::application_access::{ApplicationAccess, ApplicationState};
use super::native_error::NativeError;
use super::protocol::application_icon;
use super::schema::{issues_json, z, NumCheck, Schema};

/// `systemPermissions`: platform-tagged access observations.
pub fn system_permissions_schema() -> Schema {
    let process = || {
        vec![
            ("path", z::optional(z::string())),
            ("name", z::optional(z::string())),
        ]
    };
    let mut mac_process = process();
    mac_process.push(("pid", z::num(vec![NumCheck::Int, NumCheck::Gt(0.0, false)])));
    z::discriminated(
        "platform",
        vec![
            z::object(vec![
                ("platform", z::literal(json!("darwin"))),
                ("accessibility", z::boolean()),
                ("screenRecording", z::boolean()),
                ("helper", z::object(mac_process.clone())),
                ("parent", z::object(mac_process)),
                (
                    "launchApplication",
                    z::optional(z::object(vec![
                        ("name", z::min1()),
                        ("path", z::min1()),
                        ("icon", z::optional(application_icon())),
                    ])),
                ),
            ]),
            z::object(vec![
                ("platform", z::literal(json!("windows"))),
                ("sessionLocked", z::nullable(z::boolean())),
                ("captureAvailable", z::boolean()),
                ("elevated", z::boolean()),
                ("helper", z::object(process())),
            ]),
        ],
    )
}

fn parse(schema: &Schema, value: &Value) -> Result<Value, NativeError> {
    schema.parse(value).map_err(|issues| NativeError {
        code: "ZodError".into(),
        message: serde_json::to_string_pretty(&issues_json(&issues)).unwrap_or_default(),
    })
}

/// `applicationIcons` targets: saved icon target, else executable path; deduplicated.
pub fn icon_paths(state: &ApplicationState) -> Vec<String> {
    let paths: IndexSet<String> = state
        .allowed_apps
        .iter()
        .chain(&state.blocked_apps)
        .filter_map(|app| {
            app.icon_path
                .clone()
                .or_else(|| app.executable_path.clone())
        })
        .collect();
    paths.into_iter().collect()
}

/// The helper connection behind the controls (`NativeClient`).
pub trait ControlClient: Send + Sync {
    fn disposed(&self) -> bool;
    /// # Errors
    /// Cleanup failures.
    fn dispose(&self) -> Result<(), NativeError>;
    /// # Errors
    /// Native failures.
    fn request(
        &self,
        method: &str,
        params: &Map<String, Value>,
        signal: &AbortSignal,
    ) -> Result<Value, NativeError>;
}

/// `installCuaAccess`'s `control`: requests run one at a time in call order; a disposed
/// helper is disposed and replaced before the next request; disposal refuses new work.
pub struct SerializedControl {
    create: Box<dyn Fn() -> Arc<dyn ControlClient> + Send + Sync>,
    client: Mutex<Option<Arc<dyn ControlClient>>>,
    lifetime: AbortController,
}

impl SerializedControl {
    pub fn new(create: Box<dyn Fn() -> Arc<dyn ControlClient> + Send + Sync>) -> Self {
        Self {
            create,
            client: Mutex::new(None),
            lifetime: AbortController::new(),
        }
    }

    /// One serialized native request.
    ///
    /// # Errors
    /// The disposal reason, helper cleanup failures, or the native failure.
    pub fn control(&self, method: &str, params: &Map<String, Value>) -> Result<Value, NativeError> {
        let signal = self.lifetime.signal();
        signal.throw_if_aborted()?;
        let mut client = self.client.lock().expect("control lock");
        signal.throw_if_aborted()?;
        if let Some(previous) = client.as_ref().filter(|c| c.disposed()).cloned() {
            *client = None;
            previous.dispose()?;
        }
        signal.throw_if_aborted()?;
        let current = Arc::clone(client.get_or_insert_with(|| (self.create)()));
        current.request(method, params, &signal)
    }

    /// The provider's disposal effect: abort, join the queue, dispose the helper.
    ///
    /// # Errors
    /// Helper cleanup failures.
    pub fn dispose(&self, policy: &ApplicationAccess) -> Result<(), NativeError> {
        self.lifetime.abort(abort_error());
        policy.dispose();
        let client = self.client.lock().expect("control lock").clone();
        client.map_or(Ok(()), |client| client.dispose())
    }
}

/// `CuaAccess` without its remote registration.
pub struct CuaAccess<'a> {
    pub policy: &'a ApplicationAccess,
    pub control: &'a SerializedControl,
    /// Provider-owned native parameters for the selected action and Client language.
    pub permission_parameters: &'a dyn Fn(&str, &str, &str) -> Map<String, Value>,
}

impl CuaAccess<'_> {
    /// # Errors
    /// Store failures.
    pub fn applications(&self) -> Result<ApplicationState, NativeError> {
        self.policy.status()
    }

    /// # Errors
    /// Native and validation failures.
    pub fn system_status(&self) -> Result<Value, NativeError> {
        parse(
            &system_permissions_schema(),
            &self.control.control("permissionStatus", &Map::new())?,
        )
    }

    /// # Errors
    /// Store, native and validation failures.
    pub fn application_icons(&self) -> Result<Value, NativeError> {
        let paths = icon_paths(&self.policy.status()?);
        if paths.is_empty() {
            return Ok(json!({}));
        }
        let mut params = Map::new();
        params.insert("paths".into(), json!(paths));
        parse(
            &z::record(z::string(), application_icon()),
            &self.control.control("applicationIcons", &params)?,
        )
    }

    /// # Errors
    /// Native and validation failures.
    pub fn request_permission(&self, permission: &str, locale: &str) -> Result<Value, NativeError> {
        let params = (self.permission_parameters)("requestPermission", permission, locale);
        parse(
            &system_permissions_schema(),
            &self.control.control("requestPermission", &params)?,
        )
    }

    /// # Errors
    /// Native and validation failures.
    pub fn open_settings(&self, permission: &str, locale: &str) -> Result<(), NativeError> {
        let params = (self.permission_parameters)("openPermissionSettings", permission, locale);
        parse(
            &z::object(vec![("opened", z::literal(json!(true)))]),
            &self.control.control("openPermissionSettings", &params)?,
        )
        .map(|_| ())
    }

    /// # Errors
    /// As [`ApplicationAccess::revoke`].
    pub fn revoke(&self, id: &str) -> Result<(), NativeError> {
        self.policy.revoke(id)
    }

    /// # Errors
    /// As [`ApplicationAccess::retry_approval`].
    pub fn retry_approval(&self, id: &str) -> Result<(), NativeError> {
        self.policy.retry_approval(id)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use super::super::application_identity::ApplicationGrant;
    use super::super::permission_store::CuaPermissionStore;
    use super::*;

    struct Native {
        disposed: AtomicBool,
        reply: Value,
    }
    impl ControlClient for Native {
        fn disposed(&self) -> bool {
            self.disposed.load(Ordering::SeqCst)
        }
        fn dispose(&self) -> Result<(), NativeError> {
            self.disposed.store(true, Ordering::SeqCst);
            Ok(())
        }
        fn request(
            &self,
            _: &str,
            _: &Map<String, Value>,
            _: &AbortSignal,
        ) -> Result<Value, NativeError> {
            Ok(self.reply.clone())
        }
    }

    // access.spec.ts: platform-tagged status, icon targets, reopening a disposed helper.
    #[test]
    fn parses_status_and_reopens_a_disposed_helper() {
        let created = Arc::new(AtomicUsize::new(0));
        let last: Arc<Mutex<Option<Arc<Native>>>> = Arc::default();
        let (count, keep) = (Arc::clone(&created), Arc::clone(&last));
        let control = SerializedControl::new(Box::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
            let native = Arc::new(Native {
                disposed: AtomicBool::new(false),
                reply: json!({"platform": "windows", "sessionLocked": null, "captureAvailable": true,
                    "elevated": false, "helper": {"path": "C:\\helper.exe"}}),
            });
            *keep.lock().unwrap() = Some(Arc::clone(&native));
            native
        }));
        let policy = ApplicationAccess::new(Arc::new(CuaPermissionStore::memory(&[])), None);
        let parameters = |_: &str, _: &str, _: &str| Map::new();
        let access = CuaAccess {
            policy: &policy,
            control: &control,
            permission_parameters: &parameters,
        };
        assert_eq!(access.system_status().unwrap()["platform"], "windows");
        last.lock().unwrap().as_ref().unwrap().dispose().unwrap();
        access.system_status().unwrap();
        assert_eq!(created.load(Ordering::SeqCst), 2);
        assert!(access.open_settings("accessibility", "en").is_err());
        assert_eq!(access.application_icons().unwrap(), json!({}));

        let bad = json!({"platform": "darwin", "accessibility": true, "screenRecording": false,
            "helper": {"pid": 0}, "parent": {"pid": 8}});
        assert!(system_permissions_schema().parse(&bad).is_err());

        let grant = |icon: Option<&str>, path: &str| ApplicationGrant {
            id: "a".repeat(64),
            name: "A".into(),
            executable_path: Some(path.into()),
            icon_path: icon.map(str::to_owned),
        };
        let state = ApplicationState {
            allowed_apps: vec![grant(Some("/icon"), "/a"), grant(None, "/b")],
            blocked_apps: vec![grant(None, "/b")],
            persistent_available: false,
        };
        assert_eq!(icon_paths(&state), ["/icon", "/b"]);
        control.dispose(&policy).unwrap();
        assert_eq!(
            control
                .control("permissionStatus", &Map::new())
                .unwrap_err()
                .code,
            "AbortError"
        );
    }
}
