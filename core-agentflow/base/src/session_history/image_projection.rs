use super::{get, uint, Fields};
use serde_json::value::{to_raw_value, RawValue};
use std::collections::{HashMap, HashSet};

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Target {
    pub(super) seq: usize,
    pub(super) image_indexes: Vec<u64>,
}

pub(super) fn retained_indexes(raw: &RawValue, count: &mut u64) -> Result<Vec<u64>, String> {
    #[derive(serde::Deserialize)]
    struct Block {
        #[serde(rename = "type")]
        kind: String,
        #[serde(default)]
        offloaded: bool,
    }
    let message: Fields = serde_json::from_str(raw.get()).map_err(|error| error.to_string())?;
    let content: Vec<Block> = get(&message, "content").ok_or("Missing input image content")?;
    let mut indexes = Vec::new();
    for (index, image) in content
        .into_iter()
        .filter(|block| block.kind == "image")
        .enumerate()
    {
        if *count == 0 {
            break;
        }
        if !image.offloaded {
            indexes.push(index as u64);
            *count -= 1;
        }
    }
    Ok(indexes)
}

pub(super) fn project<'a>(
    row: &Fields,
    nodes: &[usize],
    read: impl Fn(usize) -> Option<&'a RawValue>,
    projected: impl Fn(usize) -> Option<&'a RawValue>,
) -> Result<HashMap<usize, Box<RawValue>>, String> {
    let data: Fields = get(row, "data").ok_or("image/offload requires data")?;
    let targets: Vec<Box<RawValue>> =
        get(&data, "targets").ok_or("image/offload requires targets")?;
    if data.len() != 1 || targets.is_empty() {
        return Err("image/offload requires a nonempty targets array".into());
    }
    let current: HashSet<_> = nodes.iter().copied().collect();
    let mut updates = HashMap::new();
    for target in targets {
        let target: Fields =
            serde_json::from_str(target.get()).map_err(|error| error.to_string())?;
        let seq = target
            .get("seq")
            .and_then(|value| uint(value))
            .and_then(|value| usize::try_from(value).ok())
            .ok_or("Invalid image/offload seq")?;
        let indexes: Vec<Box<RawValue>> =
            get(&target, "imageIndexes").ok_or("Missing image/offload indexes")?;
        if target.len() != 2
            || indexes.is_empty()
            || !current.contains(&seq)
            || updates.contains_key(&seq)
        {
            return Err("image/offload requires unique current targets with image indexes".into());
        }
        let indexes: Vec<_> = indexes
            .iter()
            .map(|raw| uint(raw).ok_or("Invalid image/offload index"))
            .collect::<Result<_, _>>()?;
        if indexes.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err("image/offload indexes must be strictly increasing".into());
        }
        let source = read(seq).ok_or("Missing image/offload source event")?;
        let source: Fields =
            serde_json::from_str(source.get()).map_err(|error| error.to_string())?;
        let original: Fields = get(&source, "data").ok_or("Missing image/offload source data")?;
        let message = match get::<String>(&source, "type").as_deref() {
            Some("user/message") => original,
            Some("tool/result") => {
                get(&original, "message").ok_or("Missing image/offload tool message")?
            }
            _ => return Err("image/offload targets must be user messages or tool results".into()),
        };
        let mut message = match projected(seq) {
            Some(previous) => {
                serde_json::from_str(previous.get()).map_err(|error| error.to_string())?
            }
            None => message,
        };
        let mut content: Vec<Box<RawValue>> =
            get(&message, "content").ok_or("Missing image/offload message content")?;
        let (mut image, mut selected) = (0, 0);
        for item in &mut content {
            let mut block: Fields =
                serde_json::from_str(item.get()).map_err(|error| error.to_string())?;
            if get::<String>(&block, "type").as_deref() != Some("image") {
                continue;
            }
            if indexes.get(selected) == Some(&image) {
                if get::<bool>(&block, "offloaded") == Some(true) {
                    return Err(format!("Image index {image} is already offloaded"));
                }
                block.insert(
                    "offloaded".into(),
                    to_raw_value(&true).map_err(|error| error.to_string())?,
                );
                *item = to_raw_value(&block).map_err(|error| error.to_string())?;
                selected += 1;
            }
            image += 1;
        }
        if selected != indexes.len() {
            return Err(format!("Image index {} does not exist", indexes[selected]));
        }
        message.insert(
            "content".into(),
            to_raw_value(&content).map_err(|error| error.to_string())?,
        );
        updates.insert(
            seq,
            to_raw_value(&message).map_err(|error| error.to_string())?,
        );
    }
    Ok(updates)
}
