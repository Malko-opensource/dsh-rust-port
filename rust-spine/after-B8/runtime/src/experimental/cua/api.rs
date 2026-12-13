//! `src/api.ts` and `src/bridge.ts`: the object facade over a caller-owned
//! operation dispatcher. Requests are validated with `Request` before
//! dispatch (failures read `<method> <field>: <message>`, see
//! [`request_issue_message`]); results are validated with the result schemas.
//! The facade keeps one current accessibility snapshot per application handle,
//! shared by every app and window object of that handle.
//!
//! The original's objects are closures over shared state; here [`CuaApi`]
//! owns the state and app/window objects are plain values passed back to it.
//! Dispatch is synchronous: the caller's binding blocks until the native
//! result (the evaluator-side `await`).

use std::collections::HashMap;

use serde_json::{json, Map, Value};

use super::protocol::{
    action_names_result, action_result, action_schema_result, app_result, apps_result,
    capabilities_result, hover_result, mouse_move_target_keys, native_apps_result, request,
    show_result, state_result, windows_result,
};
use super::schema::{Issue, IssueKind, PathKey, Schema};

/// A facade failure: the original's thrown `Error`, a result `ZodError`, or the dispatcher's own rejection.
#[derive(Clone, Debug, PartialEq)]
pub enum ApiError<E> {
    /// `new Error(message)` raised by the facade before or after dispatch.
    Facade(String),
    /// A result failed its schema (`Schema.parse` throws a `ZodError`).
    Result(Vec<Issue>),
    /// The dispatcher's rejection, propagated unchanged.
    Dispatch(E),
}

