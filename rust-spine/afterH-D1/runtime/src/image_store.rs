//! Header-only reads from the original content-addressed attachment store.
mod contract;
pub(crate) use contract::normalized_path as normalized_object_path;

use crate::contracts::port_error_713e480fd4f9::T_AttachmentErrorCode as Code;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageReference {
    pub attachment_id: String,
    pub media_type: String,
    pub bytes: u64,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize)]
pub struct AttachmentError {
    pub code: Code,
    pub message: &'static str,
}

impl AttachmentError {
    fn new(code: Code, message: &'static str) -> Self {
        Self { code, message }
    }
    fn invalid_image() -> Self {
        Self::new(
            Code::V_INVALID_IMAGE,
            "Unsupported or malformed image data.",
        )
    }
}

pub fn read_image(root: &Path, reference: &ImageReference) -> Result<Vec<u8>, AttachmentError> {
    let (path, hash) = contract::normalized_path(root, &reference.attachment_id)?;
    let data = fs::read(path).map_err(contract::read_error)?;
    let digest = Sha256::digest(&data);
    if digest
        .iter()
        .enumerate()
        .any(|(i, &byte)| u8::from_str_radix(&hash[2 * i..2 * i + 2], 16) != Ok(byte))
    {
        return Err(contract::corrupt_digest());
    }
    let facts = crate::raster::probe_image(&data).map_err(|_| AttachmentError::invalid_image())?;
    contract::check_metadata(
        reference,
        facts.media_type.wire_value(),
        data.len() as u64,
        facts.width as u32,
        facts.height as u32,
    )?;
    Ok(data)
}
