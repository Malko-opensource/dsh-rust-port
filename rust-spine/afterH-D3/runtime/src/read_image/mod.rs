//! Image-file tool on the calling route, filesystem and durable attachment store.
#[allow(non_snake_case)]
mod contract;
mod errors;
mod presentation;
pub use crate::wire_records::port_read_image_70396d4a97ce::{
    N_16_T_ImageReadValue_f_image as Image,
    N_29_N_16_T_ImageReadValue_f_image_f_originalDimensions as ImageDimensions,
    T_ImageReadValue as Output,
};
pub use crate::wire_records::port_types_ab8501ad3776::{
    N_20_T_ImageAttachmentRef_f_originalDimensions as RefDimensions,
    T_ImageAttachmentLimits as Limits, T_ImageAttachmentRef as AttachmentRef,
    T_ImageMediaType as MediaType,
};
use crate::{
    error_classes::{
        port_image_error_6e36199817e2::{ImageInputError, ImageInputErrorCode},
        NativeError,
    },
    fs_observation::Observation,
    patch_tool::{Call, HostError, Target},
    read_tool::{resolve_regular_read_target, validate_file_args, ReadTargetHost, ToolArgsError},
    wire::WireText,
    wire_json::WireJson,
};
pub use errors::{is_attachment_error, is_image_admission_error};
pub use presentation::{
    format_image_read_output, image_ref_from_value, presentation_meta, render, CallCard,
};

/// `path.basename` in the host flavor (`path.win32` only on Windows).
fn basename(path: &WireText) -> WireText {
    crate::native_path_ops::basename(crate::native_path_ops::Flavor::host(), path, None)
}
/// `extname(filePath).toLowerCase()` with the host-flavored `node:path`.
fn extension(path: &WireText) -> WireText {
    let ext = crate::native_path_ops::extname(crate::native_path_ops::Flavor::host(), path);
    let mut out = Vec::new();
    let mut run = String::new();
    for cp in char::decode_utf16(ext.0.iter().copied()) {
        match cp {
            Ok(c) => run.push(c),
            Err(e) => {
                out.extend(run.to_lowercase().encode_utf16());
                run.clear();
                out.push(e.unpaired_surrogate());
            }
        }
    }
    out.extend(run.to_lowercase().encode_utf16());
    WireText(out)
}
fn declared(ext: &WireText) -> Option<MediaType> {
    contract::by_extension(&String::from_utf16(&ext.0).ok()?).and_then(MediaType::from_wire_value)
}
pub fn image_media_type_for_path(path: &WireText) -> Option<MediaType> {
    declared(&extension(path))
}
pub fn sniff_image_media_type(data: &[u8]) -> Option<MediaType> {
    let media = if data.starts_with(contract::PNG_SIGNATURE) {
        "image/png"
    } else if data.starts_with(contract::JPEG_SIGNATURE) {
        "image/jpeg"
    } else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        "image/gif"
    } else if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP".as_slice()) {
        "image/webp"
    } else {
        return None;
    };
    MediaType::from_wire_value(media)
}

#[derive(Debug)]
pub enum Failure<E> {
    Arguments(ToolArgsError),
    Host(HostError<E>),
    Native(NativeError),
}
impl<E> From<ToolArgsError> for Failure<E> {
    fn from(v: ToolArgsError) -> Self {
        Self::Arguments(v)
    }
}
impl<E> From<HostError<E>> for Failure<E> {
    fn from(v: HostError<E>) -> Self {
        Self::Host(v)
    }
}
impl<E> From<NativeError> for Failure<E> {
    fn from(v: NativeError) -> Self {
        Self::Native(v)
    }
}

pub enum SaveError<E> {
    Native(NativeError),
    Other(E),
}
#[allow(async_fn_in_trait)]
pub trait AttachmentStore {
    type Error;
    fn limits(&self) -> &Limits;
    async fn save_image(
        &self,
        data: Vec<u8>,
        media: MediaType,
        name: WireText,
    ) -> Result<AttachmentRef, SaveError<Self::Error>>;
}
#[derive(Default)]
pub struct Route<'a> {
    pub provider: Option<&'a WireText>,
    pub model: Option<&'a WireText>,
}
#[allow(async_fn_in_trait)]
pub trait ModelRegistry<S> {
    type Error;
    async fn resolve_input_modalities(
        &self,
        provider: &WireText,
        model: &WireText,
        signal: Option<&S>,
    ) -> Call<Option<Vec<WireText>>, Self::Error>;
}
#[allow(async_fn_in_trait)]
pub trait ImageHost: ReadTargetHost {
    type Store: AttachmentStore<Error = Self::Error>;
    type Models: ModelRegistry<Self::Signal, Error = Self::Error>;
    fn attachments(&self) -> Option<&Self::Store>;
    fn models(&self) -> Option<&Self::Models>;
    fn request_route<'a>(&'a self, agent: &'a Self::Agent) -> Route<'a>;
    fn agent_route<'a>(&'a self, agent: &'a Self::Agent) -> Route<'a>;
    async fn read_bytes(
        &self,
        target: &Target,
        signal: Option<&Self::Signal>,
        cap: f64,
    ) -> Call<Vec<u8>, Self::Error>;
    fn process_path(&self, target: &Target) -> Call<WireText, Self::Error>;
}
fn input_error(code: ImageInputErrorCode, message: WireText) -> NativeError {
    ImageInputError(&message, &code.as_str().into(), None)
}
fn accepts(limits: &Limits, media: MediaType, path: &WireText) -> Result<(), NativeError> {
    if limits.f_mediaTypes.contains(&media) {
        return Ok(());
    }
    Err(input_error(
        ImageInputErrorCode::V_IMAGE_UNSUPPORTED_FORMAT,
        contract::deployment(&path.0, &WireText::from(media.wire_value()).0),
    ))
}
pub async fn assert_image_capable_route<H: ImageHost>(
    host: &H,
    path: &WireText,
) -> Result<(), Failure<H::Error>> {
    let mut route = Route::default();
    if let Some(agent) = host.agent() {
        route = host.request_route(agent);
        if route.provider.is_none() || route.model.is_none() {
            let fallback = host.agent_route(agent);
            route.provider = route.provider.or(fallback.provider);
            route.model = route.model.or(fallback.model);
        }
    }
    let (Some(provider), Some(model), Some(llm)) = (route.provider, route.model, host.models())
    else {
        return Err(errors::context_error(contract::no_route(&path.0)).into());
    };
    let modalities = llm
        .resolve_input_modalities(provider, model, host.signal())
        .await?;
    if modalities.is_none_or(|v| {
        !v.iter()
            .any(|m| m.0.iter().copied().eq("image".encode_utf16()))
    }) {
        return Err(input_error(
            ImageInputErrorCode::V_MODEL_DOES_NOT_SUPPORT_IMAGES,
            contract::unsupported_route(&path.0, &model.0),
        )
        .into());
    }
    Ok(())
}

