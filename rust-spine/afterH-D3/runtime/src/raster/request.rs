use super::{
    codec::Resize, detect_image, encode_ladder, encoded_alpha_is_compatible, failure, library,
    long_edge_dimensions, probe_image, request_image_dimensions, AttachmentRef, Encoded, Encoding,
    Prepared,
};
use crate::{
    atomic_write::{self, AbortSignal},
    attachment_store::{Result, StoreFailure},
    brands::port_brand_1514b74e0f86::T_ImageVariantId,
    read_image::MediaType,
    wire::WireText,
};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
#[path = "request_contract.rs"]
mod contract;
pub use crate::wire_records::port_request_image_c3afdbb9d5db::T_RequestImageResizePolicy as WireResizePolicy;
pub use crate::wire_records::port_types_ab8501ad3776::T_ImageRequestTarget as Target;
pub use contract::TRANSFORM_VERSION;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResizePolicy {
    pub min_shrink_factor: f64,
    pub byte_headroom: f64,
}
impl Default for ResizePolicy {
    fn default() -> Self {
        Self {
            min_shrink_factor: contract::DEFAULT_REQUEST_IMAGE_MIN_SHRINK_FACTOR,
            byte_headroom: contract::DEFAULT_REQUEST_IMAGE_BYTE_HEADROOM,
        }
    }
}
impl ResizePolicy {
    pub fn validate(self) -> io::Result<Self> {
        if !self.min_shrink_factor.is_finite() || self.min_shrink_factor <= 1.0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput,"attachment-local: requestImageMinShrinkFactor must be a finite number greater than one"));
        }
        if !self.byte_headroom.is_finite() || self.byte_headroom <= 0.0 || self.byte_headroom > 1.0
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "attachment-local: requestImageByteHeadroom must be a finite number in (0, 1]",
            ));
        }
        Ok(self)
    }
}
impl From<WireResizePolicy> for ResizePolicy {
    fn from(policy: WireResizePolicy) -> Self {
        Self {
            min_shrink_factor: policy.f_minShrinkFactor.get(),
            byte_headroom: policy.f_byteHeadroom.get(),
        }
    }
}
fn number(n: f64) -> String {
    if n.is_finite() {
        crate::scalar_ops::number_text(n)
    } else {
        "null".into()
    }
}
pub fn variant_id(
    attachment: &AttachmentRef,
    target: &Target,
    policy: ResizePolicy,
) -> T_ImageVariantId {
    let hash =
        crate::digest::hex_sha256(contract::descriptor(attachment, target, policy).as_bytes());
    T_ImageVariantId::new(WireText::from(format!("sha256:{hash}").as_str()))
}
fn validate_target(t: &Target) -> Result<()> {
    for (name, n) in [
        ("width", t.f_width),
        ("height", t.f_height),
        ("maxImageBytes", t.f_maxImageBytes),
        ("imageTargetBytes", t.f_imageTargetBytes),
    ] {
        let n = n.get();
        if n <= 0.0 || n > 9_007_199_254_740_991.0 || n.fract() != 0.0 {
            return Err(failure(
                (
                    "INVALID_ATTACHMENT_REF",
                    &format!("Image request {name} must be a positive integer."),
                ),
                None,
            ));
        }
    }
    if t.f_imageTargetBytes.get() > t.f_maxImageBytes.get() {
        return Err(failure(
            (
                "INVALID_ATTACHMENT_REF",
                "Image request imageTargetBytes must not exceed maxImageBytes.",
            ),
            None,
        ));
    }
    Ok(())
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestImage {
    pub variant_id: T_ImageVariantId,
    pub attachment: AttachmentRef,
    pub data: Vec<u8>,
    pub media_type: MediaType,
    pub bytes: usize,
    pub width: i32,
    pub height: i32,
    pub depth: &'static str,
    pub space: &'static str,
    pub has_alpha: bool,
}
fn check(signal: Option<&AbortSignal>) -> Result<()> {
    crate::attachment_store::cancelled(signal)
}
fn read_cached(
    path: &Path,
    target: &Target,
    alpha: bool,
    signal: Option<&AbortSignal>,
) -> Result<Option<(Encoded, bool)>> {
    let data = match crate::attachment_store::read_image_bytes(path, signal) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => {
            check(signal)?;
            return Ok(None);
        }
    };
    if data.len() as f64 > target.f_maxImageBytes.get() {
        return Ok(None);
    }
    let facts = match probe_image(&data) {
        Ok(m) => m,
        Err(_) => {
            check(signal)?;
            return Ok(None);
        }
    };
    if facts.depth != "uchar"
        || facts.space != "srgb"
        || facts.width as f64 > target.f_width.get()
        || facts.height as f64 > target.f_height.get()
        || !encoded_alpha_is_compatible(Some(alpha), &facts)
    {
        return Ok(None);
    }
    Ok(Some((
        Encoded {
            data,
            media_type: facts.media_type,
            width: facts.width,
            height: facts.height,
        },
        facts.has_alpha,
    )))
}
fn verify(out: Encoded, alpha: bool) -> Result<(Encoded, bool)> {
    let m = detect_image(&out.data, None, None)?;
    if m.depth != "uchar"
        || m.space != "srgb"
        || m.width != out.width
        || m.height != out.height
        || m.media_type != out.media_type
        || !encoded_alpha_is_compatible(Some(alpha), &m)
    {
        return Err(failure(
            (
                "ATTACHMENT_WRITE_FAILED",
                "Encoded model-request image does not match its verified 8-bit sRGB metadata.",
            ),
            None,
        ));
    }
    Ok((out, m.has_alpha))
}
fn create(
    attachment: &Prepared,
    target: &Target,
    alpha: bool,
    policy: ResizePolicy,
    signal: Option<&AbortSignal>,
) -> Result<Encoded> {
    let sw = attachment.reference.f_width.get();
    let sh = attachment.reference.f_height.get();
    let w = target.f_width.get();
    let h = target.f_height.get();
    let limit = target.f_maxImageBytes.get();
    let landscape = sw >= sh;
    let mut dims = long_edge_dimensions(sw, sh, if landscape { w } else { h });
    if dims.width > w || dims.height > h {
        dims = request_image_dimensions(sw, sh, f64::INFINITY, Some(w), Some(h));
    }
    loop {
        check(signal)?;
        let axis = if landscape {
            Resize::Width(dims.width as i32)
        } else {
            Resize::Height(dims.height as i32)
        };
        let result = encode_ladder(
            library()?,
            &attachment.data,
            alpha,
            axis,
            target.f_imageTargetBytes.get(),
        )
        .map_err(|e| StoreFailure::Rejected(crate::error_classes::NativeCause::from_error(e)))?;
        check(signal)?;
        let candidate = match result {
            Encoding::Fitting(value) | Encoding::Exhausted { smallest: value } => value,
        };
        if candidate.data.len() as f64 <= limit {
            return Ok(candidate);
        }
        let edge = candidate.width.max(candidate.height) as f64;
        if edge == 1.0 {
            return Err(failure(("IMAGE_REQUEST_TOO_LARGE",&format!("Image still exceeds the {}-byte request limit at 1x1 pixels. Increase the image byte limit.",number(limit))),None));
        }
        let divisor = policy
            .min_shrink_factor
            .max((candidate.data.len() as f64 / (policy.byte_headroom * limit)).sqrt());
        let next = (edge - 1.0).min((edge / divisor).floor()).max(1.0);
        dims = long_edge_dimensions(sw, sh, next);
    }
}
fn write_cached(path: &Path, bytes: &[u8]) -> io::Result<()> {
    atomic_write::mkdir(path.parent().expect("cache shard"), Some(0o700))?;
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".{}.tmp", uuid::Uuid::new_v4()));
    let temporary = PathBuf::from(name);
    let outcome = (|| {
        let mut file = atomic_write::exclusive(&temporary, 0o600)?;
        file.write_all(bytes)?;
        drop(file);
        fs::rename(&temporary, path)
    })();
    atomic_write::remove(&temporary)?;
    outcome
}
// The store invokes this on its bounded blocking pool, shared by uploads and model requests.
pub fn read_request_image(
    root: &Path,
    mut source: Prepared,
    target: &Target,
    policy: ResizePolicy,
    signal: Option<&AbortSignal>,
) -> Result<RequestImage> {
    check(signal)?;
    validate_target(target)?;
    let facts = probe_image(&source.data)?;
    let id = variant_id(&source.reference, target, policy);
    let ascii = String::from_utf16_lossy(&id.value().0);
    let path = contract::cache_path(root, &ascii[7..]);
    let cached = read_cached(&path, target, facts.has_alpha, signal)?;
    let (out, alpha, publish) = if let Some((image, alpha)) = cached {
        (image, alpha, false)
    } else if target.f_width.get() >= source.reference.f_width.get()
        && target.f_height.get() >= source.reference.f_height.get()
        && source.data.len() as f64 <= target.f_imageTargetBytes.get()
    {
        (
            Encoded {
                data: std::mem::take(&mut source.data),
                media_type: source.reference.f_mediaType,
                width: source.reference.f_width.get() as i32,
                height: source.reference.f_height.get() as i32,
            },
            facts.has_alpha,
            false,
        )
    } else {
        let encoded = create(&source, target, facts.has_alpha, policy, signal)?;
        let (image, alpha) = verify(encoded, facts.has_alpha)?;
        (image, alpha, true)
    };
    check(signal)?;
    if publish {
        write_cached(&path, &out.data)?;
    }
    Ok(RequestImage {
        variant_id: id,
        attachment: source.reference,
        bytes: out.data.len(),
        data: out.data,
        media_type: out.media_type,
        width: out.width,
        height: out.height,
        depth: "uchar",
        space: "srgb",
        has_alpha: alpha,
    })
}
