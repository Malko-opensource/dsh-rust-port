//! Per-model request projections and bounded inline Messages image payloads.
use super::{
    http_contract::{C_DEFAULT_LOW_DETAIL_IMAGE_PIXEL_BUDGET, C_REQUEST_IMAGE_MAX_DIMENSION},
    ProviderFailure, RequestImage, RequestImages,
};
use crate::{
    attachment_store::LocalAttachments,
    raster::{
        long_edge_dimensions,
        request::{RequestImage as StoredVersion, Target},
        request_image_dimensions, Dimensions,
    },
    read_image::AttachmentRef,
    wire::{WireNumber, WireText},
};
use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::value::RawValue;
use std::{collections::HashMap, sync::Arc};

pub(crate) const IMAGE_OFFLOAD_REQUIRED: &str = "IMAGE_OFFLOAD_REQUIRED";

#[derive(Clone, Copy)]
pub(crate) struct Budget {
    pub raw_bytes: u64,
    pub inline_bytes: u64,
    pub images: u64,
    pub raw_quantum: u64,
    pub inline_quantum: u64,
    pub count_quantum: u64,
    pub image_bytes: WireNumber,
}

#[derive(Clone, Copy)]
pub(crate) struct TargetPolicy {
    pub pixel_budget: Option<f64>,
    pub target_bytes: WireNumber,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(untagged)]
pub(super) enum PixelBudget {
    Pixels(f64),
    Preset(Low),
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Low {
    Low,
}

impl PixelBudget {
    pub(super) fn number(self) -> f64 {
        match self {
            Self::Pixels(value) => value,
            Self::Preset(Low::Low) => C_DEFAULT_LOW_DETAIL_IMAGE_PIXEL_BUDGET,
        }
    }
}

fn request_dimensions(width: f64, height: f64) -> Dimensions {
    const PATCH: f64 = 14.0;
    const CELL: f64 = 42.0;
    const MAX_TOKENS: f64 = 1024.0;
    let cells = |length: f64| ((length / PATCH).ceil() / 3.0).ceil();
    if cells(height) * (cells(width) + 1.0) + 2.0 <= MAX_TOKENS {
        return Dimensions { width, height };
    }
    let aspect = height / width;
    let ideal_width = ((MAX_TOKENS - 2.0) / aspect + 0.25).sqrt() - 0.5;
    let ideal_height = ideal_width * aspect;
    let (best_width, best_height) = if ideal_width < 1.0 {
        (CELL, ((MAX_TOKENS - 2.0) / 2.0).floor() * CELL)
    } else if ideal_height < 1.0 {
        ((MAX_TOKENS - 3.0) * CELL, CELL)
    } else {
        let scale = (ideal_width.trunc() * CELL / width).min(ideal_height.trunc() * CELL / height);
        (
            (width * scale / PATCH).trunc() * PATCH,
            (height * scale / PATCH).trunc() * PATCH,
        )
    };
    long_edge_dimensions(
        width,
        height,
        if width >= height {
            best_width
        } else {
            best_height
        },
    )
}

fn target(reference: &AttachmentRef, policy: TargetPolicy, budget: Budget) -> Target {
    let width = reference.f_width.get();
    let height = reference.f_height.get();
    let projected = match policy.pixel_budget {
        Some(budget) => request_image_dimensions(width, height, budget, None, None),
        None => request_dimensions(width, height),
    };
    let capped = if projected.width.max(projected.height) > C_REQUEST_IMAGE_MAX_DIMENSION {
        long_edge_dimensions(width, height, C_REQUEST_IMAGE_MAX_DIMENSION)
    } else {
        projected
    };
    Target {
        f_width: WireNumber::from_finite(capped.width).expect("normalized image width is finite"),
        f_height: WireNumber::from_finite(capped.height)
            .expect("normalized image height is finite"),
        f_maxImageBytes: budget.image_bytes,
        f_imageTargetBytes: policy.target_bytes,
    }
}

pub(crate) struct PreparedImages(HashMap<WireText, Arc<StoredVersion>>);

impl PreparedImages {
    pub(crate) fn for_wire(&self) -> RequestImages<'_> {
        RequestImages {
            versions: self
                .0
                .iter()
                .map(|(id, version)| {
                    (
                        id.clone(),
                        RequestImage {
                            width: version.width as u32,
                            height: version.height as u32,
                            media_type: version.media_type.wire_value(),
                            bytes: &version.data,
                        },
                    )
                })
                .collect(),
            ..RequestImages::default()
        }
    }
}

