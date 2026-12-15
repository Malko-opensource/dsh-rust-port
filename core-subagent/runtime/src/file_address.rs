use crate::file_address_contract::{ABSOLUTE, PREFIX, SESSION};
use crate::wire::WireText;
pub use crate::wire_records::port_file_address_4d0ea3dab377::T_FileAddress as FileAddress;

const SLASH: u16 = b'/' as u16;

// encodeURIComponent leaves these ASCII bytes intact. The upstream segment helper also restores ':'.
fn encode(segment: &str) -> String {
    const HEX: &[u8] = b"0123456789ABCDEF";
    let mut out = String::new();
    for &b in segment.as_bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'():".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.push(char::from(HEX[(b >> 4) as usize]));
            out.push(char::from(HEX[(b & 15) as usize]));
        }
    }
    out
}

fn as_string(text: &[u16]) -> Result<String, &'static str> {
    String::from_utf16(text).map_err(|_| "URI malformed")
}

fn encode_path(normal: &str) -> String {
    normal.split('/').map(encode).collect::<Vec<_>>().join("/")
}

pub fn session_file_address(session_id: &[u16], path: &[u16]) -> Result<String, &'static str> {
    let normalized = as_string(path)?.replace('\\', "/");
    Ok(format!(
        "{PREFIX}{SESSION}/{}/{}",
        encode(&as_string(session_id)?),
        encode_path(normalized.trim_start_matches("./"))
    ))
}
pub fn absolute_file_address(path: &[u16]) -> Result<String, &'static str> {
    let normalized = as_string(path)?.replace('\\', "/");
    let unc = if normalized.starts_with("//") {
        "/"
    } else {
        ""
    };
    Ok(format!(
        "{PREFIX}{ABSOLUTE}/{unc}{}",
        encode_path(normalized.trim_start_matches('/'))
    ))
}

fn hex(unit: u16) -> Option<u8> {
    let byte = u8::try_from(unit).ok()?;
    char::from(byte).to_digit(16).map(|n| n as u8)
}

fn decode(units: &[u16]) -> Option<Vec<u16>> {
    let mut result = Vec::with_capacity(units.len());
    let mut pos = 0;
    while pos < units.len() {
        if units[pos] != b'%' as u16 {
            result.push(units[pos]);
            pos += 1;
            continue;
        }
        let mut bytes = Vec::new();
        while units.get(pos) == Some(&(b'%' as u16)) {
            bytes.push((hex(*units.get(pos + 1)?)? << 4) | hex(*units.get(pos + 2)?)?);
            pos += 3;
        }
        result.extend(std::str::from_utf8(&bytes).ok()?.encode_utf16());
    }
    Some(result)
}

fn decode_path(path: &[u16]) -> Option<Vec<u16>> {
    let mut value = Vec::new();
    for (i, segment) in path.split(|c| *c == SLASH).enumerate() {
        if i > 0 {
            value.push(SLASH);
        }
        value.extend(decode(segment)?);
    }
    Some(value)
}

fn split_head(path: &[u16]) -> Option<(&[u16], &[u16])> {
    let next = path.iter().position(|c| *c == SLASH)?;
    Some((&path[..next], &path[next + 1..]))
}

pub fn parse_file_address(input: &[u16]) -> Option<FileAddress> {
    let rest = input.get(PREFIX.len()..).filter(|_| {
        input[..PREFIX.len()]
            .iter()
            .copied()
            .eq(PREFIX.encode_utf16())
    })?;
    let end = rest
        .iter()
        .position(|&c| c == b'#' as u16 || c == b'?' as u16)
        .unwrap_or(rest.len());
    let (scope, body) = split_head(&rest[..end])?;
    if scope.iter().copied().eq(SESSION.encode_utf16()) {
        let (id, path) = split_head(body)?;
        if id.is_empty() {
            return None;
        }
        return Some(FileAddress::from_session(
            WireText(decode(id)?),
            WireText(decode_path(path)?),
        ));
    }
    if !scope.iter().copied().eq(ABSOLUTE.encode_utf16()) {
        return None;
    }
    let unc = body.first() == Some(&SLASH);
    let body = if unc { &body[1..] } else { body };
    let first = decode(body.split(|&c| c == SLASH).next()?)?;
    if first.is_empty() {
        return None;
    }
    let drive = matches!(first.as_slice(), [65..=90 | 97..=122, 58]);
    let mut path = if unc {
        vec![SLASH, SLASH]
    } else if drive {
        vec![]
    } else {
        vec![SLASH]
    };
    path.extend(decode_path(body)?);
    Some(FileAddress::from_absolute(WireText(path)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn text(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }
    #[test]
    fn session_ids_and_segments_round_trip_without_resolving_traversal() {
        let input = session_file_address(&text("s/中"), &text("././../a\\b+#?.ts")).unwrap();
        assert_eq!(
            input,
            "dsh-resource://file/session/s%2F%E4%B8%AD/../a/b%2B%23%3F.ts"
        );
        let Some(FileAddress::V0(r)) = parse_file_address(&text(&(input + "?view=x"))) else {
            panic!()
        };
        assert_eq!(r.f_sessionId.0, text("s/中"));
        assert_eq!(r.f_path.0, text("../a/b+#?.ts"));
        assert!(session_file_address(&[0xd800], &[]).is_err());
        for invalid in [
            "session/s",
            "session//x",
            "absolute//",
            "session/s/%FF",
            "session/s/%E0%80%80",
        ] {
            assert!(parse_file_address(&text(&(PREFIX.to_owned() + invalid))).is_none());
        }
    }
    #[test]
    fn drives_unc_and_posix_take_distinct_paths() {
        for value in [r"\\server\share\x.ts", "C:/x y", "/a/b"] {
            let input = absolute_file_address(&text(value)).unwrap();
            let Some(FileAddress::V1(r)) = parse_file_address(&text(&input)) else {
                panic!()
            };
            assert_eq!(r.f_path.0, text(&value.replace('\\', "/")));
        }
    }
}
