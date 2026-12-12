//! Adapter for the product module, used only by this comparison.
#![forbid(unsafe_code)]

pub mod scalar_ops {
    /// Use the JSON formatter's shortest round-tripping digits, then place the
    /// decimal point using ECMAScript's fixed/scientific notation thresholds.
    pub fn number_text(value: f64) -> String {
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
}

#[rustfmt::skip]
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/experimental/webworker_runtime/image_layout.rs"]
pub mod image_layout;
#[rustfmt::skip]
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/experimental/webworker_runtime/image_manifest.rs"]
pub mod image_manifest;

/// Port of `parseImageManifest` (`src/image-manifest.ts:68`).
pub fn parse_image_manifest(
    value: serde_json::Value,
    path: String,
) -> Result<serde_json::Value, String> {
    image_manifest::parse_image_manifest(&value, &path)
        .and_then(|m| serde_json::to_value(m).map_err(|e| e.to_string()))
}