pub(crate) async fn prepare(
    messages: &[Box<RawValue>],
    attachments: Option<&LocalAttachments>,
    policy: TargetPolicy,
    budget: Budget,
) -> Result<PreparedImages, ProviderFailure> {
    #[derive(Deserialize)]
    struct Message<'a> {
        role: String,
        #[serde(borrow)]
        content: Vec<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Block {
        #[serde(rename = "type")]
        kind: String,
        #[serde(default)]
        offloaded: bool,
    }
    #[derive(Deserialize)]
    struct Image {
        attachment: AttachmentRef,
    }

    let invalid =
        |error: serde_json::Error| ProviderFailure::new("INVALID_REQUEST", error.to_string());
    let mut occurrences = Vec::new();
    let mut refs = IndexMap::new();
    for message in messages {
        let message: Message<'_> = serde_json::from_str(message.get()).map_err(invalid)?;
        for block in message.content {
            let marker: Block = serde_json::from_str(block.get()).map_err(invalid)?;
            if marker.kind != "image" || marker.offloaded {
                continue;
            }
            if !matches!(message.role.as_str(), "user" | "tool") {
                return Err(ProviderFailure::new(
                    "UNSUPPORTED_CONTENT",
                    "DeepSeek Messages supports images only in user messages and tool results",
                ));
            }
            let Image { attachment } = serde_json::from_str(block.get()).map_err(invalid)?;
            let id = attachment.f_attachmentId.value().clone();
            occurrences.push(id.clone());
            refs.entry(id).or_insert(attachment);
        }
    }

    let mut versions = HashMap::with_capacity(refs.len());
    for (id, reference) in refs {
        let store = attachments.ok_or_else(|| {
            ProviderFailure::new(
                "UNSUPPORTED_CONTENT",
                "DeepSeek Messages image input requires an attachment service",
            )
        })?;
        let target = target(&reference, policy, budget);
        let version = store
            .read_image_request(reference, target, None)
            .await
            .map_err(|error| {
                let message = match error.as_ref() {
                    crate::attachment_store::StoreFailure::Attachment(error) => {
                        error.message_string()
                    }
                    _ => "Unable to prepare the stored request image".into(),
                };
                ProviderFailure::new("INVALID_REQUEST", message)
            })?;
        versions.insert(id, version);
    }

    let lengths: Vec<u64> = occurrences
        .into_iter()
        .map(|id| versions[&id].bytes as u64)
        .collect();
    assert_budget(
        &lengths,
        budget.images,
        budget.count_quantum,
        budget.raw_bytes,
        budget.raw_quantum,
        "raw",
    )?;
    let inline = lengths
        .iter()
        .map(|&length| length.div_ceil(3) * 4)
        .collect::<Vec<_>>();
    assert_budget(
        &inline,
        budget.images,
        budget.count_quantum,
        budget.inline_bytes,
        budget.inline_quantum,
        "base64",
    )?;
    Ok(PreparedImages(versions))
}

fn assert_budget(
    lengths: &[u64],
    max_images: u64,
    count_quantum: u64,
    max_bytes: u64,
    byte_quantum: u64,
    name: &str,
) -> Result<(), ProviderFailure> {
    let remove_count = (lengths.len() as u64)
        .saturating_sub(max_images)
        .div_ceil(count_quantum)
        * count_quantum;
    let excess = lengths
        .iter()
        .fold(0u64, |sum, &value| sum.saturating_add(value))
        .saturating_sub(max_bytes);
    let remove_bytes = excess.div_ceil(byte_quantum) * byte_quantum;
    let mut removed_bytes = 0u64;
    let mut count = 0u64;
    for length in lengths {
        if count >= remove_count
            && (remove_bytes == 0
                || if byte_quantum == 1 {
                    removed_bytes >= remove_bytes
                } else {
                    removed_bytes > remove_bytes
                })
        {
            break;
        }
        removed_bytes = removed_bytes.saturating_add(*length);
        count += 1;
    }
    if count > 0 {
        let mut failure = ProviderFailure::new(IMAGE_OFFLOAD_REQUIRED, format!(
            "DeepSeek Messages {name} request images exceed the route budget; {count} more oldest occurrence(s) must be offloaded.",
        ));
        failure.offload_images = Some(count);
        return Err(failure);
    }
    Ok(())
}
