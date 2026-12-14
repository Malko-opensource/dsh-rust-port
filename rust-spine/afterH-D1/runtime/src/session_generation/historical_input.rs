//! Physical JSONL input for the released historical codecs.
use super::{v1_rows::V1Decoder, HistoricalChild, V1Log};
use crate::{
    session_files::{format_count, Encoding, Header},
    session_headers,
    session_history::{Fields, HistoricalRows},
    wire::JsonKind,
    wire_json::WireJson,
    zstd_frames,
};
use serde_json::value::RawValue;
use std::ops::Range;

include!("historical_contract.rs");

/// Keeps only the unterminated portion of a record between complete frame decodes.
#[derive(Default)]
pub(super) struct JsonlRows {
    fragment: Vec<u8>,
    row_number: usize,
    invalid: Option<String>,
}

impl JsonlRows {
    pub(super) fn write(
        &mut self,
        chunk: &[u8],
        mut push: impl FnMut(&RawValue) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut rest = chunk;
        while let Some(end) = rest.iter().position(|&c| c == b'\n') {
            let line = &rest[..end];
            self.row_number += 1;
            if self.fragment.is_empty() {
                Self::consume(line, self.row_number, &mut self.invalid, &mut push)?;
            } else {
                self.fragment.extend_from_slice(line);
                Self::consume(
                    &self.fragment,
                    self.row_number,
                    &mut self.invalid,
                    &mut push,
                )?;
                self.fragment = Vec::new();
            }
            rest = &rest[end + 1..];
        }
        self.fragment.extend_from_slice(rest);
        Ok(())
    }

    fn consume(
        line: &[u8],
        number: usize,
        invalid: &mut Option<String>,
        push: &mut impl FnMut(&RawValue) -> Result<(), String>,
    ) -> Result<(), String> {
        let text = String::from_utf8_lossy(line);
        let Ok(raw) = serde_json::from_str::<&RawValue>(&text) else {
            invalid.get_or_insert_with(|| invalid_json(&format!("row {number}")));
            return Ok(());
        };
        if let Some(error) = invalid.as_ref() {
            let parsed = WireJson::from_raw(raw)?;
            if parsed
                .root()
                .member("type")
                .and_then(|v| v.text())
                .is_some_and(|tag| tag.0.iter().copied().eq(COMMIT.encode_utf16()))
            {
                return Err(error.clone());
            }
            return Ok(());
        }
        push(raw)
    }
}

fn first_row(record: &[u8], source_version: u64) -> Result<WireJson, String> {
    let value: WireJson = serde_json::from_str(&String::from_utf8_lossy(record))
        .map_err(|_| invalid_json("header line"))?;
    let root = value.root();
    if root.kind() != JsonKind::Object {
        return Err(OBJECT_ERROR.into());
    }
    let stored = root
        .member("version")
        .and_then(|n| n.number())
        .and_then(format_count)
        .ok_or(INTEGER_ERROR)?;
    if stored != source_version {
        return Err(version_mismatch(source_version, stored));
    }
    Ok(value)
}

fn frame(bytes: &[u8], range: Range<usize>) -> Result<Vec<u8>, String> {
    let start = range.start;
    zstd::stream::decode_all(&bytes[range]).map_err(|_| {
        format!("corrupt Zstandard session log: frame at byte {start} failed validation")
    })
}

fn stream<T>(
    bytes: &[u8],
    encoding: Encoding,
    version: u64,
    start: impl FnOnce(WireJson) -> Result<T, String>,
    mut push: impl FnMut(&mut T, &RawValue) -> Result<(), String>,
) -> Result<T, String> {
    let mut rows = JsonlRows::default();
    let mut consume = |rows: &mut JsonlRows, state: &mut T, body: &[u8]| {
        for chunk in body.chunks(WORK_CHUNK) {
            rows.write(chunk, |raw| push(state, raw))?;
        }
        Ok::<_, String>(())
    };
    if encoding == Encoding::Plain {
        let end = bytes.iter().position(|&c| c == b'\n').ok_or(EMPTY_PLAIN)?;
        let mut state = start(first_row(&bytes[..end], version)?)?;
        let body = &bytes[end + 1..];
        if let Some(last) = body.iter().rposition(|&c| c == b'\n') {
            consume(&mut rows, &mut state, &body[..=last])?;
        }
        return Ok(state);
    }
    let scan = zstd_frames::scan(bytes, usize::MAX)?;
    let mut frames = scan.frames.into_iter();
    let mut state = {
        let header = frame(bytes, frames.next().ok_or(EMPTY_ZSTD)?)?;
        let line = header
            .strip_suffix(b"\n")
            .filter(|line| !line.contains(&b'\n'))
            .ok_or(HEADER_FRAME_ERROR)?;
        start(first_row(line, version)?)?
    };
    for range in frames {
        // Check the complete frame, including its checksum, before yielding its rows.
        consume(&mut rows, &mut state, &frame(bytes, range)?)?;
    }
    if !rows.fragment.is_empty() {
        return Err(TORN_RECORD.into());
    }
    if let Some(start) = scan.torn_start {
        if let Ok(prefix) = zstd_frames::decompress_prefix(&bytes[start..]) {
            if let Some(last) = prefix.iter().rposition(|&c| c == b'\n') {
                consume(&mut rows, &mut state, &prefix[..=last])?;
            }
        }
    }
    Ok(state)
}

enum Decoder {
    Early(V1Decoder),
    Later(HistoricalRows),
}

pub(crate) enum HistoricalLog {
    Early(V1Log),
    Later(Vec<String>, usize),
}

impl HistoricalLog {
    pub(crate) fn read(
        bytes: &[u8],
        encoding: Encoding,
        expected: &Header,
    ) -> Result<Self, String> {
        let version = expected.stored_version;
        let state = stream(
            bytes,
            encoding,
            version,
            |value| {
                if session_headers::read_header(&value).into_header().as_ref() != Some(expected) {
                    return Err("Session header changed during migration".into());
                }
                if version <= 1 {
                    let cut = value
                        .root()
                        .member("seedLength")
                        .map(|v| {
                            v.number()
                                .and_then(format_count)
                                .and_then(|n| usize::try_from(n).ok())
                                .ok_or("Invalid historical seed length")
                        })
                        .transpose()?
                        .unwrap_or(0);
                    Ok(Decoder::Early(V1Decoder::new(cut)))
                } else {
                    Ok(Decoder::Later(HistoricalRows::new(
                        version,
                        expected.seeded,
                    )))
                }
            },
            |state, raw| {
                let row = serde_json::from_str::<Fields>(raw.get()).map_err(|e| e.to_string());
                match state {
                    Decoder::Early(codec) => codec.push(row),
                    Decoder::Later(codec) => codec.push(row),
                }
            },
        )?;
        match state {
            Decoder::Early(codec) => Ok(Self::Early(codec.finish()?)),
            Decoder::Later(codec) => {
                let (rows, cut) = codec.finish()?;
                Ok(Self::Later(rows, cut))
            }
        }
    }

    pub(crate) fn events(self, header: &Header) -> Result<(Vec<String>, usize), String> {
        match self {
            Self::Early(log) => log.into_v2(header),
            Self::Later(events, cut) => Ok((events, cut)),
        }
    }

    pub(crate) fn child(self, header: &Header, display: &str) -> Result<HistoricalChild, String> {
        match self {
            Self::Early(log) => log.child_descriptor(header, display),
            Self::Later(events, cut) => {
                if header.stored_version == 2 {
                    super::assert_v2_rows(&events)?;
                }
                HistoricalChild::collect(header, cut, &events, Some(display))
            }
        }
    }
}
