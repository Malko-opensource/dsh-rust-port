//! Physical frame boundaries of the concatenated JSONL container.
use std::io::{self, Write};
use std::ops::Range;
use zstd::stream::raw::{Decoder, Operation};

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameScan {
    pub frames: Vec<Range<usize>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torn_start: Option<usize>,
}

fn frame_length(bytes: &[u8], start: usize) -> Result<Option<usize>, String> {
    let Some(magic) = bytes.get(..4) else {
        return Ok(None);
    };
    if magic != [0x28, 0xb5, 0x2f, 0xfd] {
        return Err(format!(
            "corrupt Zstandard session log: invalid frame magic at byte {start}"
        ));
    }
    let Some(&descriptor) = bytes.get(4) else {
        return Ok(None);
    };
    if descriptor & 0x18 != 0 {
        return Err(format!(
            "corrupt Zstandard session log: reserved frame-header bit at byte {}",
            start + 4
        ));
    }
    let single = descriptor & 0x20 != 0;
    let size = match descriptor >> 6 {
        0 => usize::from(single),
        flag => 1 << flag,
    };
    let dict = [0, 1, 2, 4][usize::from(descriptor & 3)];
    let mut pos = 5 + usize::from(!single) + dict + size;
    loop {
        let Some(header) = bytes.get(pos..pos + 3) else {
            return Ok(None);
        };
        let block = u32::from_le_bytes([header[0], header[1], header[2], 0]);
        let length = match (block >> 1) & 3 {
            0 | 2 => (block >> 3) as usize,
            1 => 1,
            _ => {
                return Err(format!(
                    "corrupt Zstandard session log: reserved block type at byte {}",
                    start + pos
                ))
            }
        };
        pos += 3 + length;
        if pos > bytes.len() {
            return Ok(None);
        }
        if block & 1 != 0 {
            if descriptor & 4 != 0 {
                pos += 4;
            }
            return Ok((pos <= bytes.len()).then_some(pos));
        }
    }
}
pub fn scan(bytes: &[u8], limit: usize) -> Result<FrameScan, String> {
    let mut frames = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        let Some(len) = frame_length(&bytes[start..], start)? else {
            return Ok(FrameScan {
                frames,
                torn_start: Some(start),
            });
        };
        frames.push(start..start + len);
        start += len;
        if frames.len() == limit {
            break;
        }
    }
    Ok(FrameScan {
        frames,
        torn_start: None,
    })
}

/// Encode one independently decodable generation header or event batch with a checksum.
pub fn compress_frame(plaintext: &[u8]) -> io::Result<Vec<u8>> {
    let mut encoder = zstd::stream::Encoder::new(Vec::new(), 0)?;
    encoder.include_checksum(true)?;
    encoder.write_all(plaintext)?;
    encoder.finish()
}

/// Flush plaintext available from an incomplete final frame without requiring a final checksum.
pub fn decompress_prefix(mut input: &[u8]) -> io::Result<Vec<u8>> {
    let mut decoder = Decoder::new()?;
    let mut output = Vec::new();
    let mut chunk = vec![0; zstd::zstd_safe::DCtx::out_size()];
    loop {
        let step = decoder.run_on_buffers(input, &mut chunk)?;
        output.extend_from_slice(&chunk[..step.bytes_written]);
        input = &input[step.bytes_read..];
        if input.is_empty() && (step.bytes_written < chunk.len() || step.remaining == 0) {
            return Ok(output);
        }
        if step.bytes_read == 0 && step.bytes_written == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Zstandard stream made no progress",
            ));
        }
    }
}

/// Decode the committed frames and any complete rows flushed before a torn final frame.
pub(crate) fn records(bytes: &[u8]) -> Result<(Vec<u8>, usize), String> {
    records_with_cut(bytes).map(|(plain, committed, _)| (plain, committed))
}

pub(crate) fn records_with_cut(bytes: &[u8]) -> Result<(Vec<u8>, usize, Option<usize>), String> {
    let scan = scan(bytes, usize::MAX)?;
    if scan.frames.is_empty() {
        return Err("empty or header-less Zstandard session log".into());
    }
    let mut out = Vec::new();
    for (index, range) in scan.frames.into_iter().enumerate() {
        zstd::stream::copy_decode(&bytes[range], &mut out).map_err(|e| e.to_string())?;
        if index == 0 && (out.last() != Some(&b'\n') || out[..out.len() - 1].contains(&b'\n')) {
            return Err(
                "Zstandard header frame must contain exactly one complete JSONL record".into(),
            );
        }
    }
    let committed = out.len();
    if let Some(start) = scan.torn_start {
        if let Ok(prefix) = decompress_prefix(&bytes[start..]) {
            out.extend_from_slice(&prefix);
        }
    }
    Ok((out, committed, scan.torn_start))
}
