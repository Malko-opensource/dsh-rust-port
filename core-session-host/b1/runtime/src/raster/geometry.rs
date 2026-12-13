#![allow(unused_parens)]
use super::{Dimensions,js_min,js_max,js_round};
pub fn request_image_dimensions(v_width: f64, v_height: f64, v_max_pixels: f64, v_max_width: Option<f64>, v_max_height: Option<f64>) -> Dimensions {
let v_max_width = v_max_width.unwrap_or(f64::INFINITY);
let v_max_height = v_max_height.unwrap_or(f64::INFINITY);
let v_scale = js_min(js_min(js_min(1_f64, ((v_max_pixels / ((v_width * v_height)))).sqrt()), (v_max_width / v_width)), (v_max_height / v_height));
if (v_scale == 1_f64) { return Dimensions { width: v_width, height: v_height }; }
if (v_width >= v_height) {
let mut v_projected_width = js_max(1_f64, ((v_width * v_scale)).floor());
let mut v_projected_height = js_max(1_f64, js_round(((v_projected_width * v_height) / v_width)));
while (((v_projected_width * v_projected_height) > v_max_pixels) && (v_projected_width > 1_f64)) {
v_projected_width -= 1_f64;
v_projected_height = js_max(1_f64, js_round(((v_projected_width * v_height) / v_width)));
}
return Dimensions { width: v_projected_width, height: v_projected_height };
}
let mut v_projected_height = js_max(1_f64, ((v_height * v_scale)).floor());
let mut v_projected_width = js_max(1_f64, js_round(((v_projected_height * v_width) / v_height)));
while (((v_projected_width * v_projected_height) > v_max_pixels) && (v_projected_height > 1_f64)) {
v_projected_height -= 1_f64;
v_projected_width = js_max(1_f64, js_round(((v_projected_height * v_width) / v_height)));
}
return Dimensions { width: v_projected_width, height: v_projected_height };
}
pub fn long_edge_dimensions(v_width: f64, v_height: f64, v_long_edge: f64) -> Dimensions {
if (v_long_edge >= js_max(v_width, v_height)) { return Dimensions { width: v_width, height: v_height }; }
return if (v_width >= v_height) { Dimensions { width: v_long_edge, height: js_max(1_f64, js_round(((v_long_edge * v_height) / v_width))) } } else { Dimensions { width: js_max(1_f64, js_round(((v_long_edge * v_width) / v_height))), height: v_long_edge } };
}
