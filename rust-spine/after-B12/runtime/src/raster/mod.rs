//! Source admission, native pixel normalization and content-addressed image references.
mod codec;
mod contract;
mod geometry;
pub mod request;
use crate::{
    attachment_store::{ImageInput, Result, StoreFailure},
    error_classes::{port_error_713e480fd4f9::AttachmentError, NativeCause},
    read_image::{AttachmentRef, Limits, MediaType, RefDimensions},
    wire::{MaybeMissing, WireNumber, WireText},
};
pub use geometry::{long_edge_dimensions, request_image_dimensions};
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Copy, Clone, Debug, Serialize, Deserialize)]
pub struct Dimensions {
    pub width: f64,
    pub height: f64,
}
fn js_min(a: f64, b: f64) -> f64 {
    crate::scalar_ops::min(&[a, b])
}
fn js_max(a: f64, b: f64) -> f64 {
    crate::scalar_ops::max(&[a, b])
}
fn js_round(n: f64) -> f64 {
    if !n.is_finite() || n == 0.0 {
        return n;
    }
    if n < 0.0 && n >= -0.5 {
        return -0.0;
    }
    let floor = n.floor();
    if n - floor < 0.5 {
        floor
    } else {
        floor + 1.0
    }
}
#[derive(Copy, Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    pub max_pixels: f64,
    pub max_dimension: f64,
    pub max_bytes: f64,
}
pub struct Settings {
    pub limits: Limits,
    pub policy: Policy,
}
pub const DEFAULT_CONCURRENCY: usize = contract::DEFAULT_IMAGE_COMPRESSION_CONCURRENCY;
pub const MAX_CONCURRENCY: usize = contract::MAX_IMAGE_COMPRESSION_CONCURRENCY;
fn number(n: f64) -> WireNumber {
    WireNumber::from_finite(n).expect("finite raster dimension or length")
}
impl Default for Settings {
    fn default() -> Self {
        use contract::*;
        Self {
            limits: Limits {
                f_maxImageBytes: number(DEFAULT_MAX_IMAGE_BYTES as f64),
                f_maxImagesPerMessage: number(DEFAULT_MAX_IMAGES_PER_MESSAGE as f64),
                f_maxMessageImageBytes: number(DEFAULT_MAX_MESSAGE_IMAGE_BYTES as f64),
                f_maxImagePixels: number(DEFAULT_MAX_IMAGE_PIXELS as f64),
                f_maxImageDimension: number(DEFAULT_MAX_IMAGE_DIMENSION as f64),
                f_mediaTypes: ["image/png", "image/jpeg", "image/webp", "image/gif"]
                    .map(self::media)
                    .to_vec(),
            },
            policy: Policy {
                max_pixels: DEFAULT_NORMALIZED_IMAGE_MAX_PIXELS as f64,
                max_dimension: DEFAULT_NORMALIZED_IMAGE_MAX_DIMENSION as f64,
                max_bytes: DEFAULT_NORMALIZED_IMAGE_MAX_BYTES as f64,
            },
        }
    }
}
pub(crate) fn failure((code, msg): (&str, &str), cause: Option<NativeCause>) -> StoreFailure {
    AttachmentError(&WireText::from(msg), &WireText::from(code), cause).into()
}
fn malformed(e: io::Error) -> StoreFailure {
    failure(contract::BAD_DECODE, Some(NativeCause::from_error(e)))
}
fn library() -> Result<&'static codec::Codec> {
    codec::load().map_err(|e| StoreFailure::Rejected(NativeCause::from_error(e)))
}
fn media(s: &str) -> MediaType {
    MediaType::from_wire_value(s).expect("generated image media type")
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detected {
    pub media_type: MediaType,
    pub width: i32,
    pub height: i32,
    pub animated: bool,
    pub carries_metadata: bool,
    pub depth: String,
    pub space: String,
    pub has_alpha: bool,
}
pub fn probe_image(bytes: &[u8]) -> Result<Detected> {
    let m = library()?.inspect(bytes).map_err(malformed)?;
    let key =
        contract::media(&m.format).ok_or_else(|| failure(contract::UNSUPPORTED_IMAGE, None))?;
    let (width, height) = if m.orientation >= 5 {
        (m.height, m.width)
    } else {
        (m.width, m.height)
    };
    Ok(Detected {
        media_type: media(key),
        width,
        height,
        animated: m.pages > 1,
        carries_metadata: m.retained,
        depth: m.depth,
        space: m.space,
        has_alpha: m.alpha,
    })
}
pub fn detect_image(
    bytes: &[u8],
    max_pixels: Option<f64>,
    max_dimension: Option<f64>,
) -> Result<Detected> {
    let m = probe_image(bytes)?;
    if max_pixels.is_some_and(|max| m.width as f64 * m.height as f64 > max) {
        return Err(failure(contract::PIXEL_LIMIT, None));
    }
    if max_dimension.is_some_and(|max| m.width.max(m.height) as f64 > max) {
        return Err(failure(contract::SIDE_LIMIT, None));
    }
    library()?.decode(bytes).map_err(malformed)?;
    Ok(m)
}
pub fn can_pass_through(m: &Detected, len: usize, p: Policy) -> bool {
    m.media_type.wire_value() != "image/gif"
        && !m.animated
        && !m.carries_metadata
        && m.depth == "uchar"
        && m.space == "srgb"
        && len as f64 <= p.max_bytes
        && m.width as f64 * m.height as f64 <= p.max_pixels
        && m.width.max(m.height) as f64 <= p.max_dimension
}
fn initial_dimensions(m: &Detected, p: Policy) -> Dimensions {
    let dims = request_image_dimensions(m.width as f64, m.height as f64, p.max_pixels, None, None);
    let edge = js_max(dims.width, dims.height);
    if edge <= p.max_dimension {
        return dims;
    }
    let factor = p.max_dimension / edge;
    Dimensions {
        width: js_max(1.0, (dims.width * factor).floor()),
        height: js_max(1.0, (dims.height * factor).floor()),
    }
}
pub struct Encoded {
    pub data: Vec<u8>,
    pub media_type: MediaType,
    pub width: i32,
    pub height: i32,
}
pub enum Encoding<T> {
    Fitting(T),
    Exhausted { smallest: T },
}
pub fn encode_first_within_limit<T>(
    attempts: impl IntoIterator<Item = impl FnOnce() -> io::Result<T>>,
    size: impl Fn(&T) -> usize,
    limit: f64,
) -> io::Result<Encoding<T>> {
    let mut attempts = attempts.into_iter();
    let mut smallest = attempts
        .next()
        .ok_or_else(|| io::Error::other("image encoding requires at least one candidate"))?(
    )?;
    if size(&smallest) as f64 <= limit {
        return Ok(Encoding::Fitting(smallest));
    }
    for attempt in attempts {
        let item = attempt()?;
        if size(&item) as f64 <= limit {
            return Ok(Encoding::Fitting(item));
        }
        if size(&item) < size(&smallest) {
            smallest = item;
        }
    }
    Ok(Encoding::Exhausted { smallest })
}
pub fn encoded_alpha_is_compatible(expected: Option<bool>, out: &Detected) -> bool {
    expected.is_none()
        || expected == Some(out.has_alpha)
        || expected == Some(true) && !out.has_alpha && out.media_type.wire_value() == "image/webp"
}
fn encode_ladder(
    api: &codec::Codec,
    bytes: &[u8],
    alpha: bool,
    resize: codec::Resize,
    byte_target: f64,
) -> io::Result<Encoding<Encoded>> {
    let attempts = contract::IMAGE_ENCODING_QUALITIES.iter().map(|&quality| {
        move || {
            let (data, width, height) = api.encode(
                bytes,
                alpha,
                resize,
                quality,
                contract::WEBP_ENCODING_EFFORT,
            )?;
            Ok(Encoded {
                data,
                width,
                height,
                media_type: media(if alpha { "image/webp" } else { "image/jpeg" }),
            })
        }
    });
    encode_first_within_limit(attempts, |v| v.data.len(), byte_target)
}
pub fn normalize(bytes: Vec<u8>, m: &Detected, p: Policy) -> Result<Encoded> {
    if can_pass_through(m, bytes.len(), p) {
        return Ok(Encoded {
            data: bytes,
            media_type: m.media_type,
            width: m.width,
            height: m.height,
        });
    }
    let api = library()?;
    let dims = initial_dimensions(m, p);
    let result = encode_ladder(
        api,
        &bytes,
        m.has_alpha,
        codec::Resize::Inside(dims.width as i32, dims.height as i32),
        p.max_bytes,
    )
    .map_err(|e| {
        let source = if m.media_type.wire_value() == "image/png" && m.depth == "ushort" {
            "16-bit PNG".into()
        } else {
            format!(
                "{} {}",
                m.depth,
                m.media_type.wire_value()[6..].to_uppercase()
            )
        };
        let msg = format!("The {source} could not be converted to the normalized 8-bit sRGB form.");
        failure(
            ("ATTACHMENT_WRITE_FAILED", &msg),
            Some(NativeCause::from_error(e)),
        )
    })?;
    let out = match result {
        Encoding::Fitting(it) | Encoding::Exhausted { smallest: it } => it,
    };
    let d = detect_image(&out.data, None, None)?;
    let alpha = (m.media_type.wire_value() != "image/gif").then_some(m.has_alpha);
    if d.media_type != out.media_type
        || d.width != out.width
        || d.height != out.height
        || d.animated
        || d.carries_metadata
        || d.depth != "uchar"
        || d.space != "srgb"
        || !encoded_alpha_is_compatible(alpha, &d)
    {
        return Err(failure(contract::INVALID_NORMALIZED, None));
    }
    Ok(out)
}
fn display_name(value: MaybeMissing<WireText>) -> MaybeMissing<WireText> {
    let MaybeMissing::Present(value) = value else {
        return MaybeMissing::Missing;
    };
    let leaf = value
        .0
        .rsplit(|&c| c == 47 || c == 92)
        .next()
        .unwrap_or(&[]);
    let clean: Vec<u16> = leaf
        .iter()
        .copied()
        .filter(|&c| c >= 32 && c != 127)
        .collect();
    let clean = crate::js_text::trim(&clean);
    if clean.is_empty() {
        MaybeMissing::Missing
    } else {
        MaybeMissing::Present(WireText(clean[..clean.len().min(255)].to_vec()))
    }
}
pub struct Prepared {
    pub data: Vec<u8>,
    pub reference: AttachmentRef,
}
pub fn prepare(input: ImageInput, settings: &Settings) -> Result<Prepared> {
    let limits = &settings.limits;
    if input.data.len() as f64 > limits.f_maxImageBytes.get() {
        return Err(failure(contract::SOURCE_BYTES, None));
    }
    if input.data.is_empty() {
        return Err(failure(contract::EMPTY_IMAGE, None));
    }
    let m = detect_image(
        &input.data,
        Some(limits.f_maxImagePixels.get()),
        Some(limits.f_maxImageDimension.get()),
    )?;
    if m.media_type != input.media_type {
        return Err(failure(contract::WRONG_IMAGE_TYPE, None));
    }
    let out = normalize(input.data, &m, settings.policy)?;
    let id = format!("sha256:{}", crate::digest::hex_sha256(&out.data));
    let reference = AttachmentRef {
        f_attachmentId: crate::brand::Branded::new(WireText::from(id.as_str())),
        f_mediaType: out.media_type,
        f_width: number(out.width as f64),
        f_height: number(out.height as f64),
        f_bytes: number(out.data.len() as f64),
        f_name: display_name(input.name),
        f_originalDimensions: if m.width != out.width || m.height != out.height {
            MaybeMissing::Present(RefDimensions {
                f_width: number(m.width as f64),
                f_height: number(m.height as f64),
            })
        } else {
            MaybeMissing::Missing
        },
    };
    Ok(Prepared {
        data: out.data,
        reference,
    })
}
pub(crate) fn validate_batch(inputs: &[ImageInput], limits: &Limits) -> Result<()> {
    validate_message_image_totals(
        inputs.len(),
        inputs.iter().map(|input| input.data.len() as f64).sum(),
        limits,
    )?;
    for input in inputs {
        if !limits.f_mediaTypes.contains(&input.media_type) {
            let msg = format!(
                "Image type {} is not accepted by this deployment.",
                input.media_type.wire_value()
            );
            return Err(failure(("UNSUPPORTED_IMAGE_TYPE", &msg), None));
        }
    }
    Ok(())
}

pub(crate) fn validate_message_image_totals(count: usize, bytes: f64, limits: &Limits) -> Result<()> {
    if count as f64 > limits.f_maxImagesPerMessage.get() {
        return Err(failure(contract::IMAGE_COUNT, None));
    }
    if bytes > limits.f_maxMessageImageBytes.get() {
        return Err(failure(contract::MESSAGE_BYTES, None));
    }
    Ok(())
}
