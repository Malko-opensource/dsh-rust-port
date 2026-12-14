// Generated from the pinned Office provider, conversion queue and output reader.
pub const MAX_CONCURRENT_CONVERSIONS: u64 = 2;
pub const MAX_QUEUED_JOBS: u64 = 8;
pub const MAX_READERS: u64 = 32;
pub const MAX_SOURCE_BYTES: u64 = 104857600;
pub const MAX_BACKGROUND_CONVERSIONS: u64 = 1;
pub const MAX_CACHED_ENTRIES: u64 = 8;
pub const MAX_CACHED_BYTES: u64 = 134217728;
pub const MAX_SOURCE_ENTRIES: u64 = 64;
pub const MAX_INPUT_BYTES: u64 = 52428800;
pub const MAX_OUTPUT_BYTES: u64 = 104857600;
pub const PROBE_OFFSET: u64 = 0;
pub const PROBE_LENGTH: usize = 1;
pub const PDF_OPERATION: &str = r#"{"kind":"pdf"}"#;
pub const SCRATCH_PREFIX: &str = "dsh-office-kit-";
pub const PDF_FILENAME: &str = "converted.pdf";
pub const PDF_TAIL: usize = 1024;
pub const PDF_END: &[u8] = b"%%EOF";
pub const PNG_SIGNATURE: &[u8] = &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
pub const FAILED: &str = "Office conversion failed.";
pub const CANCELLED: &str = "The document preview was cancelled.";
pub const NONREGULAR: &str = "The converter output is not a regular file.";
pub const TOO_LARGE: &str = "The converter output exceeds its byte limit.";
pub const CHANGED: &str = "The converter output changed while it was read.";
pub const MALFORMED_PDF: &str = "The converter did not produce a complete PDF.";
pub const MALFORMED_PNG: &str = "The converter did not produce a PNG image.";
pub fn engine_reason(code: &str) -> super::Reason { match code {
    "input-too-large" => super::Reason::V_input_too_large,
    "output-too-large" => super::Reason::V_output_too_large,
    "invalid-document" => super::Reason::V_invalid_document,
    "unsupported-format" => super::Reason::V_unsupported_format,
    "invalid-output" => super::Reason::V_invalid_output,
    "timeout" => super::Reason::V_timeout,
    "unavailable" => super::Reason::V_unavailable,
    _ => super::Reason::V_failed,
} }
pub fn reservation(size: Option<u64>, input_limit: u64) -> u64 { u64::max(1u64, size.unwrap_or(input_limit)) }
#[allow(unused_parens)]
pub fn reader_capacity(reader_limit: u64, background: bool) -> u64 { if background { (reader_limit - 1u64) } else { reader_limit } }
#[allow(unused_parens)]
pub fn eligible(in_use: u64, reserved: u64, background: bool, background_running: u64, limits: &super::Limits) -> bool { (((in_use + reserved) <= limits.max_source_bytes) && (!background || (background_running < u64::min(limits.max_background_conversions, u64::max(1u64, (limits.max_concurrent_conversions - 1u64)))))) }
