//! Adapter for the product's `experimental::timeline::periods`, used only by this comparison.
#![forbid(unsafe_code)]
#![allow(dead_code)]

#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/experimental/timeline/js_number.rs"]
mod js_number;
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/experimental/timeline/periods.rs"]
mod periods;
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/experimental/timeline/policy.rs"]
mod policy;

// Sliced from the product's `scalar_ops.rs` by the verify script.
fn min(values: &[f64]) -> f64 {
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

fn max(values: &[f64]) -> f64 {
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


fn number_text(value: f64) -> String {
    if !value.is_finite() {
        return if value.is_nan() {
            "NaN"
        } else if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
        .into();
    }
    if value == 0.0 {
        return "0".into();
    }
    let decimal = serde_json::Number::from_f64(value.abs())
        .expect("finite")
        .to_string();
    let (mantissa, exponent) = decimal
        .split_once('e')
        .map_or((decimal.as_str(), 0), |(s, p)| {
            (s, p.parse::<i32>().expect("decimal exponent"))
        });
    let mut point = mantissa.find('.').unwrap_or(mantissa.len()) as i32 + exponent;
    let all = mantissa.replace('.', "");
    let significant = all.trim_start_matches('0');
    point -= (all.len() - significant.len()) as i32;
    let digits = significant.trim_end_matches('0');
    let mut out = if value.is_sign_negative() {
        String::from("-")
    } else {
        String::new()
    };
    if point <= -6 || point > 21 {
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push_str(&format!("e{:+}", point - 1));
    } else if point <= 0 {
        out.push_str("0.");
        out.push_str(&"0".repeat((-point) as usize));
        out.push_str(digits);
    } else if (point as usize) >= digits.len() {
        out.push_str(digits);
        out.push_str(&"0".repeat(point as usize - digits.len()));
    } else {
        out.push_str(&digits[..point as usize]);
        out.push('.');
        out.push_str(&digits[point as usize..]);
    }
    out
}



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
