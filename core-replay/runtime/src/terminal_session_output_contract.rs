pub use crate::wire_records::port_types_9acae1219813::{T_TerminalReadRequest as ReadRequest, T_TerminalReadResult as ReadResult, T_TerminalSendRead as SendRead};
const CHUNK_UNITS: usize = 4096;
const DEFAULT_OFFSET: f64 = 0.0;
const DEFAULT_COUNT: f64 = 500.0;
const OFFSET_ERROR: &str = "PTY read offset must be a non-negative safe integer";
const COUNT_ERROR: &str = "PTY read count must be a positive safe integer";
