// Generated from the released JSONL migration parser.
const WORK_CHUNK: usize = 1048576;
const OBJECT_ERROR: &str = "corrupt session log: first line is not a JSON object";
const INTEGER_ERROR: &str = "corrupt session log: header version is not a non-negative safe integer";
const HEADER_FRAME_ERROR: &str = "corrupt Zstandard session log: first frame is not exactly one header line";
const TORN_RECORD: &str = "corrupt Zstandard session log: complete frame contains a torn JSONL record";
const COMMIT: &str = "turn/end";
const EMPTY_PLAIN: &str = "empty or header-less session log";
const EMPTY_ZSTD: &str = "empty or header-less Zstandard session log";
fn invalid_json(subject: &str) -> String { format!("corrupt session log: {} is not valid JSON", subject) }
fn version_mismatch(source: u64, stored: u64) -> String { format!("resolved JSONL source filename identifies v{}, but its header identifies v{}", source, stored) }
