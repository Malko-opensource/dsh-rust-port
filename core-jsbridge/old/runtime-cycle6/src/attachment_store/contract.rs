use crate::error_classes::{NativeCause,NativeError,port_error_713e480fd4f9::AttachmentError};
pub(super) const NAME_BYTES: usize = 255;
pub(super) fn invalid_file_ref() -> NativeError { AttachmentError(&"File attachment reference is invalid.".into(), &"INVALID_ATTACHMENT_REF".into(), None) }
pub(super) const FILE_NAMES: &str = "files";
pub(super) const FILE_NAMES_SHARD: usize = 2;
pub(super) const FILE_OBJECTS: &str = "file-objects";
pub(super) const FILE_OBJECTS_SHARD: usize = 2;
pub(super) const CHUNK_BYTES: usize = 1 << 16;
pub(super) fn missing_file() -> NativeError { AttachmentError(&"File attachment object is missing.".into(), &"ATTACHMENT_NOT_FOUND".into(), None) }
pub(super) fn read_failed(cause: NativeCause) -> NativeError { AttachmentError(&"Unable to read file attachment.".into(), &"ATTACHMENT_READ_FAILED".into(), Some(cause)) }
pub(super) fn corrupt_file() -> NativeError { AttachmentError(&"Stored file attachment failed integrity verification.".into(), &"ATTACHMENT_CORRUPT".into(), None) }
pub(super) fn invalid_prepared() -> NativeError { AttachmentError(&"Prepared attachment bytes do not match their reference.".into(), &"ATTACHMENT_CORRUPT".into(), None) }
pub(super) fn digest_mismatch() -> NativeError { AttachmentError(&"Attachment bytes do not match their publication digest.".into(), &"ATTACHMENT_CORRUPT".into(), None) }
pub(super) fn corrupt_object() -> NativeError { AttachmentError(&"Stored attachment failed integrity verification.".into(), &"ATTACHMENT_CORRUPT".into(), None) }
pub(super) fn write_failed(cause: NativeCause) -> NativeError { AttachmentError(&"Unable to persist attachment.".into(), &"ATTACHMENT_WRITE_FAILED".into(), Some(cause)) }
pub(super) const STAGING: &str = "tmp";
pub(super) fn invalid_encoded_image() -> NativeError { AttachmentError(&"Image upload is not canonical base64.".into(), &"INVALID_IMAGE_BASE64".into(), None) }
pub(super) fn invalid_encoded_file() -> NativeError { AttachmentError(&"File upload is not canonical base64.".into(), &"INVALID_FILE_BASE64".into(), None) }
