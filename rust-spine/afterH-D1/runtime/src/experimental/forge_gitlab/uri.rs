//! `encodeURIComponent` and `decodeURIComponent` of ECMAScript. Self-contained.

/// `encodeURIComponent`: UTF-8 percent-encoding of everything but `A-Za-z0-9-_.!~*'()`.
pub fn encode_uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn hex(pair: &[u8]) -> Option<u8> {
    let text = std::str::from_utf8(pair).ok()?;
    if text.len() != 2 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u8::from_str_radix(text, 16).ok()
}

/// `decodeURIComponent`, or `None` where it throws `URIError`.
pub fn decode_uri_component(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'%' {
            let c = text[i..].chars().next()?;
            out.push(c);
            i += c.len_utf8();
            continue;
        }
        let lead = hex(bytes.get(i + 1..i + 3)?)?;
        i += 3;
        if lead < 0x80 {
            out.push(lead as char);
            continue;
        }
        let n = match lead {
            0xC0..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF7 => 4,
            _ => return None,
        };
        let mut sequence = vec![lead];
        for _ in 1..n {
            if bytes.get(i) != Some(&b'%') {
                return None;
            }
            let b = hex(bytes.get(i + 1..i + 3)?)?;
            if b & 0xC0 != 0x80 {
                return None;
            }
            sequence.push(b);
            i += 3;
        }
        out.push_str(std::str::from_utf8(&sequence).ok()?);
    }
    Some(out)
}
