use ported_runtime::image_store::{read_image, ImageReference};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fmt::Write, io, path::PathBuf};

#[derive(Deserialize)]
struct Cases {
    root: PathBuf,
    references: Vec<ImageReference>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cases: Cases = serde_json::from_reader(io::stdin().lock())?;
    let results: Vec<Value> = cases.references.iter().map(|reference| {
        match read_image(&cases.root, reference) {
            Ok(data) => {
                let mut hex = String::with_capacity(data.len() * 2);
                for byte in data { write!(hex, "{byte:02x}").unwrap(); }
                json!({ "bytes": hex })
            }
            Err(error) => json!(error),
        }
    }).collect();
    serde_json::to_writer(io::stdout().lock(), &results)?;
    Ok(())
}
