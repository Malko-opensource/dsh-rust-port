// Windows comparison runner for the pinned session container primitives.
use base64::{engine::general_purpose::STANDARD, Engine};
use ported_runtime::zstd_frames::{compress_frame, decompress_prefix, scan, FrameScan};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Case {
    bytes: String,
    limit: Option<usize>,
    prefix: bool,
}
#[derive(Deserialize)]
struct Input {
    cases: Vec<Case>,
    plaintext: String,
}
#[derive(Serialize)]
#[serde(untagged)]
enum ScanResult {
    Success(FrameScan),
    Error { error: String },
}
#[derive(Serialize)]
struct Output {
    scans: Vec<ScanResult>,
    prefixes: Vec<Option<String>>,
    frame: String,
}

fn main() {
    let input: Input = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let mut scans = Vec::new();
    let mut prefixes = Vec::new();
    for case in input.cases {
        let bytes = STANDARD.decode(case.bytes).unwrap();
        scans.push(match scan(&bytes, case.limit.unwrap_or(usize::MAX)) {
            Ok(result) => ScanResult::Success(result),
            Err(error) => ScanResult::Error { error },
        });
        prefixes.push(if case.prefix {
            decompress_prefix(&bytes)
                .ok()
                .map(|plain| STANDARD.encode(plain))
        } else {
            None
        });
    }
    let plain = STANDARD.decode(input.plaintext).unwrap();
    let frame = STANDARD.encode(compress_frame(&plain).unwrap());
    serde_json::to_writer(
        std::io::stdout().lock(),
        &Output {
            scans,
            prefixes,
            frame,
        },
    )
    .unwrap();
}
