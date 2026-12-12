use serde_json::value::RawValue;

type Fields = indexmap::IndexMap<String, Box<RawValue>>;

fn get<T: serde::de::DeserializeOwned>(fields: &Fields, name: &str) -> Option<T> {
    serde_json::from_str(fields.get(name)?.get()).ok()
}

fn uint(raw: &RawValue) -> Option<u64> {
    serde_json::from_str(raw.get()).ok()
}

#[allow(dead_code)]
mod image_projection {
    include!(env!("DSH_IMAGE_PROJECTION"));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (message, mut count): (Box<RawValue>, u64) =
        serde_json::from_reader(std::io::stdin().lock())?;
    let indexes = image_projection::retained_indexes(&message, &mut count)?;
    serde_json::to_writer(std::io::stdout().lock(), &indexes)?;
    Ok(())
}
