//! `src/protocol.ts`: model and facade request admission (`Request`,
//! `SystemInputRequest`), the Host-completed native resource fields, native-only
//! operations and the result schemas, over the zod subset in [`super::schema`].
//! Field order, union order and strictness follow the declarations so issue
//! lists (paths, codes, messages) match zod's.

use std::sync::OnceLock;

use base64::Engine;
use regex::Regex;
use serde_json::{json, Value};

use super::schema::{z, NumCheck, Schema, StrCheck};

const U32_MAX: f64 = 4_294_967_295.0;
const I32_MAX: f64 = 2_147_483_647.0;

fn window_id() -> Schema {
    z::min1()
}
fn pixel_dimension() -> Schema {
    z::num(vec![
        NumCheck::Int,
        NumCheck::Gt(0.0, false),
        NumCheck::Lt(U32_MAX, true),
    ])
}
fn point() -> Schema {
    z::num(vec![NumCheck::Gt(0.0, true)])
}
fn relative_point() -> Schema {
    z::num(vec![
        NumCheck::Int,
        NumCheck::Gt(0.0, true),
        NumCheck::Lt(999.0, true),
    ])
}
fn traversal_limit() -> Schema {
    z::num(vec![NumCheck::Gt(1.0, true), NumCheck::MultipleOf(1.0)])
}
fn int_range(min: f64, max: f64) -> Schema {
    z::num(vec![
        NumCheck::Int,
        NumCheck::Gt(min, true),
        NumCheck::Lt(max, true),
    ])
}
fn native_traversal_limits() -> Vec<(&'static str, Schema)> {
    vec![
        ("maxElements", int_range(1.0, 10_000.0)),
        ("maxDepth", int_range(1.0, 100.0)),
    ]
}
fn app() -> Vec<(&'static str, Schema)> {
    vec![("appHandle", z::min1())]
}
fn mouse_button() -> Schema {
    z::enumeration(&["left", "right", "middle"])
}
fn pointer() -> Vec<(&'static str, Schema)> {
    vec![
        ("mouseButton", z::optional(mouse_button())),
        (
            "modifiers",
            z::optional(z::array(z::enumeration(&[
                "command", "control", "ctrl", "option", "alt", "shift", "win", "fn",
            ]))),
        ),
    ]
}
fn click() -> Vec<(&'static str, Schema)> {
    let mut shape = pointer();
    shape.push((
        "clickCount",
        z::optional(z::union(vec![z::literal(json!(1)), z::literal(json!(2))])),
    ));
    shape.push((
        "holdMs",
        z::optional(z::num(vec![NumCheck::Int, NumCheck::Gt(0.0, true)])),
    ));
    shape
}
fn window() -> Vec<(&'static str, Schema)> {
    let mut shape = app();
    shape.push(("windowId", window_id()));
    shape
}
fn snapshot() -> Vec<(&'static str, Schema)> {
    let mut shape = app();
    shape.push(("windowId", z::optional(window_id())));
    shape.push(("snapshotId", z::min1()));
    shape.push(("elementId", z::min1()));
    shape
}
fn coordinate() -> Vec<(&'static str, Schema)> {
    let mut shape = window();
    shape.push(("snapshotId", z::optional(z::min1())));
    shape.push(("x", point()));
    shape.push(("y", point()));
    shape
}
fn absolute_coordinate() -> Vec<(&'static str, Schema)> {
    let mut shape = coordinate();
    shape.push(("relative", z::optional(z::literal(json!(false)))));
    shape
}
/// `{ ...coordinate, relative, x, y }`: spread order keeps `x`/`y` in place and appends `relative`.
fn relative_coordinate() -> Vec<(&'static str, Schema)> {
    let mut shape = coordinate();
    shape.push(("relative", z::literal(json!(true))));
    set(&mut shape, "x", relative_point());
    set(&mut shape, "y", relative_point());
    shape
}
fn bounds() -> Vec<(&'static str, Schema)> {
    vec![
        ("x", z::number()),
        ("y", z::number()),
        ("width", z::num(vec![NumCheck::Gt(0.0, true)])),
        ("height", z::num(vec![NumCheck::Gt(0.0, true)])),
    ]
}

