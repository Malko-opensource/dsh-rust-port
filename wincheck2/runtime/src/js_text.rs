// JavaScript stores UTF-16 code units. Raw JSON lets workspace paths and titles
// retain an unpaired surrogate on Windows without altering the upstream format.
use serde_json::value::RawValue;

pub(crate) fn host_locale() -> String {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
        let mut name = [0u16; 85];
        let count = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), name.len() as i32) };
        if count > 1 {
            return String::from_utf16_lossy(&name[..count as usize - 1]);
        }
    }
    sys_locale::get_locale().unwrap_or_else(|| "en-US".into())
}

pub(crate) fn collator(locale: &str) -> Result<icu_collator::CollatorBorrowed<'static>, String> {
    // V8 substitutes en-US for the C/POSIX host locale.
    let locale = if matches!(locale, "C" | "POSIX" | "en-US-POSIX") {
        "en-US"
    } else {
        locale
    };
    let locale: icu_locale::Locale = locale
        .parse()
        .unwrap_or_else(|_| icu_locale::locale!("en-US").into());
    icu_collator::Collator::try_new(locale.into(), Default::default())
        .map_err(|error| error.to_string())
}

pub fn to_json(units: &[u16]) -> Result<Box<RawValue>, serde_json::Error> {
    let mut quoted = String::from("\"");
    for item in char::decode_utf16(units.iter().copied()) {
        match item {
            Ok('"') => quoted.push_str("\\\""),
            Ok('\\') => quoted.push_str("\\\\"),
            Ok('\n') => quoted.push_str("\\n"),
            Ok('\r') => quoted.push_str("\\r"),
            Ok('\t') => quoted.push_str("\\t"),
            Ok('\u{8}') => quoted.push_str("\\b"),
            Ok('\u{c}') => quoted.push_str("\\f"),
            Ok(c) if c >= ' ' => quoted.push(c),
            Ok(c) => quoted.push_str(&format!("\\u{:04x}", c as u32)),
            Err(error) => quoted.push_str(&format!("\\u{:04x}", error.unpaired_surrogate())),
        }
    }
    quoted.push('"');
    RawValue::from_string(quoted)
}

pub fn from_json(raw: &RawValue) -> Result<Vec<u16>, String> {
    prefix_from_json(raw, usize::MAX).map(|(text, _)| text)
}

pub(crate) fn prefix_from_json(raw: &RawValue, limit: usize) -> Result<(Vec<u16>, bool), String> {
    let body = raw
        .get()
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .ok_or_else(|| "Workspace text is not a JSON string".to_string())?;
    let mut chars = body.chars();
    let mut units = Vec::new();
    while let Some(ch) = chars.next() {
        if units.len() == limit {
            return Ok((units, true));
        }
        if ch != '\\' {
            let mut pair = [0; 2];
            let encoded = ch.encode_utf16(&mut pair);
            let count = encoded.len().min(limit - units.len());
            units.extend_from_slice(&encoded[..count]);
            if count < encoded.len() {
                return Ok((units, true));
            }
            continue;
        }
        let escaped = chars.next().ok_or("Incomplete JSON escape")?;
        let unit = match escaped {
            '"' | '\\' | '/' => escaped as u16,
            'b' => 8,
            'f' => 12,
            'n' => 10,
            'r' => 13,
            't' => 9,
            'u' => {
                let mut value = 0;
                for _ in 0..4 {
                    let digit = chars
                        .next()
                        .and_then(|c| c.to_digit(16))
                        .ok_or("Invalid JSON unicode escape")?;
                    value = value * 16 + digit as u16;
                }
                value
            }
            _ => return Err("Invalid JSON escape".into()),
        };
        units.push(unit);
    }
    Ok((units, false))
}

pub(crate) fn space(c: &u16) -> bool {
    matches!(c, 0x0009..=0x000d | 0x0020 | 0x00a0 | 0x1680 | 0x2000..=0x200a
        | 0x2028 | 0x2029 | 0x202f | 0x205f | 0x3000 | 0xfeff)
}

pub(crate) fn space_char(character: char) -> bool {
    u16::try_from(u32::from(character)).is_ok_and(|word| space(&word))
}

pub fn trim(units: &[u16]) -> &[u16] {
    trim_end(trim_start(units))
}

pub fn trim_start(units: &[u16]) -> &[u16] {
    let start = units.iter().position(|c| !space(c)).unwrap_or(units.len());
    &units[start..]
}

pub fn trim_end(units: &[u16]) -> &[u16] {
    let end = units.iter().rposition(|c| !space(c)).map_or(0, |i| i + 1);
    &units[..end]
}
