//! Port of `src/coordinates.ts`: agent-owned mapping from observed screenshot
//! pixels or integer thousandths to native window coordinates.

use std::collections::HashMap;

use serde_json::{Map, Value};

use super::native_error::NativeError;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    width: f64,
    height: f64,
    image: Option<(f64, f64)>,
}

/// A window record as observed (`CuaWindowInfo`): only the id and size matter here.
#[derive(Clone, Debug, PartialEq)]
pub struct ObservedWindow {
    pub window_id: String,
    pub width: f64,
    pub height: f64,
}

/// Tracks only the current window geometry and last successfully prepared screenshot.
#[derive(Default, Debug)]
pub struct CuaCoordinates {
    applications: HashMap<String, HashMap<String, Frame>>,
}

/// JSON number as `JSON.stringify` writes it: integral values without a fraction.
pub fn js_number(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        Value::from(value as i64)
    } else {
        serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number)
    }
}

impl CuaCoordinates {
    pub fn new() -> Self {
        Self::default()
    }

    /// Invalidate screenshot mappings when a window closes or changes size.
    /// `window_id` scopes the observation; `None` is a complete inventory.
    pub fn observe(
        &mut self,
        app_handle: &str,
        windows: &[ObservedWindow],
        window_id: Option<&str>,
    ) {
        let previous = self.applications.get(app_handle);
        let mut current: HashMap<String, Frame> = match (window_id, previous) {
            (Some(_), Some(previous)) => previous.clone(),
            _ => HashMap::new(),
        };
        if let Some(window_id) = window_id {
            if !windows.iter().any(|w| w.window_id == window_id) {
                current.remove(window_id);
            }
        }
        for window in windows {
            let old = previous.and_then(|p| p.get(&window.window_id));
            let frame = match old {
                Some(old) if old.width == window.width && old.height == window.height => *old,
                _ => Frame {
                    width: window.width,
                    height: window.height,
                    image: None,
                },
            };
            current.insert(window.window_id.clone(), frame);
        }
        self.applications.insert(app_handle.to_owned(), current);
    }

    /// Bind the exact image delivered to the model to its native window size.
    pub fn screenshot(
        &mut self,
        app_handle: &str,
        window_id: &str,
        bounds: (f64, f64),
        image: (f64, f64),
    ) {
        self.applications
            .entry(app_handle.to_owned())
            .or_default()
            .insert(
                window_id.to_owned(),
                Frame {
                    width: bounds.0,
                    height: bounds.1,
                    image: Some(image),
                },
            );
    }

    /// Convert admitted coordinate arguments once, before native dispatch.
    /// `params` is the operation's params object, already checked by the schema.
    ///
    /// # Errors
    /// `STALE_SNAPSHOT`, `SCREENSHOT_REQUIRED` and `INVALID_ARGUMENT` as the original.
    pub fn parameters(
        &self,
        params: &Map<String, Value>,
    ) -> Result<Map<String, Value>, NativeError> {
        let mut native = params.clone();
        if !params.contains_key("x") && !params.contains_key("fromX") {
            return Ok(native);
        }
        let frame = params
            .get("appHandle")
            .and_then(Value::as_str)
            .and_then(|handle| self.applications.get(handle))
            .and_then(|frames| frames.get(params.get("windowId").and_then(Value::as_str)?))
            .filter(|frame| frame.width > 0.0 && frame.height > 0.0)
            .ok_or_else(|| {
                NativeError::new(
                    "STALE_SNAPSHOT",
                    "Read fresh window state before coordinate input",
                )
            })?;
        let relative = params.get("relative") == Some(&Value::Bool(true));
        if !relative && frame.image.is_none() {
            return Err(NativeError::new(
                "SCREENSHOT_REQUIRED",
                "Take a fresh screenshot before using absolute pixel coordinates",
            ));
        }
        let convert = |key: &str, width_axis: bool| -> Result<Value, NativeError> {
            let value = params.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN);
            let size = if width_axis {
                frame.width
            } else {
                frame.height
            };
            let pixels = frame
                .image
                .map_or(size, |(w, h)| if width_axis { w } else { h });
            if relative {
                let scaled = value / 1000.0 * size;
                let limit = crate::scalar_ops::max(&[0.0, size - 1.0]);
                return Ok(js_number(crate::scalar_ops::min(&[scaled, limit])));
            }
            if value >= pixels {
                return Err(NativeError::new(
                    "INVALID_ARGUMENT",
                    "Coordinate is outside the latest screenshot",
                ));
            }
            Ok(js_number(value * size / pixels))
        };
        native.shift_remove("relative");
        if params.contains_key("x") {
            native.insert("x".into(), convert("x", true)?);
            native.insert("y".into(), convert("y", false)?);
        } else {
            native.insert("fromX".into(), convert("fromX", true)?);
            native.insert("fromY".into(), convert("fromY", false)?);
            native.insert("toX".into(), convert("toX", true)?);
            native.insert("toY".into(), convert("toY", false)?);
        }
        Ok(native)
    }
}

