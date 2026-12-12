//! Adapter for the generated product code, used only by this comparison.
#![forbid(unsafe_code)]
use serde_json::Value;

mod scalar_ops {
    pub fn min(values: &[f64]) -> f64 {
        let mut result = f64::INFINITY;
        for &value in values {
            if value.is_nan() {
                return value;
            }
            if value < result || value == 0.0 && result == 0.0 && value.is_sign_negative() {
                result = value;
            }
        }
        result
    }

    pub fn max(values: &[f64]) -> f64 {
        let mut result = f64::NEG_INFINITY;
        for &value in values {
            if value.is_nan() {
                return value;
            }
            if value > result || value == 0.0 && result == 0.0 && value.is_sign_positive() {
                result = value;
            }
        }
        result
    }
}
#[derive(Copy, Clone, Debug)]
pub struct Dimensions {
    pub width: f64,
    pub height: f64,
}
fn js_min(a: f64, b: f64) -> f64 {
    scalar_ops::min(&[a, b])
}
fn js_max(a: f64, b: f64) -> f64 {
    scalar_ops::max(&[a, b])
}
fn js_round(n: f64) -> f64 {
    if !n.is_finite() || n == 0.0 {
        return n;
    }
    if n < 0.0 && n >= -0.5 {
        return -0.0;
    }
    let floor = n.floor();
    if n - floor < 0.5 {
        floor
    } else {
        floor + 1.0
    }
}

#[rustfmt::skip]
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/raster/geometry.rs"]
mod geometry;

pub fn request_image_dimensions(
    width: f64,
    height: f64,
    max_pixels: f64,
    max_width: Option<Value>,
    max_height: Option<Value>,
) -> Result<Value, String> {
    let size = geometry::request_image_dimensions(
        width,
        height,
        max_pixels,
        max_width.and_then(|value| value.as_f64()),
        max_height.and_then(|value| value.as_f64()),
    );
    Ok(serde_json::json!({ "width": size.width, "height": size.height }))
}

pub fn long_edge_dimensions(width: f64, height: f64, long_edge: f64) -> Result<Value, String> {
    let size = geometry::long_edge_dimensions(width, height, long_edge);
    Ok(serde_json::json!({ "width": size.width, "height": size.height }))
}
