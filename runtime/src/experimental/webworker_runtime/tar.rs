//! Port of `src/storage/tar.ts`: the plain-ustar subset the VFS image uses.
//!
//! Entry order is the caller's: the original iterates `Object.entries`, so a
//! caller translating a JavaScript record must pass array-index keys first in
//! ascending order (see [`js_record_order`]).

const BLOCK: usize = 512;

/// One archive entry; a directory carries empty bytes and a trailing-slash name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TarEntry<'a> {
    pub name: String,
    pub bytes: &'a [u8],
    pub directory: bool,
    /// Permission bits from the header's mode field (`0o777` mask).
    pub mode: u32,
}

/// Write an octal field: zero-padded digits (the original does not truncate).
fn write_octal(header: &mut [u8], offset: usize, length: usize, value: u64) {
    let digits = format!("{value:0width$o}", width = length - 1);
    header[offset..offset + digits.len()].copy_from_slice(digits.as_bytes());
}

fn split_name(name: &str) -> Result<(&str, &str), String> {
    if name.len() <= 100 {
        return Ok((name, ""));
    }
    for (index, _) in name
        .match_indices('/')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        if index == 0 {
            continue;
        }
        let prefix = &name[..index];
        let rest = &name[index + 1..];
        if rest.len() <= 100 && prefix.len() <= 155 {
            return Ok((rest, prefix));
        }
    }
    Err(format!(
        "vfs tar: entry name does not fit the ustar name+prefix split: {name}"
    ))
}

/// Pack entries into one uncompressed ustar archive (`packTar`).
///
/// # Errors
/// When a name does not fit the name+prefix split.
pub fn pack_tar<N: AsRef<str>, B: AsRef<[u8]>>(files: &[(N, B)]) -> Result<Vec<u8>, String> {
    let mut archive = Vec::new();
    for (entry_name, bytes) in files {
        let entry_name = entry_name.as_ref();
        let bytes = bytes.as_ref();
        let directory = entry_name.ends_with('/');
        let size = if directory { 0 } else { bytes.len() };
        let (name, prefix) = split_name(entry_name)?;
        let mut header = [0u8; BLOCK];
        header[..name.len()].copy_from_slice(name.as_bytes());
        write_octal(&mut header, 100, 8, if directory { 0o755 } else { 0o644 });
        write_octal(&mut header, 108, 8, 0);
        write_octal(&mut header, 116, 8, 0);
        write_octal(&mut header, 124, 12, size as u64);
        write_octal(&mut header, 136, 12, 0);
        header[148..156].fill(0x20);
        header[156] = if directory { 0x35 } else { 0x30 };
        header[257..262].copy_from_slice(b"ustar");
        header[263..265].copy_from_slice(b"00");
        header[345..345 + prefix.len()].copy_from_slice(prefix.as_bytes());
        let checksum: u64 = header.iter().map(|&byte| u64::from(byte)).sum();
        let digits = format!("{checksum:06o}");
        header[148..148 + digits.len()].copy_from_slice(digits.as_bytes());
        header[154] = 0;
        header[155] = 0x20;
        archive.extend_from_slice(&header);
        if size > 0 {
            archive.extend_from_slice(bytes);
            let padding = size % BLOCK;
            if padding != 0 {
                archive.resize(archive.len() + BLOCK - padding, 0);
            }
        }
    }
    archive.resize(archive.len() + BLOCK * 2, 0);
    Ok(archive)
}

fn read_field(header: &[u8], offset: usize, length: usize) -> String {
    let field = &header[offset..offset + length];
    let end = field.iter().position(|&b| b == 0).unwrap_or(length);
    // `TextDecoder` (ignoreBOM false) drops one leading byte-order mark.
    let bytes = field[..end]
        .strip_prefix(b"\xEF\xBB\xBF")
        .unwrap_or(&field[..end]);
    String::from_utf8_lossy(bytes).into_owned()
}

