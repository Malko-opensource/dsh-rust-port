use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("MAX_IMAGE_BYTES", true, false, D::Number(f64::from_bits(0x4180000000000000))),
    ("DEFAULT_STREAM_IDLE_TIMEOUT_MS", true, false, D::Number(f64::from_bits(0x41124f8000000000))),
    ("DEFAULT_CONTEXT_WINDOW", true, false, D::Number(f64::from_bits(0x412e848000000000))),
    ("DEFAULT_MAX_TOKENS", true, false, D::Number(f64::from_bits(0x410f400000000000))),
    ("DEFAULT_MAX_INLINE_REQUEST_IMAGE_BYTES", true, false, D::Number(f64::from_bits(0x4174000000000000))),
    ("DEFAULT_IMAGE_OFFLOAD_BYTE_QUANTUM", true, false, D::Number(f64::from_bits(0x4190000000000000))),
    ("DEFAULT_INLINE_IMAGE_OFFLOAD_BYTE_QUANTUM", true, false, D::Number(f64::from_bits(0x4164000000000000))),
    ("DEFAULT_IMAGE_OFFLOAD_COUNT_QUANTUM", true, false, D::Number(f64::from_bits(0x4034000000000000))),
    ("DEFAULT_FILE_EXPIRY_SECONDS", true, false, D::Number(f64::from_bits(0x4122750000000000))),
    ("DEFAULT_FILE_REFRESH_MARGIN_SECONDS", true, false, D::Number(f64::from_bits(0x40ac200000000000))),
    ("DEFAULT_FILE_QUOTA_CLEANUP_BATCH", true, false, D::Number(f64::from_bits(0x4059000000000000))),
    ("MAX_FILE_UPLOAD_CONCURRENCY", true, false, D::Number(f64::from_bits(0x4008000000000000))),
    ("MAX_FILE_UPLOAD_RETRIES", true, false, D::Number(f64::from_bits(0x4000000000000000))),
    ("DEFAULT_FILE_UPLOAD_RETRY_DELAY_MS", true, false, D::Number(f64::from_bits(0x407f400000000000))),
    ("DEFAULT_FILES_API_TIMEOUT_MS", true, false, D::Number(f64::from_bits(0x40d3880000000000))),
];
