use super::{safe_int, Result};
use crate::session_files::{format_count, Encoding};
use crate::session_history::Fields;
use crate::session_sql::{COMPRESS_MIN_LENGTH, EVENT_CODEC_JSON, EVENT_CODEC_ZSTD};
use crate::wire::WireText;
use rusqlite::{types::Value, Row};
use serde_json::value::{to_raw_value, RawValue};
use std::io::{Read, Write};

pub(super) fn decompress(bytes: &[u8], max: usize) -> Result<Vec<u8>> {
    let mut plain = Vec::new();
    zstd::stream::read::Decoder::new(bytes)?
        .take(max as u64 + 1)
        .read_to_end(&mut plain)?;
    if plain.len() > max {
        return Err("decompressed data exceeds its maximum length".into());
    }
    Ok(plain)
}

pub(super) fn decode(row: &Row<'_>) -> Result<Fields> {
    let seq = safe_int(row.get("seq")?)?;
    let time = safe_int(row.get("time")?)?;
    let name: String = row.get("type")?;
    if seq < 0 {
        return Err("invalid SQLite event sequence".into());
    }
    let data: Value = row.get("data")?;
    let codec: i64 = row.get("codec")?;
    let text = match (codec, data) {
        (EVENT_CODEC_JSON, Value::Text(s)) => s,
        (EVENT_CODEC_ZSTD, Value::Blob(bytes)) => {
            String::from_utf8_lossy(&decompress(&bytes, u32::MAX as usize)?).into_owned()
        }
        (_, v) => {
            return Err(format!(
                "SQLite event codec {codec} does not match its stored {}",
                if matches!(v, Value::Text(_)) {
                    "text"
                } else {
                    "bytes"
                }
            )
            .into())
        }
    };
    let mut fields = Fields::new();
    fields.insert("type".into(), to_raw_value(&name)?);
    fields.insert("seq".into(), to_raw_value(&seq)?);
    fields.insert("time".into(), to_raw_value(&time)?);
    fields.insert("data".into(), RawValue::from_string(text)?);
    match row.get::<_, Option<i64>>("ignorable")? {
        Some(1) => {
            fields.insert("ignorable".into(), to_raw_value(&true)?);
        }
        Some(_) => return Err("invalid SQLite ignorable flag".into()),
        None => {}
    }
    if let Some(s) = row.get::<_, Option<String>>("source_seqs")? {
        fields.insert("sourceEventSeqs".into(), RawValue::from_string(s)?);
    }
    if let Some(s) = row.get::<_, Option<String>>("surface_op")? {
        fields.insert(
            "surfaceOp".into(),
            if s.starts_with('{') {
                RawValue::from_string(s)?
            } else {
                to_raw_value(&s)?
            },
        );
    }
    Ok(fields)
}

pub(super) struct Envelope {
    pub seq: i64,
    pub name: String,
    pub time: i64,
    pub surface: Option<String>,
    pub sources: Option<String>,
    pub ignorable: Option<i64>,
    pub(super) data: Box<RawValue>,
}

pub(super) fn integer(raw: &RawValue) -> Result<i64> {
    let n: f64 = serde_json::from_str(raw.get())?;
    if format_count(n.abs()).is_none() {
        return Err("invalid event integer".into());
    }
    Ok(n as i64)
}
fn natural(raw: &RawValue) -> Result<i64> {
    let n = integer(raw)?;
    if n < 0 {
        return Err("negative event offset".into());
    }
    Ok(n)
}