#[cfg(test)]
mod tests {
    // Translated from tests/coordinates.spec.ts.
    use super::*;
    use serde_json::json;

    const HANDLE: &str = "app";

    fn window(width: f64, height: f64) -> ObservedWindow {
        ObservedWindow {
            window_id: "7".into(),
            width,
            height,
        }
    }

    fn call(params: Value) -> Map<String, Value> {
        let mut base = json!({"appHandle": HANDLE, "windowId": "7"})
            .as_object()
            .unwrap()
            .clone();
        for (key, value) in params.as_object().unwrap() {
            base.insert(key.clone(), value.clone());
        }
        base
    }

    fn xy(map: &Map<String, Value>) -> (f64, f64) {
        (map["x"].as_f64().unwrap(), map["y"].as_f64().unwrap())
    }

    #[test]
    fn keeps_distinct_windows_independently_mapped_and_invalidated() {
        let mut c = CuaCoordinates::new();
        c.screenshot(HANDLE, "window-main", (640.0, 480.0), (640.0, 480.0));
        c.screenshot(HANDLE, "window-secondary", (1280.0, 960.0), (640.0, 480.0));
        assert_eq!(
            xy(&c
                .parameters(&call(json!({"windowId": "window-main", "x": 10, "y": 20})))
                .unwrap()),
            (10.0, 20.0)
        );
        assert_eq!(
            xy(&c
                .parameters(&call(
                    json!({"windowId": "window-secondary", "x": 10, "y": 20})
                ))
                .unwrap()),
            (20.0, 40.0)
        );
        c.observe(HANDLE, &[], Some("window-main"));
        assert_eq!(
            c.parameters(&call(json!({"windowId": "window-main", "x": 10, "y": 20})))
                .unwrap_err()
                .code,
            "STALE_SNAPSHOT"
        );
        assert_eq!(
            xy(&c
                .parameters(&call(
                    json!({"windowId": "window-secondary", "x": 10, "y": 20})
                ))
                .unwrap()),
            (20.0, 40.0)
        );
    }

    #[test]
    fn maps_retina_and_downscaled_pixels_to_the_same_point() {
        let mut c = CuaCoordinates::new();
        for (w, h) in [(1280.0, 960.0), (320.0, 240.0)] {
            c.screenshot(HANDLE, "7", (640.0, 480.0), (w, h));
            assert_eq!(
                xy(&c
                    .parameters(&call(json!({"x": w / 2.0, "y": h / 4.0})))
                    .unwrap()),
                (320.0, 120.0)
            );
        }
    }

    #[test]
    fn preserves_thousandth_scaling_across_resolutions() {
        let mut c = CuaCoordinates::new();
        c.observe(HANDLE, &[window(1200.0, 900.0)], None);
        let check = |c: &CuaCoordinates| {
            assert_eq!(
                xy(&c
                    .parameters(&call(json!({"relative": true, "x": 500, "y": 250})))
                    .unwrap()),
                (600.0, 225.0)
            );
            assert_eq!(
                xy(&c
                    .parameters(&call(json!({"relative": true, "x": 999, "y": 999})))
                    .unwrap()),
                (1198.8, 899.0)
            );
            assert_eq!(
                xy(&c
                    .parameters(&call(json!({"relative": true, "x": 0, "y": 0})))
                    .unwrap()),
                (0.0, 0.0)
            );
        };
        check(&c);
        for image in [(2400.0, 1800.0), (300.0, 225.0)] {
            c.screenshot(HANDLE, "7", (1200.0, 900.0), image);
            check(&c);
        }
    }

    #[test]
    fn maps_relative_drag_endpoints_and_clamps_one_point_windows() {
        let mut c = CuaCoordinates::new();
        c.observe(HANDLE, &[window(1200.0, 900.0)], None);
        let out = c
            .parameters(&call(
                json!({"fromX": 0, "fromY": 250, "toX": 999, "toY": 500, "relative": true}),
            ))
            .unwrap();
        assert_eq!(
            Value::Object(out),
            json!({"appHandle": HANDLE, "windowId": "7", "fromX": 0, "fromY": 225, "toX": 1198.8, "toY": 450})
        );
        c.observe(HANDLE, &[window(1.0, 1.0)], None);
        assert_eq!(
            xy(&c
                .parameters(&call(json!({"x": 999, "y": 999, "relative": true})))
                .unwrap()),
            (0.0, 0.0)
        );
    }

