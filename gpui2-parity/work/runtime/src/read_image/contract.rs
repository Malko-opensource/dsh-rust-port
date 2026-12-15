use crate::wire::WireText;
pub(super) fn by_extension(value: &str) -> Option<&'static str> {
    match value {
        ".png" => Some("image/png"),
        ".jpg" => Some("image/jpeg"),
        ".jpeg" => Some("image/jpeg"),
        ".webp" => Some("image/webp"),
        ".gif" => Some("image/gif"),
        _ => None,
    }
}
pub(super) const PNG_SIGNATURE: &[u8] = &[137, 80, 78, 71, 13, 10, 26, 10];
pub(super) const JPEG_SIGNATURE: &[u8] = &[255, 216, 255];
pub(super) fn no_route(requestedPath: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("cannot read \"".encode_utf16());
    out.extend_from_slice(requestedPath);
    out.extend("\" as an image: the current model route could not be resolved".encode_utf16());
    WireText(out)
}
pub(super) fn unsupported_route(requestedPath: &[u16], model: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("cannot read \"".encode_utf16());
    out.extend_from_slice(requestedPath);
    out.extend("\" as an image: model \"".encode_utf16());
    out.extend_from_slice(model);
    out.extend("\" does not declare image input; switch to an image-capable model to read images".encode_utf16());
    WireText(out)
}
pub(super) fn deployment(displayPath: &[u16], mediaType: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("cannot read \"".encode_utf16());
    out.extend_from_slice(displayPath);
    out.extend("\": ".encode_utf16());
    out.extend_from_slice(mediaType);
    out.extend(" images are not accepted by this deployment".encode_utf16());
    WireText(out)
}
pub(super) fn same_scale(x: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("multiply coordinates by ".encode_utf16());
    out.extend_from_slice(x);
    WireText(out)
}
pub(super) fn axis_scale(x: &[u16], y: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("multiply x coordinates by ".encode_utf16());
    out.extend_from_slice(x);
    out.extend(" and y coordinates by ".encode_utf16());
    out.extend_from_slice(y);
    WireText(out)
}
pub(super) fn scaled(width: &[u16], height: &[u16], advice: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend(" (downscaled from ".encode_utf16());
    out.extend_from_slice(width);
    out.extend("x".encode_utf16());
    out.extend_from_slice(height);
    out.extend(" px; ".encode_utf16());
    out.extend_from_slice(advice);
    out.extend(" to locate features in the original file)".encode_utf16());
    WireText(out)
}
pub(super) fn envelope(displayPath: &[u16], mediaType: &[u16], width: &[u16], height: &[u16], bytes: &[u16], scaled: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("<path>".encode_utf16());
    out.extend_from_slice(displayPath);
    out.extend("</path>\u{a}<type>image</type>\u{a}<content>\u{a}".encode_utf16());
    out.extend_from_slice(mediaType);
    out.extend(" image, ".encode_utf16());
    out.extend_from_slice(width);
    out.extend("x".encode_utf16());
    out.extend_from_slice(height);
    out.extend(" px, ".encode_utf16());
    out.extend_from_slice(bytes);
    out.extend(" bytes".encode_utf16());
    out.extend_from_slice(scaled);
    out.extend("\u{a}</content>".encode_utf16());
    WireText(out)
}
pub(super) fn save_error(displayPath: &[u16], detail: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("cannot read \"".encode_utf16());
    out.extend_from_slice(displayPath);
    out.extend("\": ".encode_utf16());
    out.extend_from_slice(detail);
    WireText(out)
}
pub(super) fn dimension_limit(maxImageDimension: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("at least one image side exceeds the ".encode_utf16());
    out.extend_from_slice(maxImageDimension);
    out.extend("px limit; downscale the image and read the smaller copy".encode_utf16());
    WireText(out)
}
pub(super) fn pixel_limit(maxImagePixels: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("the image exceeds the ".encode_utf16());
    out.extend_from_slice(maxImagePixels);
    out.extend("-pixel decoded-size limit; downscale the image and read the smaller copy".encode_utf16());
    WireText(out)
}
pub(super) const IMAGES_TOO_LARGE: &str = "the image cannot be stored within the deployment's byte limits; downscale the image and read the smaller copy";
pub(super) fn unsupported_type(mediaType: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend_from_slice(mediaType);
    out.extend(" images are not accepted by this deployment".encode_utf16());
    WireText(out)
}
pub(super) const INVALID_IMAGE: &str = "the bytes do not decode as a supported PNG/JPEG/WebP/GIF image; the file may be truncated or corrupt";
pub(super) fn signature_mismatch(mediaType: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("the file signature claims ".encode_utf16());
    out.extend_from_slice(mediaType);
    out.extend(", but the bytes decode as a different image format; the file may be corrupt".encode_utf16());
    WireText(out)
}
pub(super) fn extension_mismatch(extension: &[u16], mediaType: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("the ".encode_utf16());
    out.extend_from_slice(extension);
    out.extend(" extension declares ".encode_utf16());
    out.extend_from_slice(mediaType);
    out.extend(", but the bytes use a different image format; rename the file to match its actual format if it is PNG/JPEG/WebP/GIF, or convert it to one of those formats".encode_utf16());
    WireText(out)
}
pub(super) const BIT_DEPTH: &str = "the 16-bit PNG could not be converted to the normalized 8-bit sRGB form; convert it to an 8-bit PNG/JPEG/WebP and retry";
pub(super) const DESCRIPTOR: &str = "{\"name\":\"read_image\",\"description\":\"Read a PNG/JPEG/WebP/GIF file and return the image itself. Large images are downscaled automatically; do not install image libraries or create thumbnails to inspect an image.\",\"parameters\":{\"type\":\"object\",\"properties\":{\"file_path\":{\"type\":\"string\",\"description\":\"Path to the image file, resolved by the filesystem backend.\"}},\"required\":[\"file_path\"]},\"output\":{\"schema\":{\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"path\":{\"type\":\"string\",\"description\":\"Canonical absolute path in the filesystem execution world.\"},\"image\":{\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"attachmentId\":{\"type\":\"string\"},\"mediaType\":{\"type\":\"string\",\"enum\":[\"image/png\",\"image/jpeg\",\"image/webp\",\"image/gif\"]},\"bytes\":{\"type\":\"integer\"},\"width\":{\"type\":\"integer\"},\"height\":{\"type\":\"integer\"},\"name\":{\"type\":\"string\"},\"originalDimensions\":{\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"width\":{\"type\":\"integer\"},\"height\":{\"type\":\"integer\"}},\"required\":[\"width\",\"height\"]}},\"required\":[\"attachmentId\",\"mediaType\",\"bytes\",\"width\",\"height\"]}},\"required\":[\"path\",\"image\"]}}}";
pub(super) const EMPTY_PATH: &str = "file_path must be a non-empty string";
pub(super) fn unsupported_extension(file_path: &[u16], extension: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("cannot read \"".encode_utf16());
    out.extend_from_slice(file_path);
    out.extend("\": the ".encode_utf16());
    out.extend_from_slice(extension);
    out.extend(" extension does not declare a supported image format; read_image accepts PNG/JPEG/WebP/GIF files, including extension-less files in those formats".encode_utf16());
    WireText(out)
}
pub(super) fn no_store(file_path: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("cannot read \"".encode_utf16());
    out.extend_from_slice(file_path);
    out.extend("\" as an image: no attachment service is mounted".encode_utf16());
    WireText(out)
}
pub(super) fn unknown_content(displayPath: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("cannot read \"".encode_utf16());
    out.extend_from_slice(displayPath);
    out.extend("\": the file content is not a supported image format; read_image accepts PNG/JPEG/WebP/GIF".encode_utf16());
    WireText(out)
}
pub(super) fn call_title(file_path: &[u16]) -> WireText {
    let mut out = Vec::new();
    out.extend("Read image ".encode_utf16());
    out.extend_from_slice(file_path);
    WireText(out)
}
