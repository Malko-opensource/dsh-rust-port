//! `src/host/validation.ts`: renderer viewports entering the Host, bounded
//! before native allocation. Unknown keys are dropped as zod does; refusals
//! name the first failing field rather than zod's issue list.

use serde_json::Value;

use super::types::FrameForwardingViewport;

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn natural(value: Option<&Value>, max: f64, min: f64) -> Option<f64> {
    let number = value?.as_f64()?;
    (number.fract() == 0.0 && number >= min && number <= max).then_some(number)
}

/// `parseFrameForwardingViewport`.
///
/// # Errors
/// The first field outside its bounds.
pub fn parse_frame_forwarding_viewport(value: &Value) -> Result<FrameForwardingViewport, String> {
    let object = value
        .as_object()
        .ok_or("Invalid viewport: expected object")?;
    let version =
        natural(object.get("version"), MAX_SAFE_INTEGER, 0.0).ok_or("Invalid viewport: version")?;
    let width = natural(object.get("width"), 16384.0, 1.0).ok_or("Invalid viewport: width")?;
    let height = natural(object.get("height"), 16384.0, 1.0).ok_or("Invalid viewport: height")?;
    let device_scale_factor = object
        .get("deviceScaleFactor")
        .and_then(Value::as_f64)
        .filter(|f| *f > 0.0 && *f <= 16.0)
        .ok_or("Invalid viewport: deviceScaleFactor")?;
    let visible = object
        .get("visible")
        .and_then(Value::as_bool)
        .ok_or("Invalid viewport: visible")?;
    Ok(FrameForwardingViewport {
        version: version as u64,
        width: width as u32,
        height: height as u32,
        device_scale_factor,
        visible,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn bounds_viewports_before_allocation() {
        let ok = parse_frame_forwarding_viewport(
            &json!({"version": 0, "width": 16384, "height": 1, "deviceScaleFactor": 16, "visible": false, "extra": 1}),
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(ok).unwrap(),
            json!({"version": 0, "width": 16384, "height": 1, "deviceScaleFactor": 16.0, "visible": false})
        );
        for bad in [
            json!({"version": -1, "width": 1, "height": 1, "deviceScaleFactor": 1, "visible": true}),
            json!({"version": 1.5, "width": 1, "height": 1, "deviceScaleFactor": 1, "visible": true}),
            json!({"version": 1, "width": 0, "height": 1, "deviceScaleFactor": 1, "visible": true}),
            json!({"version": 1, "width": 1, "height": 16385, "deviceScaleFactor": 1, "visible": true}),
            json!({"version": 1, "width": 1, "height": 1, "deviceScaleFactor": 0, "visible": true}),
            json!({"version": 1, "width": 1, "height": 1, "deviceScaleFactor": 16.5, "visible": true}),
            json!({"version": 1, "width": 1, "height": 1, "deviceScaleFactor": 1, "visible": "yes"}),
            json!([]),
        ] {
            assert!(parse_frame_forwarding_viewport(&bad).is_err(), "{bad}");
        }
    }
}