/// `requestIssueMessage`: issues below `params`, one form per union branch with the fewest issues.
pub fn request_issue_message(issues: &[Issue], parent: &[PathKey]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for issue in issues {
        let mut path = parent.to_vec();
        path.extend(issue.path.iter().cloned());
        let text = if let IssueKind::InvalidUnion { errors, .. } = &issue.kind {
            let fewest = errors.iter().map(Vec::len).min();
            let mut forms: Vec<String> = Vec::new();
            for branch in errors.iter().filter(|b| Some(b.len()) == fewest) {
                let form = request_issue_message(branch, &path);
                if !forms.contains(&form) {
                    forms.push(form);
                }
            }
            forms.join(" or ")
        } else {
            let fields: Vec<String> = path.iter().skip(1).map(PathKey::text).collect();
            if let IssueKind::UnrecognizedKeys { keys } = &issue.kind {
                format!(
                    "{}: not accepted for these arguments",
                    keys.iter()
                        .map(|key| {
                            let mut full = fields.clone();
                            full.push(key.clone());
                            full.join(".")
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            } else {
                format!("{}: {}", fields.join("."), issue.message())
            }
        };
        if !parts.contains(&text) {
            parts.push(text);
        }
    }
    parts.join("; ")
}

/// Capabilities as the facade reads them.
#[derive(Clone, Debug, PartialEq)]
pub struct Capabilities {
    pub raw: Value,
    pub app_level_accessibility: bool,
    pub system_input: bool,
    pub keyboard: Vec<String>,
}

impl Capabilities {
    fn from_value(raw: Value) -> Self {
        Self {
            app_level_accessibility: raw["appLevelAccessibility"] == true,
            system_input: raw["systemInput"] == true,
            keyboard: raw["keyboard"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
            raw,
        }
    }
}

/// An application object (`CuaApp`).
#[derive(Clone, Debug, PartialEq)]
pub struct CuaApp {
    pub app_handle: String,
    pub capabilities: Capabilities,
}

/// A window object (`CuaWindow`).
#[derive(Clone, Debug, PartialEq)]
pub struct CuaWindow {
    pub app_handle: String,
    pub window_id: String,
    pub capabilities: Capabilities,
}

/// The target an operation scopes to.
#[derive(Clone, Copy, Debug)]
pub enum Surface<'a> {
    App(&'a CuaApp),
    Window(&'a CuaWindow),
}

impl Surface<'_> {
    fn app_handle(&self) -> &str {
        match self {
            Surface::App(app) => &app.app_handle,
            Surface::Window(window) => &window.app_handle,
        }
    }
    fn window_id(&self) -> Option<&str> {
        match self {
            Surface::App(_) => None,
            Surface::Window(window) => Some(&window.window_id),
        }
    }
    fn capabilities(&self) -> &Capabilities {
        match self {
            Surface::App(app) => &app.capabilities,
            Surface::Window(window) => &window.capabilities,
        }
    }
    /// `paramsFor`: appends the target identity after the call's own parameters.
    fn scope(&self, mut params: Map<String, Value>) -> Map<String, Value> {
        params.insert("appHandle".into(), self.app_handle().into());
        if let Some(window_id) = self.window_id() {
            params.insert("windowId".into(), window_id.into());
        }
        params
    }
    fn require_accessibility<E>(&self) -> Result<(), ApiError<E>> {
        match self {
            Surface::App(app) if !app.capabilities.app_level_accessibility => Err(ApiError::Facade(
                "Application-level accessibility is not supported on current platform; observe a window instead.".into(),
            )),
            _ => Ok(()),
        }
    }
    fn require_keyboard<E>(&self) -> Result<(), ApiError<E>> {
        let (scope, message) = match self {
            Surface::App(_) => (
                "app",
                "App-scoped keyboard input is not supported on current platform.",
            ),
            Surface::Window(_) => (
                "window",
                "Window-scoped keyboard input is not supported on current platform.",
            ),
        };
        if self.capabilities().keyboard.iter().any(|k| k == scope) {
            Ok(())
        } else {
            Err(ApiError::Facade(message.into()))
        }
    }
}

/// `getAccessibilityTree` options.
#[derive(Clone, Debug, Default)]
pub struct TreeOptions {
    pub include_menus: Option<bool>,
    pub details: Option<bool>,
    pub show_diff: Option<bool>,
    pub max_elements: Option<f64>,
    pub max_depth: Option<f64>,
}

/// A pointer target: an element id or `[x, y]`.
#[derive(Clone, Debug)]
pub enum Target {
    Element(String),
    Point(f64, f64),
}

/// Pointer options shared by `click`, `drag` and `mouseMove`.
#[derive(Clone, Debug, Default)]
pub struct PointerOptions {
    pub relative: Option<bool>,
    pub mouse_button: Option<String>,
    pub click_count: Option<f64>,
    pub modifiers: Option<Vec<String>>,
    pub hold_ms: Option<f64>,
    pub use_system_input: Option<bool>,
    /// Provider options forwarded unvalidated (the facade owns target and coordinate keys).
    pub extra: Map<String, Value>,
}

/// `scroll` options.
#[derive(Clone, Debug)]
pub struct ScrollOptions {
    pub x: f64,
    pub y: f64,
    pub delta_lines_x: f64,
    pub delta_lines_y: f64,
    pub relative: Option<bool>,
}

fn number(value: f64) -> Value {
    super::coordinates::js_number(value)
}

fn object(pairs: Vec<(&str, Option<Value>)>) -> Map<String, Value> {
    pairs
        .into_iter()
        .filter_map(|(k, v)| v.map(|v| (k.to_owned(), v)))
        .collect()
}

fn parse<E>(schema: &Schema, value: &Value) -> Result<Value, ApiError<E>> {
    schema.parse(value).map_err(ApiError::Result)
}

/// The facade (`createCuaApi`).
pub struct CuaApi<E> {
    dispatch: Box<dyn FnMut(Value) -> Result<Value, E>>,
    capabilities: Option<Capabilities>,
    observed: HashMap<String, (String, Option<String>)>,
}

impl<E> CuaApi<E> {
    /// `createCuaApi(dispatch)`; `connectCua(getTool)` is the same with a dispatcher that
    /// resolves the current binding on every call.
    pub fn new(dispatch: impl FnMut(Value) -> Result<Value, E> + 'static) -> Self {
        Self {
            dispatch: Box::new(dispatch),
            capabilities: None,
            observed: HashMap::new(),
        }
    }

    /// `validatedCall`: admission with `Request`, then provider options merged into the parsed params.
    fn call(
        &mut self,
        method: &str,
        params: Map<String, Value>,
        options: Option<&Map<String, Value>>,
    ) -> Result<Value, ApiError<E>> {
        let mut request = request()
            .parse(&json!({"method": method, "params": params}))
            .map_err(|issues| {
                ApiError::Facade(format!("{method} {}", request_issue_message(&issues, &[])))
            })?;
        if let Some(options) = options {
            let owned = mouse_move_target_keys();
            let target = request["params"].as_object_mut().expect("params object");
            for (key, value) in options {
                // Only `undefined` (an absent key) is dropped; explicit nulls reach the Host.
                if !owned.contains(&key.as_str()) {
                    target.insert(key.clone(), value.clone());
                }
            }
        }
        (self.dispatch)(request).map_err(ApiError::Dispatch)
    }

    pub fn get_capabilities(&mut self) -> Result<Value, ApiError<E>> {
        let raw = self.call("getCapabilities", Map::new(), None)?;
        let parsed = parse(&capabilities_result(), &raw)?;
        self.capabilities = Some(Capabilities::from_value(parsed.clone()));
        Ok(parsed)
    }

    pub fn list_apps(&mut self) -> Result<Vec<Value>, ApiError<E>> {
        let raw = self.call("listApps", Map::new(), None)?;
        let parsed = parse(&native_apps_result(), &raw)?;
        Ok(parsed
            .as_array()
            .expect("array")
            .iter()
            .map(|record| {
                let mut state = record.as_object().expect("record").clone();
                let id = state.remove("id");
                let name = state.remove("name").unwrap_or(Value::Null);
                let bundle_id = state.remove("bundleId");
                let selector =
                    id.unwrap_or_else(|| match bundle_id.as_ref().and_then(Value::as_str) {
                        Some(bundle) if !bundle.is_empty() => bundle.into(),
                        _ => match (&state.get("isRunning"), state.get("pid")) {
                            (Some(Value::Bool(true)), Some(pid)) => Value::String(match pid {
                                Value::Number(n) => {
                                    crate::scalar_ops::number_text(n.as_f64().unwrap_or(f64::NAN))
                                }
                                other => other.to_string(),
                            }),
                            _ => name.clone(),
                        },
                    });
                let mut out = Map::new();
                out.insert("id".into(), selector);
                out.insert("displayName".into(), name);
                out.extend(state);
                Value::Object(out)
            })
            .collect())
    }

    pub fn find_apps(&mut self, query: Option<&str>) -> Result<Value, ApiError<E>> {
        let raw = self.call(
            "findApps",
            object(vec![(
                "query",
                Some(query.map_or(Value::Null, Value::from)),
            )]),
            None,
        )?;
        parse(&apps_result(), &raw)
    }

    /// `getState`: running applications and an empty browser list.
    pub fn get_state(&mut self) -> Result<Value, ApiError<E>> {
        Ok(json!({"apps": self.list_apps()?, "browsers": []}))
    }

    pub fn get_app(&mut self, selector: &Value) -> Result<CuaApp, ApiError<E>> {
        if let Err(issues) =
            request().parse(&json!({"method": "getApp", "params": {"selector": selector}}))
        {
            return Err(ApiError::Facade(format!(
                "getApp {}",
                request_issue_message(&issues, &[])
            )));
        }
        let capabilities = match self.capabilities.clone() {
            Some(current) => current,
            None => {
                self.get_capabilities()?;
                self.capabilities.clone().expect("just read")
            }
        };
        let raw = self.call(
            "getApp",
            object(vec![("selector", Some(selector.clone()))]),
            None,
        )?;
        let parsed = parse(&app_result(), &raw)?;
        Ok(CuaApp {
            app_handle: parsed["appHandle"].as_str().expect("validated").to_owned(),
            capabilities,
        })
    }

    fn current_snapshot(&self, app_handle: &str) -> Result<String, ApiError<E>> {
        self.observed
            .get(app_handle)
            .map(|(snapshot, _)| snapshot.clone())
            .ok_or_else(|| {
                ApiError::Facade("Read getAccessibilityTree before using this surface".into())
            })
    }

    fn coordinate_params(&self, app_handle: &str, window_id: &str) -> Map<String, Value> {
        match self.observed.get(app_handle) {
            Some((snapshot, observed)) if observed.as_deref().is_none_or(|w| w == window_id) => {
                object(vec![("snapshotId", Some(snapshot.clone().into()))])
            }
            _ => Map::new(),
        }
    }

    fn system_input_options(
        method: &str,
        capabilities: &Capabilities,
        use_system_input: Option<bool>,
    ) -> Result<Map<String, Value>, ApiError<E>> {
        if use_system_input.is_some() && !capabilities.system_input {
            return Err(ApiError::Facade(format!(
                "{method} useSystemInput: not accepted for these arguments"
            )));
        }
        Ok(object(vec![(
            "useSystemInput",
            use_system_input.map(Value::from),
        )]))
    }

    fn scoped(
        &mut self,
        surface: Surface<'_>,
        method: &str,
        params: Map<String, Value>,
        options: Option<&Map<String, Value>>,
    ) -> Result<Value, ApiError<E>> {
        self.call(method, surface.scope(params), options)
    }

    fn action(
        &mut self,
        surface: Surface<'_>,
        method: &str,
        params: Map<String, Value>,
        options: Option<&Map<String, Value>>,
    ) -> Result<Value, ApiError<E>> {
        let raw = self.scoped(surface, method, params, options)?;
        parse(&action_result(), &raw)
    }

    fn element_params(&self, surface: Surface<'_>) -> Result<Map<String, Value>, ApiError<E>> {
        Ok(object(vec![(
            "snapshotId",
            Some(self.current_snapshot(surface.app_handle())?.into()),
        )]))
    }

    pub fn show(&mut self, surface: Surface<'_>) -> Result<Value, ApiError<E>> {
        let raw = self.scoped(surface, "show", Map::new(), None)?;
        parse(&show_result(), &raw)
    }

    pub fn get_accessibility_tree(
        &mut self,
        surface: Surface<'_>,
        options: &TreeOptions,
    ) -> Result<String, ApiError<E>> {
        surface.require_accessibility()?;
        let app_handle = surface.app_handle().to_owned();
        self.observed.remove(&app_handle);
        let params = object(vec![
            ("maxElements", options.max_elements.map(number)),
            ("maxDepth", options.max_depth.map(number)),
            ("includeMenus", options.include_menus.map(Value::from)),
            ("details", options.details.map(Value::from)),
            ("showDiff", options.show_diff.map(Value::from)),
        ]);
        let raw = self.scoped(surface, "getState", params, None)?;
        let state = parse(&state_result(), &raw)?;
        let expected_window = surface.window_id().map_or(Value::Null, Value::from);
        if state["appHandle"] != Value::from(app_handle.as_str())
            || state["windowId"] != expected_window
        {
            return Err(ApiError::Facade(
                "Native observation belongs to another application or window".into(),
            ));
        }
        self.observed.insert(
            app_handle,
            (
                state["snapshotId"].as_str().expect("validated").to_owned(),
                surface.window_id().map(str::to_owned),
            ),
        );
        Ok(state["tree"].as_str().expect("validated").to_owned())
    }

    pub fn list_actions(
        &mut self,
        surface: Surface<'_>,
        element_id: &Value,
    ) -> Result<Value, ApiError<E>> {
        surface.require_accessibility()?;
        let mut params = self.element_params(surface)?;
        params.insert("elementId".into(), element_id.clone());
        let raw = self.scoped(surface, "listActions", params, None)?;
        parse(&action_names_result(), &raw)
    }

    pub fn get_action_schema(&mut self, action: &Value) -> Result<Value, ApiError<E>> {
        let raw = self.call(
            "getActionSchema",
            object(vec![("action", Some(action.clone()))]),
            None,
        )?;
        parse(&action_schema_result(), &raw)
    }

    pub fn perform_action(
        &mut self,
        surface: Surface<'_>,
        element_id: &Value,
        name: &Value,
        argument: Option<Value>,
    ) -> Result<Value, ApiError<E>> {
        surface.require_accessibility()?;
        let mut params = self.element_params(surface)?;
        params.insert("elementId".into(), element_id.clone());
        params.insert("action".into(), name.clone());
        if let Some(argument) = argument {
            params.insert("argument".into(), argument);
        }
        self.action(surface, "performAction", params, None)
    }

    pub fn invoke(
        &mut self,
        surface: Surface<'_>,
        element_id: &Value,
    ) -> Result<Value, ApiError<E>> {
        surface.require_accessibility()?;
        let mut params = self.element_params(surface)?;
        params.insert("elementId".into(), element_id.clone());
        self.action(surface, "invoke", params, None)
    }

    pub fn set_value(
        &mut self,
        surface: Surface<'_>,
        element_id: &Value,
        value: Value,
    ) -> Result<Value, ApiError<E>> {
        surface.require_accessibility()?;
        let mut params = self.element_params(surface)?;
        params.insert("elementId".into(), element_id.clone());
        params.insert("value".into(), value);
        self.action(surface, "setValue", params, None)
    }

    pub fn select_text(
        &mut self,
        surface: Surface<'_>,
        element_id: &Value,
        text: &Value,
        prefix: Option<Value>,
        suffix: Option<Value>,
        selection_type: Option<Value>,
    ) -> Result<Value, ApiError<E>> {
        surface.require_accessibility()?;
        let mut params = self.element_params(surface)?;
        params.insert("elementId".into(), element_id.clone());
        params.insert("text".into(), text.clone());
        params.extend(object(vec![
            ("prefix", prefix),
            ("suffix", suffix),
            ("selectionType", selection_type),
        ]));
        self.action(surface, "selectText", params, None)
    }

    pub fn type_text(&mut self, surface: Surface<'_>, text: &Value) -> Result<Value, ApiError<E>> {
        surface.require_keyboard()?;
        self.action(
            surface,
            "typeText",
            object(vec![("text", Some(text.clone()))]),
            None,
        )
    }

    pub fn paste(
        &mut self,
        surface: Surface<'_>,
        text: &Value,
        format: Option<Value>,
    ) -> Result<Value, ApiError<E>> {
        surface.require_keyboard()?;
        self.action(
            surface,
            "paste",
            object(vec![("text", Some(text.clone())), ("format", format)]),
            None,
        )
    }

    pub fn press_key(
        &mut self,
        surface: Surface<'_>,
        key: &Value,
        modifiers: &[Value],
        use_system_input: Option<bool>,
    ) -> Result<Value, ApiError<E>> {
        surface.require_keyboard()?;
        let options =
            Self::system_input_options("pressKey", surface.capabilities(), use_system_input)?;
        self.action(
            surface,
            "pressKey",
            object(vec![
                ("key", Some(key.clone())),
                ("modifiers", Some(Value::Array(modifiers.to_vec()))),
            ]),
            Some(&options),
        )
    }

    pub fn send_key_event(
        &mut self,
        surface: Surface<'_>,
        key: &Value,
        direction: &Value,
        use_system_input: Option<bool>,
    ) -> Result<Value, ApiError<E>> {
        surface.require_keyboard()?;
        let options =
            Self::system_input_options("sendKeyEvent", surface.capabilities(), use_system_input)?;
        self.action(
            surface,
            "sendKeyEvent",
            object(vec![
                ("key", Some(key.clone())),
                ("direction", Some(direction.clone())),
            ]),
            Some(&options),
        )
    }

    pub fn launch(&mut self, app: &CuaApp) -> Result<Value, ApiError<E>> {
        self.action(Surface::App(app), "launchApp", Map::new(), None)
    }

    pub fn activate(&mut self, app: &CuaApp) -> Result<Value, ApiError<E>> {
        self.action(Surface::App(app), "activate", Map::new(), None)
    }

    pub fn get_windows(&mut self, app: &CuaApp) -> Result<Value, ApiError<E>> {
        let raw = self.scoped(Surface::App(app), "listWindows", Map::new(), None)?;
        parse(&windows_result(), &raw)
    }

    /// `getWindow`: local validation only, no native request.
    pub fn get_window(&self, app: &CuaApp, window_id: &Value) -> Result<CuaWindow, ApiError<E>> {
        match super::schema::z::min1().run(Some(window_id)).issues {
            issues if issues.is_empty() => Ok(CuaWindow {
                app_handle: app.app_handle.clone(),
                window_id: window_id.as_str().expect("validated").to_owned(),
                capabilities: app.capabilities.clone(),
            }),
            issues => Err(ApiError::Facade(format!(
                "getWindow {}",
                request_issue_message(
                    &issues,
                    &[
                        PathKey::Key("params".into()),
                        PathKey::Key("windowId".into())
                    ]
                )
            ))),
        }
    }

    /// `getScreenshot`: the program binding must return an Image record.
    pub fn get_screenshot(&mut self, window: &CuaWindow) -> Result<Value, ApiError<E>> {
        let value = self.scoped(Surface::Window(window), "screenshot", Map::new(), None)?;
        let valid = value.as_object().is_some_and(|image| {
            image.get("attachmentId").is_some_and(Value::is_string)
                && image.get("path").is_some_and(Value::is_string)
                && image.get("width").is_some_and(Value::is_number)
                && image.get("height").is_some_and(Value::is_number)
        });
        if !valid {
            return Err(ApiError::Facade(
                "The CUA program binding must return an Image for screenshots".into(),
            ));
        }
        Ok(value)
    }

    fn pointer_options(options: &PointerOptions) -> Map<String, Value> {
        let mut map = options.extra.clone();
        let declared = object(vec![
            ("relative", options.relative.map(Value::from)),
            ("mouseButton", options.mouse_button.clone().map(Value::from)),
            ("clickCount", options.click_count.map(number)),
            (
                "modifiers",
                options
                    .modifiers
                    .clone()
                    .map(|m| m.into_iter().map(Value::from).collect()),
            ),
            ("holdMs", options.hold_ms.map(number)),
            ("useSystemInput", options.use_system_input.map(Value::from)),
        ]);
        map.extend(declared);
        map
    }

    pub fn mouse_move(
        &mut self,
        window: &CuaWindow,
        target: &Target,
        options: &PointerOptions,
    ) -> Result<Value, ApiError<E>> {
        // `base.systemInputOptions('mouseMove', options?.useSystemInput)` reads the options
        // object as given: a provider-level `useSystemInput` (explicit `null` included) counts.
        let effective = options
            .use_system_input
            .map(Value::from)
            .or_else(|| options.extra.get("useSystemInput").cloned());
        if effective.is_some() && !window.capabilities.system_input {
            return Err(ApiError::Facade(
                "mouseMove useSystemInput: not accepted for these arguments".into(),
            ));
        }
        // `options?.relative === undefined ? {} : { relative }`: the typed field, else a
        // provider-level `relative` (explicit `null` included), is validated with the target.
        let relative = options
            .relative
            .map(Value::from)
            .or_else(|| options.extra.get("relative").cloned());
        let mut params = match target {
            Target::Element(element) => {
                let mut params = self.element_params(Surface::Window(window))?;
                params.insert("elementId".into(), element.clone().into());
                params
            }
            Target::Point(x, y) => {
                let mut params = self.coordinate_params(&window.app_handle, &window.window_id);
                params.insert("x".into(), number(*x));
                params.insert("y".into(), number(*y));
                params
            }
        };
        if let Some(relative) = relative {
            params.insert("relative".into(), relative);
        }
        let raw = self.scoped(
            Surface::Window(window),
            "mouseMove",
            params,
            Some(&Self::pointer_options(options)),
        )?;
        parse(&hover_result(), &raw)
    }

    pub fn toggle_mouse(
        &mut self,
        window: &CuaWindow,
        mouse_button: &Value,
        direction: &Value,
        use_system_input: Option<bool>,
    ) -> Result<Value, ApiError<E>> {
        let options =
            Self::system_input_options("toggleMouse", &window.capabilities, use_system_input)?;
        let raw = self.scoped(
            Surface::Window(window),
            "toggleMouse",
            object(vec![
                ("mouseButton", Some(mouse_button.clone())),
                ("direction", Some(direction.clone())),
            ]),
            Some(&options),
        )?;
        parse(&action_result(), &raw)
    }

    pub fn click(
        &mut self,
        window: &CuaWindow,
        target: &Target,
        options: &PointerOptions,
    ) -> Result<Value, ApiError<E>> {
        let mouse_button = options
            .mouse_button
            .clone()
            .unwrap_or_else(|| "left".into());
        let click_count = options.click_count.unwrap_or(1.0);
        if mouse_button != "left" && click_count != 1.0 {
            return Err(ApiError::Facade(
                "Only left double-click is supported".into(),
            ));
        }
        let modifiers = options
            .modifiers
            .clone()
            .map(|m| Value::Array(m.into_iter().map(Value::from).collect()));
        let surface = Surface::Window(window);
        let params = match target {
            Target::Element(element) => {
                let mut params = self.element_params(surface)?;
                params.extend(object(vec![
                    ("modifiers", modifiers),
                    ("holdMs", options.hold_ms.map(number)),
                    ("relative", options.relative.map(Value::from)),
                    ("elementId", Some(element.clone().into())),
                    (
                        "mouseButton",
                        (mouse_button != "left").then(|| mouse_button.clone().into()),
                    ),
                    (
                        "clickCount",
                        (click_count != 1.0).then(|| number(click_count)),
                    ),
                ]));
                params
            }
            Target::Point(x, y) => {
                let mut params = self.coordinate_params(&window.app_handle, &window.window_id);
                params.extend(object(vec![
                    ("x", Some(number(*x))),
                    ("y", Some(number(*y))),
                    ("mouseButton", Some(mouse_button.clone().into())),
                    ("clickCount", Some(number(click_count))),
                    ("modifiers", modifiers),
                    ("holdMs", options.hold_ms.map(number)),
                    ("relative", options.relative.map(Value::from)),
                ]));
                params
            }
        };
        let system =
            Self::system_input_options("click", &window.capabilities, options.use_system_input)?;
        self.action(surface, "click", params, Some(&system))
    }

    pub fn scroll(
        &mut self,
        window: &CuaWindow,
        options: &ScrollOptions,
    ) -> Result<Value, ApiError<E>> {
        if options.delta_lines_x == 0.0 && options.delta_lines_y == 0.0 {
            return Err(ApiError::Facade(
                "At least one scroll delta must be nonzero".into(),
            ));
        }
        let mut params = self.coordinate_params(&window.app_handle, &window.window_id);
        params.extend(object(vec![
            ("x", Some(number(options.x))),
            ("y", Some(number(options.y))),
            ("deltaLinesX", Some(number(options.delta_lines_x))),
            ("deltaLinesY", Some(number(options.delta_lines_y))),
            ("relative", options.relative.map(Value::from)),
        ]));
        self.action(Surface::Window(window), "scroll", params, None)
    }

    pub fn drag(
        &mut self,
        window: &CuaWindow,
        from: (f64, f64),
        to: (f64, f64),
        options: &PointerOptions,
    ) -> Result<Value, ApiError<E>> {
        let mut params = self.coordinate_params(&window.app_handle, &window.window_id);
        params.extend(object(vec![
            ("fromX", Some(number(from.0))),
            ("fromY", Some(number(from.1))),
            ("toX", Some(number(to.0))),
            ("toY", Some(number(to.1))),
            ("relative", options.relative.map(Value::from)),
            ("mouseButton", options.mouse_button.clone().map(Value::from)),
            (
                "modifiers",
                options
                    .modifiers
                    .clone()
                    .map(|m| m.into_iter().map(Value::from).collect()),
            ),
        ]));
        let system =
            Self::system_input_options("drag", &window.capabilities, options.use_system_input)?;
        let raw = self.scoped(Surface::Window(window), "drag", params, Some(&system))?;
        parse(&action_result(), &raw)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    // Recorded from createCuaApi in the checks copy: `mouseMove([1, 2], options)` on a
    // window, without and with system input; only absent keys are dropped.
    #[test]
    fn mouse_move_validates_the_effective_options() {
        for system_input in [false, true] {
            let sent = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&sent);
            let mut api = CuaApi::<()>::new(move |request: Value| {
                log.borrow_mut().push(request);
                Ok(
                    json!({"dispatched": true, "hoverRoute": "system-pointer", "systemPointerMoved": true}),
                )
            });
            let window = CuaWindow {
                app_handle: "a".into(),
                window_id: "w".into(),
                capabilities: Capabilities::from_value(json!({"systemInput": system_input})),
            };
            let extra = |pairs: Value| pairs.as_object().unwrap().clone();
            let cases = [
                (
                    PointerOptions {
                        extra: extra(json!({"useSystemInput": null})),
                        ..PointerOptions::default()
                    },
                    json!({"useSystemInput": null}),
                ),
                (
                    PointerOptions {
                        use_system_input: Some(true),
                        extra: extra(json!({"extra": null})),
                        ..PointerOptions::default()
                    },
                    json!({"useSystemInput": true, "extra": null}),
                ),
                (
                    PointerOptions {
                        extra: extra(json!({"button": null})),
                        ..PointerOptions::default()
                    },
                    json!({"button": null}),
                ),
            ];
            for (index, (options, forwarded)) in cases.iter().enumerate() {
                let result = api.mouse_move(&window, &Target::Point(1.0, 2.0), options);
                if !system_input && index < 2 {
                    match result {
                        Err(ApiError::Facade(message)) => assert_eq!(
                            message,
                            "mouseMove useSystemInput: not accepted for these arguments"
                        ),
                        _ => panic!("case {index} must be refused"),
                    }
                    continue;
                }
                assert!(result.is_ok(), "case {index}");
                let mut params = json!({"appHandle": "a", "windowId": "w", "x": 1, "y": 2});
                params
                    .as_object_mut()
                    .unwrap()
                    .extend(forwarded.as_object().unwrap().clone());
                assert_eq!(
                    sent.borrow().last().unwrap(),
                    &json!({"method": "mouseMove", "params": params}),
                    "case {index} system_input={system_input}"
                );
            }
        }
    }

    // Recorded from createCuaApi: `mouseMove([1, 2], { relative })` with `relative` given as a
    // provider-level option (here: `extra`) is validated with the target and forwarded.
    #[test]
    fn mouse_move_reads_relative_from_the_options_object() {
        let sent = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&sent);
        let mut api = CuaApi::<()>::new(move |request: Value| {
            log.borrow_mut().push(request);
            Ok(
                json!({"dispatched": true, "hoverRoute": "system-pointer", "systemPointerMoved": true}),
            )
        });
        let window = CuaWindow {
            app_handle: "a".into(),
            window_id: "w".into(),
            capabilities: Capabilities::from_value(json!({"systemInput": false})),
        };
        let with = |extra: Value| PointerOptions {
            extra: extra.as_object().unwrap().clone(),
            ..PointerOptions::default()
        };
        api.mouse_move(
            &window,
            &Target::Point(1.0, 2.0),
            &with(json!({"relative": true})),
        )
        .unwrap();
        assert_eq!(
            sent.borrow().last().unwrap(),
            &json!({"method": "mouseMove", "params": {"appHandle": "a", "windowId": "w", "x": 1, "y": 2, "relative": true}})
        );
        for bad in [json!({"relative": null}), json!({"relative": "yes"})] {
            match api.mouse_move(&window, &Target::Point(1.0, 2.0), &with(bad)) {
                Err(ApiError::Facade(message)) => assert_eq!(
                    message,
                    "mouseMove relative: Invalid input: expected false or relative: Invalid input: expected true"
                ),
                _ => panic!("an invalid relative must be refused"),
            }
        }
        api.mouse_move(
            &window,
            &Target::Point(1.0, 2.0),
            &with(json!({"extra": 1, "relative": false})),
        )
        .unwrap();
        assert_eq!(
            sent.borrow().last().unwrap(),
            &json!({"method": "mouseMove", "params": {"appHandle": "a", "windowId": "w", "x": 1, "y": 2, "relative": false, "extra": 1}})
        );
        assert_eq!(sent.borrow().len(), 2);
    }
}
