//! JS number operations the Timeline formatting reads: `Math.round`, `toFixed`, `String(number)`.

/// `Math.round`: ties toward +∞, `-0` kept for (-0.5, -0].
pub fn js_round(n: f64) -> f64 {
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

/// `Number.prototype.toFixed(digits)` for `digits` in 0..=100: exact decimal value, ties to the
/// larger magnitude, `String(x)` from 1e21 on.
pub fn to_fixed(x: f64, digits: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.abs() >= 1e21 || x.is_infinite() {
        return super::number_text(x);
    }
    let negative = x < 0.0;
    // Rust prints the exact binary value with this many digits; 1100 covers every f64 fraction.
    let exact = format!("{:.1100}", x.abs());
    let (int, frac) = exact.split_once('.').unwrap_or((&exact, ""));
    let mut digits_out: Vec<u8> = int.bytes().chain(frac.bytes().take(digits)).collect();
    let rest = &frac.as_bytes()[digits.min(frac.len())..];
    let round_up = rest.first().is_some_and(|d| *d >= b'5');
    if round_up {
        let mut i = digits_out.len();
        loop {
            if i == 0 {
                digits_out.insert(0, b'1');
                break;
            }
            i -= 1;
            if digits_out[i] == b'9' {
                digits_out[i] = b'0';
            } else {
                digits_out[i] += 1;
                break;
            }
        }
    }
    let split = digits_out.len() - digits;
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    out.push_str(std::str::from_utf8(&digits_out[..split]).unwrap_or("0"));
    if digits > 0 {
        out.push('.');
        out.push_str(std::str::from_utf8(&digits_out[split..]).unwrap_or(""));
    }
    out
}
