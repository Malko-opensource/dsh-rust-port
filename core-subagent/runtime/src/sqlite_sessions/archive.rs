use super::{count, row, safe_int, Result};
use crate::{
    session_files::{sqlite_header, Header},
    session_history::{CompleteSqliteRead, Fields, Snapshot},
    session_sql::{SqlFile, MAX_ARCHIVE_BYTES, MAX_COMPRESSED_BYTES},
};
use rusqlite::{Connection, OptionalExtension};
use std::{fs::File, io::Read, path::Path};

#[derive(PartialEq, Eq)]
pub(super) struct Locator {
    pub(super) uuid: String,
    pub(super) segment: i64,
    pub(super) digest: String,
    pub(super) bytes: usize,
}
pub(super) fn locate(db: &Connection, id: &str) -> Result<Option<Locator>> {
    let raw = db
        .query_row(SqlFile::ColdArchiveBySession.text()?, [id], |r| {
            Ok((
                r.get::<_, i64>("segment_id")?,
                r.get::<_, String>("archive")?,
                r.get::<_, String>("sha256")?,
                r.get::<_, i64>("bytes")?,
            ))
        })
        .optional()?;
    let Some((segment, uuid, digest, bytes)) = raw else {
        return Ok(None);
    };
    safe_int(segment)?;
    let size = count(bytes)? as usize;
    let parsed = uuid::Uuid::parse_str(&uuid)?;
    if uuid.len() != 36
        || !parsed.hyphenated().to_string().eq_ignore_ascii_case(&uuid)
        || !(parsed.is_nil()
            || parsed == uuid::Uuid::max()
            || ((1..=8).contains(&parsed.get_version_num())
                && parsed.get_variant() == uuid::Variant::RFC4122))
        || digest.len() != 64
        || !digest.bytes().all(|c| matches!(c,b'0'..=b'9'|b'a'..=b'f'))
        || size == 0
        || size > MAX_COMPRESSED_BYTES
    {
        return Err("invalid cold archive locator".into());
    }
    Ok(Some(Locator {
        uuid,
        segment,
        digest,
        bytes: size,
    }))
}
impl Locator {
    pub fn read(
        &self,
        directory: &Path,
        header: &Header,
        cut: u64,
        length: u64,
    ) -> Result<(Snapshot, Vec<row::Envelope>)> {
        let path = directory.join(format!("{}.jsonl.zst", self.uuid));
        let mut compressed = Vec::new();
        File::open(path)?
            .take(self.bytes as u64 + 1)
            .read_to_end(&mut compressed)?;
        if compressed.len() != self.bytes || super::sha256(&compressed) != self.digest {
            return Err(
                "Cold Session archive does not match its recorded length and checksum".into(),
            );
        }
        let raw = row::decompress(&compressed, MAX_ARCHIVE_BYTES)?;
        let content = raw
            .strip_suffix(b"\n")
            .ok_or("Cold Session archive is not a complete JSONL log")?;
        let mut lines = content.split(|b| *b == b'\n');
        let mut top: Fields = serde_json::from_str(&String::from_utf8_lossy(
            lines.next().ok_or("missing archived header")?,
        ))?;
        let archived_cut = top
            .shift_remove("inheritedEventCount")
            .map(|n| {
                serde_json::from_str::<f64>(n.get())
                    .ok()
                    .and_then(crate::session_files::format_count)
                    .ok_or("invalid archived inherited event count")
            })
            .transpose()?
            .unwrap_or(0);
        if archived_cut != cut || sqlite_header(&serde_json::to_string(&top)?)? != *header {
            return Err("cold archive does not match its SQLite metadata".into());
        }
        let mut replay = CompleteSqliteRead::default();
        let mut events = Vec::new();
        for line in lines {
            let text = String::from_utf8_lossy(line);
            replay.logical(serde_json::from_str(&text)?)?;
            events.push(row::envelope(&text, events.len() as i64)?);
        }
        Ok((replay.finish_sqlite(header.seeded, cut, length)?, events))
    }
}

#[cfg(test)]
mod message_owner_tests {
    use super::*;

    #[test]
    fn archived_codec_finishes_all_rows_before_checking_their_producers() {
        let root = tempfile::tempdir().unwrap();
        // `isSeeded` is required in SQLite Session metadata (session-persistence-sqlite codec.ts).
        let top = r#"{"id":"archive-owner","version":4,"createdAt":0,"isSeeded":false}"#;
        let header = sqlite_header(top).unwrap();
        let malformed_owner =
            r#"{"type":"agent/inbox/spliced","seq":0,"time":1,"data":{"inserted":[{"source":{}}]}}"#;
        let invalid_header = r#"{"type":"request/header","seq":1,"time":1,"sourceEventSeqs":["bad"],"data":{"header":{"tools":[{"deferLoading":false}]}}}"#;
        let accepted_row = r#"{"type":"request/header","seq":1,"time":1,"data":{"header":{}}}"#;
        for (last, expected) in [
            (invalid_header, "format v4 tool deferLoading must be true when present"),
            (accepted_row, "format v4 message requires a producer-owned source kind"),
        ] {
            let text = format!("{top}\n{malformed_owner}\n{last}\n");
            let bytes = zstd::stream::encode_all(text.as_bytes(), 1).unwrap();
            let locator = Locator {
                uuid: "b69d3659-b3ac-486d-bce2-036fda59b3f3".into(),
                segment: 1,
                digest: super::super::sha256(&bytes),
                bytes: bytes.len(),
            };
            std::fs::write(root.path().join(format!("{}.jsonl.zst", locator.uuid)), bytes).unwrap();
            let error = locator.read(root.path(), &header, 0, 2).err().unwrap();
            assert_eq!(error.to_string(), expected);
        }
    }
}