    #[test]
    fn maps_both_drag_endpoints_and_keeps_options() {
        let mut c = CuaCoordinates::new();
        c.screenshot(HANDLE, "7", (640.0, 480.0), (1280.0, 960.0));
        let out = c
            .parameters(&call(
                json!({"fromX": 320, "fromY": 240, "toX": 640, "toY": 480, "relative": false,
            "snapshotId": "snapshot", "mouseButton": "right", "modifiers": ["shift"]}),
            ))
            .unwrap();
        assert_eq!(
            Value::Object(out),
            json!({"appHandle": HANDLE, "windowId": "7", "fromX": 160, "fromY": 120, "toX": 320, "toY": 240,
            "snapshotId": "snapshot", "mouseButton": "right", "modifiers": ["shift"]})
        );
    }

    #[test]
    fn requires_new_image_after_resize_or_close() {
        let mut c = CuaCoordinates::new();
        c.screenshot(HANDLE, "7", (640.0, 480.0), (1280.0, 960.0));
        let request = call(json!({"x": 640, "y": 480}));
        c.observe(HANDLE, &[window(640.0, 480.0)], None);
        assert_eq!(xy(&c.parameters(&request).unwrap()), (320.0, 240.0));
        c.observe(HANDLE, &[window(800.0, 600.0)], None);
        assert_eq!(
            c.parameters(&request).unwrap_err().code,
            "SCREENSHOT_REQUIRED"
        );
        assert_eq!(
            xy(&c
                .parameters(&call(json!({"x": 999, "y": 999, "relative": true})))
                .unwrap()),
            (799.0, 599.0)
        );
        c.observe(HANDLE, &[], None);
        assert_eq!(c.parameters(&request).unwrap_err().code, "STALE_SNAPSHOT");
    }

    #[test]
    fn rejects_unobserved_empty_and_out_of_image_targets() {
        let mut c = CuaCoordinates::new();
        assert_eq!(
            c.parameters(&call(json!({"x": 1, "y": 1})))
                .unwrap_err()
                .code,
            "STALE_SNAPSHOT"
        );
        c.observe(HANDLE, &[window(0.0, 480.0)], None);
        assert_eq!(
            c.parameters(&call(json!({"x": 0, "y": 0, "relative": true})))
                .unwrap_err()
                .code,
            "STALE_SNAPSHOT"
        );
        c.observe(HANDLE, &[window(640.0, 0.0)], None);
        assert_eq!(
            c.parameters(&call(json!({"x": 0, "y": 0, "relative": true})))
                .unwrap_err()
                .code,
            "STALE_SNAPSHOT"
        );
        c.screenshot(HANDLE, "7", (640.0, 480.0), (320.0, 240.0));
        for (x, y) in [(320, 0), (0, 240)] {
            let error = c.parameters(&call(json!({"x": x, "y": y}))).unwrap_err();
            assert_eq!(
                error.message,
                "INVALID_ARGUMENT: Coordinate is outside the latest screenshot"
            );
        }
    }

    #[test]
    fn leaves_element_actions_unchanged_and_scopes_observations() {
        let mut c = CuaCoordinates::new();
        c.observe(HANDLE, &[window(640.0, 480.0)], None);
        c.screenshot(HANDLE, "7", (640.0, 480.0), (1280.0, 960.0));
        c.screenshot("other", "7", (100.0, 100.0), (100.0, 100.0));
        assert_eq!(
            xy(&c.parameters(&call(json!({"x": 640, "y": 480}))).unwrap()),
            (320.0, 240.0)
        );
        let element = json!({"appHandle": HANDLE, "snapshotId": "s", "elementId": "2"})
            .as_object()
            .unwrap()
            .clone();
        assert_eq!(c.parameters(&element).unwrap(), element);

        let mut c = CuaCoordinates::new();
        c.screenshot(HANDLE, "7", (640.0, 480.0), (1280.0, 960.0));
        c.observe(
            HANDLE,
            &[ObservedWindow {
                window_id: "8".into(),
                width: 640.0,
                height: 480.0,
            }],
            Some("8"),
        );
        assert_eq!(
            xy(&c.parameters(&call(json!({"x": 640, "y": 480}))).unwrap()),
            (320.0, 240.0)
        );
        c.observe(HANDLE, &[], Some("8"));
        assert_eq!(
            xy(&c.parameters(&call(json!({"x": 640, "y": 480}))).unwrap()),
            (320.0, 240.0)
        );
        c.observe(HANDLE, &[], Some("7"));
        assert_eq!(
            c.parameters(&call(json!({"x": 0, "y": 0})))
                .unwrap_err()
                .code,
            "STALE_SNAPSHOT"
        );
    }
}
