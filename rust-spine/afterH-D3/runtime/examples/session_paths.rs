use ported_runtime::session_files::{
    parse_filename, project_key, segment, Encoding,
};
use serde::{Deserialize, Serialize};
use std::io::stdin;

#[derive(Deserialize)]
struct Inputs {
    texts: Vec<Vec<u16>>,
    names: Vec<String>,
    numbers: Vec<String>,
}
#[derive(Serialize)]
struct Answers {
    segments: Vec<Option<String>>,
    projects: Vec<Option<String>>,
    generations: Vec<Option<u64>>,
    names: Vec<Option<String>>,
}
fn main() {
    let samples: Inputs = serde_json::from_reader(stdin().lock()).unwrap();
    let out = Answers {
        segments: samples.texts.iter().map(|s| segment(s).ok()).collect(),
        projects: samples.texts.iter().map(|s| project_key(s).ok()).collect(),
        generations: samples
            .names
            .iter()
            .map(|s| parse_filename(s, Encoding::Plain))
            .collect(),
        names: samples
            .numbers
            .iter()
            .map(|bits| {
                let n = f64::from_bits(u64::from_str_radix(bits, 16).unwrap());
                String::from_utf16(&ported_runtime::session_artifacts::f_sessionFormatLogFilename(n).ok()?).ok()
            })
            .collect(),
    };
    serde_json::to_writer(std::io::stdout().lock(), &out).unwrap();
}
