//! Adapter for the product's `experimental::timeline::periods`, used only by this comparison.
#![forbid(unsafe_code)]
#![allow(dead_code)]

#[path = "@RUNTIME@/experimental/timeline/js_number.rs"]
mod js_number;
#[path = "@RUNTIME@/experimental/timeline/periods.rs"]
mod periods;
#[path = "@RUNTIME@/experimental/timeline/policy.rs"]
mod policy;

// Sliced from the product's `scalar_ops.rs` by the verify script.
@MINMAX@
@NUMBER_TEXT@

fn scalar_max(values: &[f64]) -> f64 {
    max(values)
}

fn scalar_min(values: &[f64]) -> f64 {
    min(values)
}

pub fn valid_report_periods(periods: Vec<f64>) -> Result<bool, String> {
    Ok(periods::valid_report_periods(&periods))
}

pub fn format_period(ms: f64) -> Result<String, String> {
    Ok(periods::format_period(ms))
}

pub fn format_duration(ms: f64) -> Result<String, String> {
    Ok(periods::format_duration(ms))
}
