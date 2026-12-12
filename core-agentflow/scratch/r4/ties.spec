<<<<
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let k = digits.len() as i64;
    let n = exponent.parse::<i64>().expect("exponent") + 1;
====
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let n = exponent.parse::<i64>().expect("exponent") + 1;
    let digits = ties_to_even(value.abs(), digits, n);
    let k = digits.len() as i64;
>>>>
<<<<
/// An array-index key (`CanonicalNumericIndexString` below 2^32 - 1), which
====
/// Number::toString step 5: of two shortest digit strings equally close to
/// the value, the even one. Rust's shortest formatting rounds such a tie
/// up (78125 / 2^17 prints `…063`; JavaScript prints `…062`).
fn ties_to_even(x: f64, digits: String, n: i64) -> String {
    let exact = format!("{x:.800e}");
    let Some((mantissa, exponent)) = exact.split_once('e') else {
        return digits;
    };
    let exact_digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exact_digits = exact_digits.trim_end_matches('0');
    let k = digits.len();
    let tie = exponent.parse::<i64>().ok().map(|exponent| exponent + 1) == Some(n)
        && exact_digits.len() == k + 1
        && exact_digits.ends_with('5');
    let Some(lower) = tie.then(|| exact_digits[..k].parse::<u64>().ok()).flatten() else {
        return digits;
    };
    let even = if lower % 2 == 0 { lower } else { lower + 1 };
    let text = even.to_string();
    let round_trips = text.len() == k
        && format!("{text}e{}", n - k as i64).parse::<f64>().ok() == Some(x);
    if round_trips {
        text.trim_end_matches('0').to_owned()
    } else {
        digits
    }
}

/// An array-index key (`CanonicalNumericIndexString` below 2^32 - 1), which
>>>>
