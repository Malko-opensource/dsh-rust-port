use super::{error, Result};
use regex::Regex;
use std::{collections::HashMap, sync::LazyLock};

static END: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"startxref\s+([0-9]+)\s+%%EOF\s*$").unwrap());
static OBJECT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9]+)\s+([0-9]+)\s+obj\b").unwrap());
static ROOT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"/Root\s+([0-9]+)\s+([0-9]+)\s+R\b").unwrap());
static PAGES: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"/Pages\s+([0-9]+)\s+([0-9]+)\s+R\b").unwrap());
static CATALOG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/Type\s*/Catalog\b").unwrap());
static PAGE_TREE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/Type\s*/Pages\b").unwrap());
static COUNT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/Count\s+([0-9]+)\b").unwrap());
static INDIRECT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s+[0-9]+\s+R\b").unwrap());

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

// LibreOffice writes classic cross-reference tables and uncompressed catalog/page-tree objects.
pub(super) fn page_count(pdf: &[u8]) -> Result<u64> {
    let bad = || error("invalid-output");
    if !pdf.starts_with(b"%PDF-") {
        return Err(bad());
    }
    let start = pdf.len().saturating_sub(1024);
    let tail = latin1(&pdf[start..]);
    let end = END.captures(&tail).ok_or_else(bad)?;
    let startxref = start + tail[..end.get(0).unwrap().start()].chars().count();
    let table = end[1].parse::<usize>().map_err(|_| bad())?;
    let bytes = pdf.get(table..startxref).ok_or_else(bad)?;
    let trailer = bytes
        .windows(7)
        .position(|s| s == b"trailer")
        .ok_or_else(bad)?;
    let table_text = latin1(&bytes[..trailer]);
    let mut tokens = table_text.split_whitespace();
    if tokens.next() != Some("xref") {
        return Err(bad());
    }
    let mut offsets = HashMap::new();
    while let Some(first) = tokens.next() {
        let first = first.parse::<u64>().map_err(|_| bad())?;
        let count = tokens
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .ok_or_else(bad)?;
        for i in 0..count {
            let pos = tokens.next().ok_or_else(bad)?;
            let gen = tokens.next().ok_or_else(bad)?;
            if pos.len() != 10
                || gen.len() != 5
                || !pos.bytes().chain(gen.bytes()).all(|b| b.is_ascii_digit())
            {
                return Err(bad());
            }
            match tokens.next() {
                Some("n") => {
                    offsets.insert(
                        (
                            first.checked_add(i).ok_or_else(bad)?,
                            gen.parse::<u64>().unwrap(),
                        ),
                        pos.parse::<usize>().map_err(|_| bad())?,
                    );
                }
                Some("f") => {}
                _ => return Err(bad()),
            }
        }
    }
    let object = |source: &str, re: &Regex| -> Result<String> {
        let reference = re.captures(source).ok_or_else(bad)?;
        let id = (
            reference[1].parse::<u64>().map_err(|_| bad())?,
            reference[2].parse::<u64>().map_err(|_| bad())?,
        );
        let offset = *offsets.get(&id).ok_or_else(bad)?;
        let suffix = pdf.get(offset..).ok_or_else(bad)?;
        let end = suffix
            .windows(6)
            .position(|v| v == b"endobj")
            .ok_or_else(bad)?;
        let text = latin1(&suffix[..end]);
        let obj = OBJECT.captures(&text).ok_or_else(bad)?;
        if (obj[1].parse::<u64>().ok(), obj[2].parse::<u64>().ok()) != (Some(id.0), Some(id.1)) {
            return Err(bad());
        }
        Ok(text)
    };
    let catalog = object(&latin1(&bytes[trailer..]), &ROOT)?;
    if !CATALOG.is_match(&catalog) {
        return Err(bad());
    }
    let pages = object(&catalog, &PAGES)?;
    if !PAGE_TREE.is_match(&pages) {
        return Err(bad());
    }
    COUNT
        .captures_iter(&pages)
        .find(|m| !INDIRECT.is_match(&pages[m.get(0).unwrap().end()..]))
        .and_then(|m| m[1].parse::<u64>().ok())
        .filter(|n| *n < (1 << 53))
        .ok_or_else(bad)
}
