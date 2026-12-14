use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("STREAM_POLL_HOLD_MS", true, false, D::Number(f64::from_bits(0x40c3880000000000))),
    ("STREAM_BATCH_MAX", true, false, D::Number(f64::from_bits(0x4050000000000000))),
    ("STREAM_BATCH_WINDOW_MS", true, false, D::Number(f64::from_bits(0x4010000000000000))),
    ("STREAM_POLL_SLACK_MS", true, false, D::Number(f64::from_bits(0x409f400000000000))),
    ("VIEWER_READ_TIMEOUT_MS", true, false, D::Number(f64::from_bits(0x40d86a0000000000))),
];