// Compact JSON for SQLite TEXT. Raw string decoding retains unpaired UTF-16 units.
fn compact(raw: &RawValue) -> Result<String> {
    let text = raw.get();
    if text.starts_with('"') {
        return Ok(serde_json::to_string(&serde_json::from_str::<WireText>(
            text,
        )?)?);
    }
    if text.starts_with('[') {
        let items: Vec<&RawValue> = serde_json::from_str(text)?;
        let body = items
            .into_iter()
            .map(compact)
            .collect::<Result<Vec<_>>>()?
            .join(",");
        return Ok(format!("[{body}]"));
    }
    if text.starts_with('{') {
        use serde::de::{Deserializer, MapAccess, Visitor};
        struct Object;
        impl<'de> Visitor<'de> for Object {
            type Value = Vec<(WireText, &'de RawValue)>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<M: MapAccess<'de>>(
                self,
                mut m: M,
            ) -> std::result::Result<Self::Value, M::Error> {
                let mut map = indexmap::IndexMap::new();
                while let Some(key) = m.next_key::<WireText>()? {
                    map.insert(key.0, m.next_value()?);
                }
                Ok(map
                    .into_iter()
                    .map(|(units, value)| (WireText(units), value))
                    .collect())
            }
        }
        let mut de = serde_json::Deserializer::from_str(text);
        let mut entries = de.deserialize_map(Object)?;
        entries.sort_by_key(|(k, _)| {
            String::from_utf16(&k.0)
                .ok()
                .and_then(|s| s.parse::<u32>().ok().filter(|n| n.to_string() == s))
                .unwrap_or(u32::MAX)
        });
        let mut parts = Vec::new();
        for (k, v) in entries {
            parts.push(format!("{}:{}", serde_json::to_string(&k)?, compact(v)?));
        }
        return Ok(format!("{{{}}}", parts.join(",")));
    }
    if matches!(text.as_bytes().first(), Some(b'-' | b'0'..=b'9')) {
        let number: f64 = text.parse()?;
        let value = serde_json::Number::from_f64(number)
            .map_or(serde_json::Value::Null, serde_json::Value::Number);
        return Ok(crate::entry_yaml::snapshot(&value));
    }
    let v: serde_json::Value = serde_json::from_str(text)?;
    Ok(crate::entry_yaml::snapshot(&v))
}

pub(super) fn envelope(text: &str, expected: i64) -> Result<Envelope> {
    parse_envelope(text, Some(expected))
}

pub(super) fn parse_envelope(text: &str, expected: Option<i64>) -> Result<Envelope> {
    let mut row: Fields = serde_json::from_str(text)?;
    let take = |r: &mut Fields, k: &str| {
        r.shift_remove(k)
            .ok_or_else(|| format!("missing SQLite event {k}"))
    };
    let seq = natural(&take(&mut row, "seq")?)?;
    if expected.is_some_and(|expected| seq != expected) {
        return Err(format!("SQLite frame event {seq} is out of sequence").into());
    }
    let name = serde_json::from_str::<WireText>(take(&mut row, "type")?.get())?;
    let name = String::from_utf16_lossy(&name.0);
    let time = integer(&take(&mut row, "time")?)?;
    let data = take(&mut row, "data")?;
    let sources = if let Some(raw) = row.shift_remove("sourceEventSeqs") {
        let seqs: Vec<&RawValue> = serde_json::from_str(raw.get())?;
        Some(serde_json::to_string(
            &seqs.into_iter().map(natural).collect::<Result<Vec<_>>>()?,
        )?)
    } else {
        None
    };
    let surface = if let Some(raw) = row.shift_remove("surfaceOp") {
        if raw.get().starts_with('"') {
            let s: String = serde_json::from_str(raw.get())?;
            if s != "append" {
                return Err("invalid surface operation".into());
            }
            Some(s)
        } else {
            let fields: Fields = serde_json::from_str(raw.get())?;
            if fields.len() != 3
                || fields
                    .get("op")
                    .and_then(|v| serde_json::from_str::<String>(v.get()).ok())
                    .as_deref()
                    != Some("replace")
            {
                return Err("invalid surface operation".into());
            }
            let start = natural(fields.get("startSeq").ok_or("missing startSeq")?)?;
            let end = natural(fields.get("endSeq").ok_or("missing endSeq")?)?;
            Some(format!(
                r#"{{"op":"replace","startSeq":{start},"endSeq":{end}}}"#
            ))
        }
    } else {
        None
    };
    let ignorable = match row.shift_remove("ignorable") {
        Some(v) if v.get() == "true" => Some(1),
        None => None,
        _ => return Err("invalid ignorable flag".into()),
    };
    if !row.is_empty() {
        return Err("extra SQLite event envelope field".into());
    }
    Ok(Envelope {
        seq,
        name,
        time,
        surface,
        sources,
        ignorable,
        data,
    })
}

impl Envelope {
    pub(super) fn first_source(&self) -> Value {
        self.sources
            .as_deref()
            .and_then(|s| serde_json::from_str::<Vec<i64>>(s).ok())
            .and_then(|v| v.first().copied())
            .map_or(Value::Null, Value::Integer)
    }
    pub fn payload(&self, compression: Encoding) -> Result<(i64, Value)> {
        let data = compact(&self.data)?;
        let mut codec = EVENT_CODEC_JSON;
        let mut stored = None;
        if compression == Encoding::Zstd && data.encode_utf16().count() >= COMPRESS_MIN_LENGTH {
            let mut frame =
                zstd::stream::Encoder::new(Vec::new(), crate::session_sql::ROW_COMPRESSION_LEVEL)?;
            frame.include_checksum(crate::session_sql::ROW_CHECKSUM)?;
            frame.set_pledged_src_size(Some(data.len() as u64))?;
            frame.write_all(data.as_bytes())?;
            let bytes = frame.finish()?;
            if bytes.len() < data.len() {
                codec = EVENT_CODEC_ZSTD;
                stored = Some(Value::Blob(bytes));
            }
        }
        Ok((codec, stored.unwrap_or(Value::Text(data))))
    }
}
