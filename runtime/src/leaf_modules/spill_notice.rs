//! The persisted spill-policy notice (`packages/spill/spill-policy/src/notice.ts`): formatting
//! the notice appended to a retained preview, and recognizing one at the end of recorded text.
//! Text is UTF-16 code units so recognition indexes like the original.

use super::js_ops::{index_of, units};
use super::output_retention::{self as retention, Omitted};

const OPEN: &str = "(";
const CLOSE: &str = ")";
const LOCATION: &str = " Full formatted result stored at: ";
const GUIDANCE_SEPARATOR: &str = ". ";
const SEPARATOR: &str = "\n\n";

/// `formatSpillNotice`: `(<omission>[ Omitted <images> images.] Full formatted result stored
/// at: <locator>. <retrievalHint>)`.
pub fn format_spill_notice(
    omitted: Omitted,
    locator: &[u16],
    retrieval_hint: &[u16],
    images: f64,
) -> Vec<u16> {
    let mut out = units(OPEN);
    out.extend(units(&retention::describe_omitted(omitted, "bytes")));
    if images > 0.0 {
        out.extend(units(&format!(
            " Omitted {} images.",
            crate::scalar_ops::number_text(images)
        )));
    }
    out.extend(units(LOCATION));
    out.extend_from_slice(locator);
    out.extend(units(GUIDANCE_SEPARATOR));
    out.extend_from_slice(retrieval_hint);
    out.extend(units(CLOSE));
    out
}

fn is_digit(unit: u16) -> bool {
    (u16::from(b'0')..=u16::from(b'9')).contains(&unit)
}

/// A canonical decimal (`0`, or no leading zero) of a safe integer.
fn canonical_safe_count(digits: &[u16]) -> Option<f64> {
    if digits.is_empty() || !digits.iter().all(|&u| is_digit(u)) {
        return None;
    }
    if digits.len() > 1 && digits[0] == u16::from(b'0') {
        return None;
    }
    let value: f64 = String::from_utf16_lossy(digits).parse().ok()?;
    (value <= 9_007_199_254_740_991.0).then_some(value)
}

/// Whether `text` is the omission clause of a notice, optionally followed by an image count.
fn is_omission(mut text: &[u16]) -> bool {
    let images_suffix = units(" images.");
    let images_prefix = units(" Omitted ");
    if let Some(rest) = text.strip_suffix(images_suffix.as_slice()) {
        let digits_start = rest
            .iter()
            .rposition(|&u| !is_digit(u))
            .map_or(0, |i| i + 1);
        let digits = &rest[digits_start..];
        let head = &rest[..digits_start];
        if !digits.is_empty() && digits[0] != u16::from(b'0') && head.ends_with(&images_prefix) {
            if canonical_safe_count(digits).is_none() {
                return false;
            }
            text = &head[..head.len() - images_prefix.len()];
        }
    }
    if text == units(&retention::describe_omitted(Omitted::None, "bytes")).as_slice()
        || text == units(&retention::describe_omitted(Omitted::Unknown, "bytes")).as_slice()
    {
        return true;
    }
    let prefix = units("Omitted ");
    let suffix = units(" bytes.");
    if text.len() < prefix.len() + suffix.len()
        || !text.starts_with(&prefix)
        || !text.ends_with(&suffix)
    {
        return false;
    }
    match canonical_safe_count(&text[prefix.len()..text.len() - suffix.len()]) {
        Some(count) => {
            text == units(&retention::describe_omitted(Omitted::Exact(count), "bytes")).as_slice()
        }
        None => false,
    }
}

/// `hasSpillNotice`: whether a complete spill-policy notice occupies the end of the text.
pub fn has_spill_notice(text: &[u16]) -> bool {
    let close = units(CLOSE);
    let open = units(OPEN);
    let location_text = units(LOCATION);
    let guidance = units(GUIDANCE_SEPARATOR);
    let mut opener = units(SEPARATOR);
    opener.extend_from_slice(&open);
    if !text.ends_with(&close) {
        return false;
    }
    let mut start = 0;
    loop {
        let next = index_of(text, &opener, start);
        let end = next.unwrap_or(text.len() - close.len());
        let candidate = if start < end {
            &text[start..end]
        } else {
            &[][..]
        };
        let location = index_of(candidate, &location_text, open.len().min(candidate.len()))
            .filter(|_| candidate.len() >= open.len());
        let notice = location.filter(|&location| {
            candidate.starts_with(&open) && is_omission(&candidate[open.len()..location])
        });
        if let Some(location) = notice {
            return index_of(text, &guidance, start + location + location_text.len()).is_some();
        }
        match next {
            None => return false,
            Some(next) => start = next + units(SEPARATOR).len(),
        }
    }
}