/// `Number.parseInt(text.trim() || '0', 8)`; `None` stands for `NaN`.
fn parse_octal(text: &str) -> Option<i64> {
    let trimmed = text.trim();
    let trimmed = if trimmed.is_empty() { "0" } else { trimmed };
    let (negative, digits) = match trimmed.as_bytes()[0] {
        b'-' => (true, &trimmed[1..]),
        b'+' => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    let end = digits
        .bytes()
        .position(|b| !(b'0'..=b'7').contains(&b))
        .unwrap_or(digits.len());
    if end == 0 {
        return None;
    }
    // Header fields hold at most 12 octal digits, well inside i64.
    let value = i64::from_str_radix(&digits[..end], 8).ok()?;
    Some(if negative { -value } else { value })
}

/// `value & 0o777` after ECMAScript `ToInt32`; `NaN` masks to 0.
fn mode_bits(value: Option<i64>) -> u32 {
    value.map_or(0, |v| (v as i32 as u32) & 0o777)
}

/// Parse an uncompressed ustar archive (`parseTar`). File bytes borrow `archive`.
///
/// # Errors
/// On an entry kind outside the written subset.
pub fn parse_tar(archive: &[u8]) -> Result<Vec<TarEntry<'_>>, String> {
    let mut entries = Vec::new();
    let mut offset = 0usize;
    while offset + BLOCK <= archive.len() {
        let header = &archive[offset..offset + BLOCK];
        if header.iter().all(|&b| b == 0) {
            break;
        }
        let short = read_field(header, 0, 100);
        let prefix = read_field(header, 345, 155);
        let name = if prefix.is_empty() {
            short
        } else {
            format!("{prefix}/{short}")
        };
        let size = parse_octal(&read_field(header, 124, 12));
        let mode = mode_bits(parse_octal(&read_field(header, 100, 8)));
        let typeflag = header[156];
        let directory = typeflag == 0x35 || name.ends_with('/');
        if typeflag != 0x30 && typeflag != 0 && typeflag != 0x35 {
            return Err(format!(
                "vfs tar: unsupported entry type {} for \"{name}\"",
                char::from(typeflag)
            ));
        }
        let data_start = offset + BLOCK;
        if size.is_some_and(|size| size <= -(BLOCK as i64)) {
            // The original rewinds the walk to the same header (a hang); refused instead.
            return Err(format!("vfs tar: invalid negative size for \"{name}\""));
        }
        if size.is_some_and(i64::is_negative) {
            // -511..-1: `subarray` yields an empty view and `Math.ceil(size / 512)` is -0,
            // so the walk continues at the next header.
            entries.push(TarEntry {
                name,
                bytes: &[],
                directory,
                mode,
            });
            offset = data_start;
            continue;
        }
        let size = size.map(i64::unsigned_abs);
        let Some(size) = size else {
            // NaN size: an empty view, then the walk's offset becomes NaN and stops.
            entries.push(TarEntry {
                name,
                bytes: &[],
                directory,
                mode,
            });
            break;
        };
        let end = usize::try_from(size)
            .ok()
            .and_then(|size| data_start.checked_add(size))
            .map_or(archive.len(), |end| end.min(archive.len()));
        entries.push(TarEntry {
            name,
            bytes: &archive[data_start.min(archive.len())..end],
            directory,
            mode,
        });
        let Some(next) = usize::try_from(size.div_ceil(BLOCK as u64) * BLOCK as u64)
            .ok()
            .and_then(|span| data_start.checked_add(span))
        else {
            break;
        };
        offset = next;
    }
    Ok(entries)
}

/// Order record keys as `Object.entries` does: canonical array indices
/// (`0`..`2^32-2`) ascending first, then the rest in insertion order.
pub fn js_record_order<'a, B>(
    entries: impl IntoIterator<Item = (&'a str, B)>,
) -> Vec<(&'a str, B)> {
    let (mut indices, rest): (Vec<_>, Vec<_>) = entries
        .into_iter()
        .partition(|(key, _)| array_index(key).is_some());
    indices.sort_by_key(|(key, _)| array_index(key));
    indices.extend(rest);
    indices
}

