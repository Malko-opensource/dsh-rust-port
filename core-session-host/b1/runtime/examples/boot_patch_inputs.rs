//! Compare app-boot's two file readers against the pinned declarations.
use ported_runtime::desktop_profile::{load_optional_patches, load_overlay_patches};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{io, path::PathBuf};

#[derive(Deserialize)]
struct Input {
    bin: String,
    file: PathBuf,
    optional: bool,
}

fn run(case: Input) -> Value {
    let result = if case.optional {
        load_optional_patches(&case.bin, &case.file)
    } else {
        load_overlay_patches(&case.bin, &case.file).map(Some)
    };
    match result {
        Err(e) => json!({"error":{"name":e.name,"message":e.message}}),
        Ok(None) => json!({}),
        Ok(Some(rows)) => json!({"rows":rows}),
    }
}

fn main() {
    let cases: Vec<Input> = serde_json::from_reader(io::stdin().lock()).unwrap();
    serde_json::to_writer(
        io::stdout().lock(),
        &cases.into_iter().map(run).collect::<Vec<_>>(),
    )
    .unwrap();
}
