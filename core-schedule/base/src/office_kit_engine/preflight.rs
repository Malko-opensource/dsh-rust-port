use super::{contract, error, Budget, EngineOptions, Result};
use indexmap::{IndexMap, IndexSet};
use std::io::{Cursor, Read};
use zip::ZipArchive;

#[derive(Default)]
pub(super) struct Document {
    pub families: IndexMap<String, String>,
    pub points: IndexSet<char>,
}

// Check the original EOCD count before the ZIP library allocates its index.
// ZIP64 stores the 64-bit count in the end record referenced by the locator.
fn entry_count(bytes: &[u8]) -> Option<u64> {
    let start = bytes.len().saturating_sub(22 + usize::from(u16::MAX));
    let at = bytes[start..]
        .windows(4)
        .enumerate()
        .rev()
        .find_map(|(i, magic)| {
            let at = start + i;
            let end = bytes.get(at..at + 22)?;
            (magic == b"PK\x05\x06"
                && at + 22 + usize::from(u16::from_le_bytes([end[20], end[21]])) == bytes.len())
            .then_some(at)
        })?;
    let end = &bytes[at..];
    let count = u16::from_le_bytes([end[10], end[11]]);
    if at >= 20 && bytes.get(at - 20..at - 16) == Some(b"PK\x06\x07") {
        let pos = usize::try_from(u64::from_le_bytes(
            bytes.get(at - 12..at - 4)?.try_into().ok()?,
        ))
        .ok()?;
        if bytes.get(pos..pos.checked_add(4)?)? != b"PK\x06\x06" {
            return None;
        }
        return Some(u64::from_le_bytes(
            bytes
                .get(pos.checked_add(32)?..pos.checked_add(40)?)?
                .try_into()
                .ok()?,
        ));
    }
    Some(u64::from(count))
}

pub(super) fn inspect(
    bytes: &[u8],
    extension: &str,
    options: &EngineOptions,
    budget: &Budget<'_>,
) -> Result<Document> {
    let invalid = || error("invalid-document");
    if ["doc", "xls", "ppt"].contains(&extension) {
        if bytes.len() < 512 || !bytes.starts_with(contract::SIGNATURE) {
            return Err(invalid());
        }
        let field = |at| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
        let sector = match (field(26), field(30)) {
            (3, 9) => 512,
            (4, 12) => 4096,
            _ => return Err(invalid()),
        };
        if field(28) != 65534
            || field(32) != 6
            || bytes.len() < sector * 2
            || bytes.len() % sector != 0
        {
            return Err(invalid());
        }
        return Ok(Document::default());
    }
    let (_, main, content_type) = contract::MAIN_PARTS
        .iter()
        .find(|(ext, _, _)| *ext == extension)
        .ok_or_else(|| error("unsupported-format"))?;
    let declared_count = entry_count(bytes).ok_or_else(invalid)?;
    if declared_count > options.max_archive_entries {
        return Err(invalid());
    }
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|_| invalid())?;
    if archive.len() as u64 > options.max_archive_entries {
        return Err(invalid());
    }
    // ZipArchive indexes by name and coalesces duplicates. Count the original
    // central-directory records before accepting its name index.
    let mut position = usize::try_from(archive.central_directory_start()).map_err(|_| invalid())?;
    let mut records = 0;
    while bytes.get(position..position + 4) == Some(b"PK\x01\x02") {
        let header = bytes.get(position..position + 46).ok_or_else(invalid)?;
        let field = |i: usize| usize::from(u16::from_le_bytes([header[i], header[i + 1]]));
        position += 46 + field(28) + field(30) + field(32);
        if position > bytes.len() {
            return Err(invalid());
        }
        records += 1;
        if records > archive.len() {
            return Err(invalid());
        }
    }
    if records as u64 != declared_count
        || records != archive.len()
        || archive.index_for_name("_rels/.rels").is_none()
        || archive.index_for_name(main).is_none()
    {
        return Err(invalid());
    }
    let mut total = 0u64;
    for i in 0..archive.len() {
        budget.check()?;
        total = total
            .checked_add(archive.by_index_raw(i).map_err(|_| invalid())?.size())
            .ok_or_else(invalid)?;
        if total > options.max_uncompressed_bytes {
            return Err(invalid());
        }
    }
    let mut document = Document::default();
    let mut declared = false;
    for i in 0..archive.len() {
        budget.check()?;
        let name = archive.name_for_index(i).ok_or_else(invalid)?;
        let types = name == "[Content_Types].xml";
        let selected = ["word/", "xl/", "ppt/"]
            .iter()
            .any(|prefix| name.starts_with(prefix))
            && name.ends_with(".xml")
            && !name.ends_with("/fontTable.xml")
            && !name.contains("/theme/");
        if !types && !selected {
            continue;
        }
        let part = archive.by_index(i).map_err(|_| invalid())?;
        let size = part.size();
        let mut data = Vec::new();
        let mut reader = part.take(size.saturating_add(1));
        let mut buf = [0; 32768];
        loop {
            budget.check()?;
            let n = reader.read(&mut buf).map_err(|_| invalid())?;
            if n == 0 {
                break;
            }
            data.extend_from_slice(&buf[..n]);
        }
        if data.len() as u64 != size {
            return Err(invalid());
        }
        if types {
            declared = String::from_utf8_lossy(&data).contains(content_type);
            continue;
        }
        let xml = if data.starts_with(&[0xfe, 0xff]) || data.starts_with(&[0xff, 0xfe]) {
            let le = data[0] == 0xff;
            let units = data[2..]
                .chunks_exact(2)
                .map(|b| {
                    if le {
                        u16::from_le_bytes([b[0], b[1]])
                    } else {
                        u16::from_be_bytes([b[0], b[1]])
                    }
                })
                .collect::<Vec<_>>();
            String::from_utf16_lossy(&units)
        } else {
            String::from_utf8_lossy(data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&data))
                .into_owned()
        };
        // The Kit skips the font metadata of an entire malformed XML part.
        let Ok(parsed) = roxmltree::Document::parse(&xml) else {
            continue;
        };
        for node in parsed.descendants() {
            if node.is_text() {
                document.points.extend(
                    node.text()
                        .unwrap_or("")
                        .chars()
                        .filter(|c| !super::js_space(*c)),
                );
            }
            if !node.is_element() {
                continue;
            }
            let tag = node.tag_name();
            let uri = tag.namespace().unwrap_or("");
            let in_namespace = |group: &str| {
                uri.ends_with(&format!("{group}/2006/main"))
                    || uri.ends_with(&format!("{group}/main"))
            };
            let word = in_namespace("wordprocessingml") && tag.name() == "rFonts";
            let drawing = in_namespace("drawingml");
            let sheet = in_namespace("spreadsheetml") && tag.name() == "name";
            for attr in node.attributes() {
                if word && ["ascii", "hAnsi", "eastAsia", "cs"].contains(&attr.name())
                    || drawing && attr.name() == "typeface"
                    || sheet && attr.name() == "val"
                {
                    for family in attr
                        .value()
                        .split(';')
                        .map(|v| v.trim_matches(super::js_space))
                        .filter(|v| {
                            !v.is_empty()
                                && !["+mj-lt", "+mj-ea", "+mj-cs", "+mn-lt", "+mn-ea", "+mn-cs"]
                                    .contains(v)
                        })
                    {
                        document
                            .families
                            .insert(super::fonts::normalize(family), family.to_owned());
                    }
                }
            }
        }
    }
    if !declared {
        return Err(invalid());
    }
    Ok(document)
}