fn array_index(key: &str) -> Option<u32> {
    let value: u32 = key.parse().ok()?;
    (value != u32::MAX && value.to_string() == key).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    // tests/storage/tar.spec.ts: 'roundtrips files and empty directories byte-faithfully'
    #[test]
    fn roundtrips_files_and_empty_directories() {
        let payload: &[u8] = &[0, 1, 2, 253, 254, 255];
        let files: Vec<(&str, &[u8])> = vec![
            ("config/cordis.yml", b"- id: subject\n"),
            ("node_modules/pkg/lib/index.js", payload),
            ("home/", b""),
        ];
        let archive = pack_tar(&files).unwrap();
        let entries = parse_tar(&archive).unwrap();
        let mut names: Vec<_> = entries.iter().map(|e| e.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "config/cordis.yml",
                "home/",
                "node_modules/pkg/lib/index.js"
            ]
        );
        let index = entries
            .iter()
            .find(|e| e.name == "node_modules/pkg/lib/index.js")
            .unwrap();
        assert_eq!(index.bytes, payload);
        assert_eq!(index.mode, 0o644);
        let home = entries.iter().find(|e| e.name == "home/").unwrap();
        assert!(home.bytes.is_empty() && home.directory);
        assert_eq!(home.mode, 0o755);
    }

    #[test]
    fn splits_long_names_and_refuses_unsplittable_ones() {
        let long = format!("{}/{}", "a".repeat(150), "b".repeat(90));
        let archive = pack_tar(&[(long.as_str(), b"x" as &[u8])]).unwrap();
        assert_eq!(parse_tar(&archive).unwrap()[0].name, long);
        let bad = "c".repeat(101);
        assert_eq!(
            pack_tar(&[(bad.as_str(), b"" as &[u8])]).unwrap_err(),
            format!("vfs tar: entry name does not fit the ustar name+prefix split: {bad}")
        );
    }

    // storage/tar.ts readField/parseTar: TextDecoder drops a leading BOM and
    // `parseInt(...) & 0o777` masks a negative mode after ToInt32.
    #[test]
    fn decodes_fields_like_the_original() {
        let archive = pack_tar(&[("a", b"xy".as_slice())]).unwrap();
        let mut patched = archive.clone();
        let header = &mut patched[..BLOCK];
        header[..5].copy_from_slice(b"\xEF\xBB\xBFbc");
        header[100..108].copy_from_slice(b"-1\0\0\0\0\0\0");
        let entries = parse_tar(&patched).unwrap();
        assert_eq!(entries[0].name, "bc");
        assert_eq!(entries[0].mode, 0o777);
        let mut negative = archive.clone();
        negative[124..136].copy_from_slice(b"-1001\0\0\0\0\0\0\0");
        assert_eq!(
            parse_tar(&negative).unwrap_err(),
            "vfs tar: invalid negative size for \"a\""
        );
        // -511..-1 continue at the next block, which is read as a header (here the data).
        let mut small = archive.clone();
        small[124..136].copy_from_slice(b"-1\0\0\0\0\0\0\0\0\0\0");
        let entries = parse_tar(&small).unwrap();
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["a", "xy"]);
        assert!(entries.iter().all(|e| e.bytes.is_empty()));
        let mut nan = archive;
        nan[100..108].copy_from_slice(b"x\0\0\0\0\0\0\0");
        assert_eq!(parse_tar(&nan).unwrap()[0].mode, 0);
    }

    #[test]
    fn refuses_links() {
        let mut archive = pack_tar(&[("a", b"1" as &[u8])]).unwrap();
        archive[156] = b'2';
        assert_eq!(
            parse_tar(&archive).unwrap_err(),
            "vfs tar: unsupported entry type 2 for \"a\""
        );
    }

    #[test]
    fn orders_like_object_entries() {
        let ordered = js_record_order([("b", 1), ("10", 2), ("a", 3), ("2", 4), ("01", 5)]);
        let keys: Vec<_> = ordered.iter().map(|(k, _)| *k).collect();
        assert_eq!(keys, ["2", "10", "b", "a", "01"]);
    }
}
