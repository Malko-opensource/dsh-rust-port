use super::{contract, presentation::digits, Limits, MediaType};
use crate::error_classes::{
    port_error_713e480fd4f9::{AttachmentError, AttachmentErrorCode, ImageAdmissionErrorCode},
    NativeCause, NativeError,
};
use crate::wire::WireText;

const ATTACHMENT_OWNER: &str = "packages/attachment/attachment/src/error.ts";

fn code_is(error: Option<&NativeError>, names: impl Iterator<Item = &'static str>) -> bool {
    let Some(code) = error.and_then(|e| e.field("code")) else {
        return false;
    };
    names
        .into_iter()
        .any(|s| code.0.iter().copied().eq(s.encode_utf16()))
}
/// Cross-package checks require an Error with a recognized string code.
pub fn is_attachment_error(error: Option<&NativeError>) -> bool {
    code_is(error, AttachmentErrorCode::ALL.iter().map(|c| c.as_str()))
}
pub fn is_image_admission_error(error: Option<&NativeError>) -> bool {
    code_is(
        error,
        ImageAdmissionErrorCode::ALL.iter().map(|c| c.as_str()),
    )
}
pub(super) fn context_error(message: WireText) -> NativeError {
    use crate::translated::port_error_codes_04a046978a2f::C_TOOL_CONTEXT_UNAVAILABLE;
    NativeError::new(
        "packages/core/tools/src/contracts.ts",
        "ToolContextUnavailableError",
        true,
        message,
        None,
        [
            ("code", Some(WireText(C_TOOL_CONTEXT_UNAVAILABLE.to_vec()))),
            ("name", Some("ToolContextUnavailableError".into())),
        ],
    )
}
pub(super) fn save_failure(
    error: NativeError,
    limits: &Limits,
    path: &WireText,
    extension: &WireText,
    media: MediaType,
    sniffed: bool,
) -> NativeError {
    if !error.is_instance_of(ATTACHMENT_OWNER, "AttachmentError") {
        return error;
    }
    let code = error.field("code");
    let kind = code.and_then(|value| {
        AttachmentErrorCode::ALL
            .iter()
            .find(|c| value.0.iter().copied().eq(c.as_str().encode_utf16()))
    });
    let Some(kind) = kind else {
        let rendered = code.map_or_else(
            || "undefined".to_owned(),
            |s| {
                crate::js_text::to_json(&s.0)
                    .expect("JS string")
                    .get()
                    .to_owned()
            },
        );
        return NativeError::new(
            "",
            "Error",
            false,
            format!("unreachable variant: {rendered}").as_str().into(),
            None,
            [],
        );
    };
    use AttachmentErrorCode::*;
    let media: WireText = media.wire_value().into();
    let detail = match kind {
        V_IMAGE_DIMENSION_TOO_LARGE => {
            contract::dimension_limit(&digits(limits.f_maxImageDimension).0)
        }
        V_IMAGE_TOO_MANY_PIXELS => contract::pixel_limit(&digits(limits.f_maxImagePixels).0),
        V_IMAGE_TOO_LARGE | V_IMAGES_TOO_LARGE => contract::IMAGES_TOO_LARGE.into(),
        V_UNSUPPORTED_IMAGE_TYPE => contract::unsupported_type(&media.0),
        V_INVALID_IMAGE => contract::INVALID_IMAGE.into(),
        V_IMAGE_TYPE_MISMATCH if sniffed => contract::signature_mismatch(&media.0),
        V_IMAGE_TYPE_MISMATCH => contract::extension_mismatch(&extension.0, &media.0),
        V_ATTACHMENT_WRITE_FAILED
            if error.message.0.windows(b"16-bit PNG".len()).any(|s| {
                s.iter()
                    .zip(b"16-bit PNG")
                    .all(|(&u, b)| u8::try_from(u).is_ok_and(|c| c.eq_ignore_ascii_case(b)))
            }) =>
        {
            contract::BIT_DEPTH.into()
        }
        V_ATTACHMENT_WRITE_FAILED
        | V_TOO_MANY_IMAGES
        | V_INVALID_IMAGE_BASE64
        | V_INVALID_FILE_BASE64
        | V_INVALID_ATTACHMENT_REF
        | V_ATTACHMENT_CORRUPT
        | V_ATTACHMENT_NOT_FOUND
        | V_ATTACHMENT_READ_FAILED
        | V_IMAGE_REQUEST_TOO_LARGE
        | V_ATTACHMENT_PROJECTION_UNSUPPORTED
        | V_ATTACHMENT_FILES_UNSUPPORTED => return error,
    };
    AttachmentError(
        &contract::save_error(&path.0, &detail.0),
        &kind.as_str().into(),
        Some(NativeCause::from_error(error)),
    )
}
