// Generated from the identical JSONL and SQLite Session path functions.
use std::path::{Path,PathBuf};
pub use crate::session_files::{project_key,segment as encode_segment};
pub fn project_dir(root:&Path,cwd:Option<&[u16]>)->Result<PathBuf,String>{
    Ok(match cwd { None => root.join("_no-cwd"), Some(cwd) => root.join(project_key(cwd)?) })
}
pub fn session_dir(root:&Path,cwd:Option<&[u16]>,id:&[u16])->Result<PathBuf,String>{
    Ok(project_dir(root, cwd)?.join(encode_segment(id)?))
}
#[allow(non_snake_case)]
pub fn f_sessionFormatLogFilename(value:f64) -> Result<Vec<u16>, crate::error_classes::NativeError> {
    let value = crate::session_format_json::numeric_version(value, &[83u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16, 32u16, 108u16, 111u16, 103u16, 32u16, 103u16, 101u16, 110u16, 101u16, 114u16, 97u16, 116u16, 105u16, 111u16, 110u16, 32u16, 118u16, 101u16, 114u16, 115u16, 105u16, 111u16, 110u16])?;
    if value == 0.0 { return Ok(vec![115u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16, 46u16, 106u16, 115u16, 111u16, 110u16, 108u16]); }
    let mut text = vec![115u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16, 46u16, 118u16];
    text.extend(crate::scalar_ops::number_text(value).encode_utf16());
    text.extend_from_slice(&[46u16, 106u16, 115u16, 111u16, 110u16, 108u16]);
    Ok(text)
}
#[allow(non_snake_case)]
pub fn f_parseSessionFormatLogFilename(text:&[u16]) -> Option<f64> {
    static RE: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    let capture = RE.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x10][\x06][\x10][\x10][\x08][\x0e][\x0d](?:[\x01][\x12]([\x04][\x03-\x04]*)){0,1}[\x01][\x09][\x10][\x0e][\x0d][\x0b]\z", &[0, 46, 47, 48, 49, 58, 101, 102, 105, 106, 107, 108, 109, 110, 111, 112, 115, 116, 118, 119], true)).capture(text, 1)?;
    let Some(capture) = capture else { return Some(0.0); };
    let number = crate::scalar_ops::number_from_units(capture);
    crate::scalar_ops::safe_integer(number).then_some(number)
}