pub struct ImageReadTool;
pub trait Registrar {
    fn register(&mut self, tool: ImageReadTool);
}
pub fn apply_read_image_tool(ctx: &mut impl Registrar) {
    ctx.register(ImageReadTool)
}
impl ImageReadTool {
    pub fn descriptor(&self) -> serde_json::Value {
        serde_json::from_str(contract::DESCRIPTOR).expect("generated image tool descriptor")
    }
    pub fn is_concurrency_safe(&self, args: &WireJson) -> bool {
        validate_file_args(args, false).is_ok()
    }
    pub fn present_call(&self, args: &WireJson) -> Option<CallCard> {
        Some(presentation::call_card(
            validate_file_args(args, false).ok()?.file_path,
        ))
    }
    pub async fn execute<H: ImageHost>(
        &self,
        host: &H,
        args: &WireJson,
    ) -> Result<Output, Failure<H::Error>> {
        let path = validate_file_args(args, false)?.file_path;
        if crate::js_text::trim(&path.0).is_empty() {
            return Err(ToolArgsError::one(contract::EMPTY_PATH.into()).into());
        }
        let ext = extension(&path);
        let declared = declared(&ext);
        if declared.is_none() && !ext.0.is_empty() {
            return Err(input_error(
                ImageInputErrorCode::V_IMAGE_UNSUPPORTED_FORMAT,
                contract::unsupported_extension(&path.0, &ext.0),
            )
            .into());
        }
        let store = host
            .attachments()
            .ok_or_else(|| errors::context_error(contract::no_store(&path.0)))?;
        if let Some(media) = declared {
            accepts(store.limits(), media, &path)?;
        }
        assert_image_capable_route(host, &path).await?;
        let (target, info) = resolve_regular_read_target(host, &path).await?;
        let limits = store.limits();
        let cap = limits
            .f_maxImageBytes
            .get()
            .min(limits.f_maxMessageImageBytes.get());
        let bytes = host.read_bytes(&target, host.signal(), cap).await?;
        let media = match declared {
            Some(media) => media,
            None => {
                let media = sniff_image_media_type(&bytes).ok_or_else(|| {
                    input_error(
                        ImageInputErrorCode::V_IMAGE_UNSUPPORTED_FORMAT,
                        contract::unknown_content(&target.f_displayPath.0),
                    )
                })?;
                accepts(store.limits(), media, &target.f_displayPath)?;
                media
            }
        };
        let name = basename(&target.f_displayPath);
        let stored = match store.save_image(bytes, media, name).await {
            Ok(r) => r,
            Err(SaveError::Other(e)) => return Err(Failure::Host(HostError::Other(e))),
            Err(SaveError::Native(e)) => {
                return Err(errors::save_failure(
                    e,
                    store.limits(),
                    &target.f_displayPath,
                    &ext,
                    media,
                    declared.is_none(),
                )
                .into())
            }
        };
        host.observed(&target, &Observation::from_present(info.f_version))?;
        Ok(Output {
            f_path: host.process_path(&target)?,
            f_image: presentation::stored_image(stored),
        })
    }
    pub fn render(&self, value: &Output) -> impl serde::Serialize {
        render(value)
    }
    pub fn presentation_meta<'a>(&self, value: &'a Output) -> presentation::PathMeta<'a> {
        presentation_meta(value)
    }
}

#[cfg(test)]
mod tests {
    use super::{basename, extension};
    use crate::wire::WireText;

    fn wire(text: &str) -> WireText {
        WireText(text.encode_utf16().collect())
    }

    /// read-image.ts takes `basename` and `extname` from the host's
    /// `node:path`: a backslash is part of a POSIX file name.
    #[test]
    fn path_parts_follow_the_host_flavor() {
        let ext = |p: &str| String::from_utf16(&extension(&wire(p)).0).unwrap();
        let base = |p: &str| String::from_utf16(&basename(&wire(p)).0).unwrap();
        assert_eq!(ext("/a/Photo.PNG"), ".png");
        assert_eq!(ext("/a/.png"), "");
        if cfg!(windows) {
            assert_eq!(ext("photo.png\\copy"), "");
            assert_eq!(base("C:\\x\\photo.PNG"), "photo.PNG");
        } else {
            assert_eq!(ext("photo.png\\copy"), ".png\\copy");
            assert_eq!(base("C:\\x\\photo.PNG"), "C:\\x\\photo.PNG");
            assert_eq!(base("/x/photo.PNG"), "photo.PNG");
        }
    }
}