/// `{ ...a, ...b }`: a later key replaces the earlier value at its first position.
fn set(shape: &mut Vec<(&'static str, Schema)>, key: &'static str, schema: Schema) {
    match shape.iter_mut().find(|(name, _)| *name == key) {
        Some(slot) => slot.1 = schema,
        None => shape.push((key, schema)),
    }
}
fn merge(
    mut shape: Vec<(&'static str, Schema)>,
    extra: Vec<(&'static str, Schema)>,
) -> Vec<(&'static str, Schema)> {
    for (key, schema) in extra {
        set(&mut shape, key, schema);
    }
    shape
}

fn operation(method: &'static str, params: Vec<(&'static str, Schema)>) -> Schema {
    z::strict(vec![
        ("method", z::literal(json!(method))),
        ("params", z::strict(params)),
    ])
}
fn method_union(method: &'static str, params: Schema) -> Schema {
    z::strict(vec![
        ("method", z::literal(json!(method))),
        ("params", params),
    ])
}

/// `MouseMoveTargets`: snapshot, absolute and relative hover targets (their own keys only).
pub fn mouse_move_target_keys() -> Vec<&'static str> {
    let mut keys = Vec::new();
    for shape in [snapshot(), absolute_coordinate(), relative_coordinate()] {
        for (key, _) in shape {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
    }
    keys
}

fn request_schema(input: &[(&'static str, Schema)]) -> Schema {
    let with = |shape: Vec<(&'static str, Schema)>| merge(shape, input.to_vec());
    let toggle = {
        let mut shape = window();
        shape.push(("mouseButton", mouse_button()));
        shape.push(("direction", z::enumeration(&["down", "up"])));
        shape
    };
    let drag_targets = [
        merge(
            merge(window(), pointer()),
            vec![
                ("snapshotId", z::optional(z::min1())),
                ("relative", z::optional(z::literal(json!(false)))),
                ("fromX", point()),
                ("fromY", point()),
                ("toX", point()),
                ("toY", point()),
            ],
        ),
        merge(
            merge(window(), pointer()),
            vec![
                ("snapshotId", z::optional(z::min1())),
                ("relative", z::literal(json!(true))),
                ("fromX", relative_point()),
                ("fromY", relative_point()),
                ("toX", relative_point()),
                ("toY", relative_point()),
            ],
        ),
    ];
    let scroll_deltas = || {
        vec![
            ("deltaLinesX", int_range(-10.0, 10.0)),
            ("deltaLinesY", int_range(-10.0, 10.0)),
        ]
    };
    let optional_window = |mut shape: Vec<(&'static str, Schema)>| {
        shape.push(("windowId", z::optional(window_id())));
        shape
    };
    z::discriminated(
        "method",
        vec![
            operation("getCapabilities", vec![]),
            operation("listApps", vec![]),
            operation("findApps", vec![("query", z::nullable(z::string()))]),
            operation("getApp", vec![("selector", z::min1())]),
            operation("launchApp", app()),
            operation("activate", app()),
            operation("show", optional_window(app())),
            operation("listWindows", app()),
            operation(
                "getState",
                merge(
                    optional_window(app()),
                    vec![
                        ("includeMenus", z::optional(z::boolean())),
                        ("details", z::optional(z::boolean())),
                        ("showDiff", z::optional(z::boolean())),
                        ("maxElements", z::optional(traversal_limit())),
                        ("maxDepth", z::optional(traversal_limit())),
                    ],
                ),
            ),
            operation("listActions", snapshot()),
            operation("getActionSchema", vec![("action", z::min1())]),
            operation(
                "performAction",
                merge(
                    snapshot(),
                    vec![
                        ("action", z::min1()),
                        ("argument", z::optional(Schema::Json)),
                    ],
                ),
            ),
            operation("invoke", snapshot()),
            method_union("toggleMouse", z::strict(with(toggle))),
            method_union(
                "mouseMove",
                z::union(
                    [snapshot(), absolute_coordinate(), relative_coordinate()]
                        .into_iter()
                        .map(|shape| z::strict(with(shape)))
                        .collect(),
                ),
            ),
            method_union(
                "click",
                z::union(vec![
                    z::strict(with(merge(snapshot(), click()))),
                    z::strict(with(merge(absolute_coordinate(), click()))),
                    z::strict(with(merge(relative_coordinate(), click()))),
                ]),
            ),
            operation("setValue", merge(snapshot(), vec![("value", Schema::Json)])),
            operation(
                "selectText",
                merge(
                    snapshot(),
                    vec![
                        ("text", z::min1()),
                        ("prefix", z::optional(z::string())),
                        ("suffix", z::optional(z::string())),
                        (
                            "selectionType",
                            z::optional(z::enumeration(&["text", "cursor_before", "cursor_after"])),
                        ),
                    ],
                ),
            ),
            operation(
                "typeText",
                merge(optional_window(app()), vec![("text", z::string())]),
            ),
            operation(
                "paste",
                merge(
                    optional_window(app()),
                    vec![
                        ("text", z::string()),
                        ("format", z::optional(z::enumeration(&["text", "html"]))),
                    ],
                ),
            ),
            operation(
                "pressKey",
                merge(
                    optional_window(merge(app(), input.to_vec())),
                    vec![
                        ("key", z::min1()),
                        ("modifiers", z::optional(z::array(z::string()))),
                    ],
                ),
            ),
            operation(
                "sendKeyEvent",
                merge(
                    optional_window(merge(app(), input.to_vec())),
                    vec![
                        ("key", z::min1()),
                        ("direction", z::enumeration(&["down", "up"])),
                    ],
                ),
            ),
            method_union(
                "scroll",
                z::union(vec![
                    z::strict(merge(absolute_coordinate(), scroll_deltas())),
                    z::strict(merge(relative_coordinate(), scroll_deltas())),
                ]),
            ),
            method_union(
                "drag",
                z::union(
                    drag_targets
                        .into_iter()
                        .map(|shape| z::strict(with(shape)))
                        .collect(),
                ),
            ),
            operation("screenshot", window()),
        ],
    )
}

/// `Request`: portable operations for providers without explicit system-input selection.
pub fn request() -> &'static Schema {
    static SCHEMA: OnceLock<Schema> = OnceLock::new();
    SCHEMA.get_or_init(|| request_schema(&[]))
}

/// `SystemInputRequest`: operations accepting `useSystemInput`.
pub fn system_input_request() -> &'static Schema {
    static SCHEMA: OnceLock<Schema> = OnceLock::new();
    SCHEMA.get_or_init(|| request_schema(&[("useSystemInput", z::optional(z::boolean()))]))
}

/// `NativeResourceParameters`: fields the Host supplies before dispatch, by method.
pub fn native_resource_parameters(method: &str) -> Option<Vec<(&'static str, Schema)>> {
    Some(match method {
        "getState" => native_traversal_limits(),
        "drag" => vec![
            ("durationMs", int_range(1.0, 5000.0)),
            ("steps", int_range(1.0, 240.0)),
        ],
        "paste" => merge(
            vec![
                (
                    "maxClipboardBytes",
                    z::num(vec![NumCheck::Int, NumCheck::Gt(1024.0, true)]),
                ),
                ("pasteReadTimeoutMs", int_range(1.0, I32_MAX)),
            ],
            native_traversal_limits(),
        ),
        "findApps" => vec![("maxAppMatches", int_range(1.0, 1000.0))],
        _ => return None,
    })
}

/// `NativeOnlyOperations`: permission, icon and held-input operations, absent from model arguments.
pub fn native_only_operations() -> Vec<Schema> {
    let permission = || z::enumeration(&["accessibility", "screenRecording"]);
    vec![
        operation("permissionStatus", vec![]),
        operation("applicationIcons", vec![("paths", z::array(z::min1()))]),
        operation("requestPermission", vec![("permission", permission())]),
        operation("openPermissionSettings", vec![("permission", permission())]),
        operation("getHeldInputs", vec![]),
        operation("releaseHeldInputs", vec![]),
    ]
}

/// `AppResult`.
pub fn app_result() -> Schema {
    z::object(vec![
        ("appHandle", z::min1()),
        ("name", z::string()),
        ("bundleId", z::optional(z::string())),
        ("running", z::boolean()),
    ])
}

fn process_id() -> Schema {
    z::num(vec![
        NumCheck::Int,
        NumCheck::Gt(0.0, false),
        NumCheck::Lt(I32_MAX, true),
    ])
}
fn app_process() -> Schema {
    z::discriminated(
        "isRunning",
        vec![
            z::object(vec![
                ("isRunning", z::literal(json!(true))),
                ("pid", z::optional(process_id())),
            ]),
            z::object(vec![("isRunning", z::literal(json!(false)))]),
        ],
    )
}
fn app_identity() -> Schema {
    z::nullable(z::min1())
}

/// `NativeAppsResult`: native list records before normalization.
pub fn native_apps_result() -> Schema {
    z::array(z::intersection(
        z::union(vec![
            app_process(),
            z::object(vec![
                (
                    "isRunning",
                    z::default(z::literal(json!(true)), json!(true)),
                ),
                ("pid", process_id()),
            ]),
        ]),
        z::object(vec![
            ("id", z::optional(z::min1())),
            ("identity", app_identity()),
            ("name", z::string()),
            ("bundleId", z::optional(z::string())),
        ]),
    ))
}

/// `AppsResult`: discovery records with opaque selectors.
pub fn apps_result() -> Schema {
    z::array(z::intersection(
        app_process(),
        z::object(vec![
            ("id", z::min1()),
            ("identity", app_identity()),
            ("displayName", z::string()),
        ]),
    ))
}

/// One `WindowsResult` element's shape.
pub fn window_record() -> Vec<(&'static str, Schema)> {
    vec![
        ("windowId", window_id()),
        ("appName", z::string()),
        ("title", z::string()),
        ("bounds", z::object(bounds())),
        ("isOnScreen", z::boolean()),
        ("onCurrentSpace", z::nullable(z::boolean())),
    ]
}

/// `WindowsResult`.
pub fn windows_result() -> Schema {
    z::array(z::object(window_record()))
}

/// `StateResult`, with its `windows` element replaceable (`native-observation.ts` extends it).
pub fn state_result_with(windows: Schema) -> Schema {
    z::object(vec![
        ("appHandle", z::min1()),
        ("windowId", z::nullable(window_id())),
        ("focusedWindowId", z::optional(z::nullable(window_id()))),
        ("snapshotId", z::min1()),
        ("tree", z::string()),
        ("windows", windows),
        ("truncated", z::boolean()),
        ("hasUnreadableElements", z::optional(z::boolean())),
    ])
}

/// `StateResult`.
pub fn state_result() -> Schema {
    state_result_with(windows_result())
}

/// `ActionNamesResult`.
pub fn action_names_result() -> Schema {
    z::array(z::string())
}

/// `ActionSchemaResult`: the CUA parameter envelope around a native JSON Schema.
pub fn action_schema_result() -> Schema {
    z::strict(vec![
        ("type", z::literal(json!("object"))),
        (
            "properties",
            z::strict(vec![("argument", z::record(z::string(), Schema::Json))]),
        ),
        (
            "required",
            z::union(vec![
                Schema::Tuple(vec![]),
                Schema::Tuple(vec![z::literal(json!("argument"))]),
            ]),
        ),
        ("additionalProperties", z::literal(json!(false))),
    ])
}

/// Canonical base64 (`Buffer.from(v, 'base64').toString('base64') === v`).
pub fn canonical_base64(value: &str) -> bool {
    // Node decodes leniently; canonical text is exactly what the strict standard encoder writes back.
    let engine = base64::engine::general_purpose::STANDARD;
    engine
        .decode(value)
        .is_ok_and(|bytes| engine.encode(bytes) == value)
}

fn image_base64() -> Schema {
    Schema::Str(vec![
        StrCheck::Min(1),
        StrCheck::Refine(canonical_base64, "Expected canonical base64 image data"),
    ])
}

fn screenshot_shape(mime: Schema, coordinate_space: Schema) -> Vec<(&'static str, Schema)> {
    let positive = || z::num(vec![NumCheck::Gt(0.0, false)]);
    let mut frame = bounds();
    set(&mut frame, "width", positive());
    set(&mut frame, "height", positive());
    vec![
        ("mimeType", mime),
        ("data", image_base64()),
        ("pixelWidth", pixel_dimension()),
        ("pixelHeight", pixel_dimension()),
        ("windowId", window_id()),
        ("bounds", z::object(frame)),
        ("coordinateSpace", coordinate_space),
    ]
}

/// `NativeScreenshotResult`.
pub fn native_screenshot_result() -> Schema {
    z::object(screenshot_shape(
        z::literal(json!("image/png")),
        z::enumeration(&["window-points", "window-pixels"]),
    ))
}

/// `ScreenshotResult`.
pub fn screenshot_result() -> Schema {
    z::object(screenshot_shape(
        z::enumeration(&["image/png", "image/jpeg", "image/webp", "image/gif"]),
        z::literal(json!("screenshot-pixels")),
    ))
}

/// `CapabilitiesResult` (fills `systemInput: false`).
pub fn capabilities_result() -> Schema {
    z::object(vec![
        ("platform", z::string()),
        (
            "permissions",
            z::object(vec![
                ("accessibility", z::boolean()),
                ("screenRecording", z::boolean()),
            ]),
        ),
        ("appLevelAccessibility", z::boolean()),
        ("systemInput", z::default(z::boolean(), json!(false))),
        ("keyboard", z::array(z::enumeration(&["app", "window"]))),
        ("sessionLocked", z::nullable(z::boolean())),
        ("methods", z::array(z::string())),
        ("coordinateSpace", z::literal(json!("screenshot-pixels"))),
        ("browser", z::literal(json!(false))),
    ])
}

fn action_shape() -> Vec<(&'static str, Schema)> {
    vec![
        ("dispatched", z::boolean()),
        ("foregroundChanged", z::optional(z::nullable(z::boolean()))),
    ]
}

/// `ActionResult`.
pub fn action_result() -> Schema {
    z::object(action_shape())
}

/// `HoverResult`.
pub fn hover_result() -> Schema {
    z::object(merge(
        action_shape(),
        vec![
            (
                "hoverRoute",
                z::enumeration(&["accessibility", "system-pointer"]),
            ),
            ("systemPointerMoved", z::boolean()),
        ],
    ))
}

/// `ShowResult`.
pub fn show_result() -> Schema {
    z::object(merge(
        action_shape(),
        vec![
            ("windowId", z::nullable(window_id())),
            ("foregroundChanged", z::nullable(z::boolean())),
        ],
    ))
}

/// `ApplicationIcon`: bounded PNG data URL.
pub fn application_icon() -> Schema {
    static PNG: OnceLock<Regex> = OnceLock::new();
    let regex = PNG
        .get_or_init(|| Regex::new(r"^data:image/png;base64,[A-Za-z0-9+/]+={0,2}$").expect("regex"))
        .clone();
    Schema::Str(vec![
        StrCheck::Max(65_536),
        StrCheck::Regex(
            regex,
            r"/^data:image\/png;base64,[A-Za-z0-9+/]+={0,2}$/".into(),
        ),
    ])
}

/// Validate one request JSON value; `system_input` selects `SystemInputRequest`.
///
/// # Errors
/// zod's issue list.
pub fn parse_request(
    value: &Value,
    system_input: bool,
) -> Result<Value, Vec<super::schema::Issue>> {
    if system_input {
        system_input_request().parse(value)
    } else {
        request().parse(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::experimental::cua::api::request_issue_message;
    use crate::experimental::cua::schema::issues_json;

    /// `{code, path, message, errors}` of a recorded zod issue list.
    fn schema(name: &str) -> Schema {
        match name {
            "Request" => request().clone(),
            "SystemInputRequest" => system_input_request().clone(),
            "AppResult" => app_result(),
            "NativeAppsResult" => native_apps_result(),
            "AppsResult" => apps_result(),
            "WindowsResult" => windows_result(),
            "StateResult" => state_result(),
            "ActionNamesResult" => action_names_result(),
            "ActionSchemaResult" => action_schema_result(),
            "NativeScreenshotResult" => native_screenshot_result(),
            "ScreenshotResult" => screenshot_result(),
            "CapabilitiesResult" => capabilities_result(),
            "ActionResult" => action_result(),
            "HoverResult" => hover_result(),
            "ShowResult" => show_result(),
            "ApplicationIcon" => application_icon(),
            other => panic!("unknown schema {other}"),
        }
    }

    // protocol_cases.jsonl: `safeParse` results and `requestIssueMessage` (api.ts)
    // (cases with Infinity/NaN inputs dropped: JSON cannot carry them)
    // recorded from the original protocol.ts with zod 4 in the checks copy.
    #[test]
    fn matches_the_recorded_zod_results() {
        let mut failures = Vec::new();
        let cases = include_str!("protocol_cases.jsonl");
        // 150 recorded rows minus the 4 whose inputs (Infinity, NaN) JSON cannot carry.
        assert_eq!(cases.lines().count(), 146, "fixture coverage");
        for (line, case) in cases.lines().enumerate() {
            let case: Value = serde_json::from_str(case).unwrap();
            let name = case["schema"].as_str().unwrap();
            let actual = match schema(name).parse(&case["input"]) {
                Ok(value) => json!({"ok": true, "value": value}),
                Err(issues) => json!({
                    "ok": false,
                    "issues": issues_json(&issues),
                    "message": request_issue_message(&issues, &[]),
                }),
            };
            let expected = if case["ok"] == true {
                json!({"ok": true, "value": case["value"]})
            } else {
                json!({"ok": false, "issues": case["issues"], "message": case["message"]})
            };
            if actual != expected {
                failures.push(format!(
                    "line {} {name} {}\n  expected {expected}\n  actual   {actual}",
                    line + 1,
                    case["input"]
                ));
            }
        }
        assert!(
            failures.is_empty(),
            "{} mismatches:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }

    // Recorded from zod 4 in the checks copy: length checks run on any value with a
    // `length`, after the type issue (origin `unknown` for objects).
    #[test]
    fn length_checks_follow_a_type_issue() {
        let input = json!({"method": "getApp", "params": {"selector": {"length": 0}}});
        let issues = issues_json(&request().parse(&input).unwrap_err());
        assert_eq!(
            issues,
            json!([
                {"expected": "string", "code": "invalid_type", "path": ["params", "selector"],
                 "message": "Invalid input: expected string, received object"},
                {"origin": "unknown", "code": "too_small", "minimum": 1, "inclusive": true,
                 "path": ["params", "selector"], "message": "Too small: expected unknown to be >=1"}
            ])
        );
        let input = json!({"method": "getApp", "params": {"selector": []}});
        let issues = issues_json(&request().parse(&input).unwrap_err());
        assert_eq!(
            issues[1]["message"],
            "Too small: expected array to have >=1 items"
        );
    }

    #[test]
    fn checks_canonical_base64() {
        assert!(canonical_base64("iVBORw0KGgo="));
        for text in ["iVBORw0KGgo", "QR==", "a b", "QQ-_", ""] {
            assert_eq!(canonical_base64(text), text.is_empty(), "{text}");
        }
    }
}
