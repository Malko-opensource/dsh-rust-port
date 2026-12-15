pub use crate::scalar_functions::port_sanitize_4eac7cac6ce4::{f_normalizeTerminalText as normalize_terminal_text, C_CONTROLLED_PROMPT as CONTROLLED_PROMPT, C_PROMPT_MARKER_PREFIX as PROMPT_MARKER_PREFIX};
pub use crate::wire_records::port_sanitize_4eac7cac6ce4::T_SanitizedChunk as SanitizedChunk;
const ESC: u16 = 27;
const BEL: u16 = 7;
const OSC: u16 = 93;
const CSI: u16 = 91;
const SLASH: u16 = 92;
const CR: u16 = 13;
fn final_csi(unit: u16) -> bool { (64..=126).contains(&unit) }
