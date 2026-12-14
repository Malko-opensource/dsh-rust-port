use super::{AttachmentError, Code, ImageReference};
use std::path::{Path,PathBuf};

pub(crate) fn normalized_path<'a>(root: &Path, id: &'a str) -> Result<(PathBuf, &'a str), AttachmentError> {
    let hash = id.strip_prefix("sha256:").filter(|hash| hash.len() == 64
        && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
        .ok_or_else(|| AttachmentError::new(Code::V_INVALID_ATTACHMENT_REF, "Attachment reference is invalid."))?;
    Ok((root.join("objects").join(&hash[..2]).join(hash), hash))
}

pub(super) fn read_error(error: std::io::Error) -> AttachmentError {
    if crate::errno_predicates::port_store_98ead2638c19::io_at_18272(&error) { AttachmentError::new(Code::V_ATTACHMENT_NOT_FOUND, "Attachment object is missing.") }
    else { AttachmentError::new(Code::V_ATTACHMENT_READ_FAILED, "Unable to read image attachment.") }
}

pub(super) fn corrupt_digest() -> AttachmentError { AttachmentError::new(Code::V_ATTACHMENT_CORRUPT, "Stored attachment failed integrity verification.") }

pub(super) fn check_metadata(reference: &ImageReference, media_type: &str, bytes: u64, width: u32, height: u32) -> Result<(), AttachmentError> {
    if media_type != reference.media_type || bytes != reference.bytes || width != reference.width || height != reference.height {
        return Err(AttachmentError::new(Code::V_ATTACHMENT_CORRUPT, "Stored attachment metadata does not match its reference."));
    }
    Ok(())
}
