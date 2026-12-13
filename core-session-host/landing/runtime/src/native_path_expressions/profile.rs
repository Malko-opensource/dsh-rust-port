use crate::{native_path_ops::Flavor,wire::WireText};
pub fn overlay_absolute(text: &str) -> bool {
    let value = super::port_index_ed505c0d4273::expr_33213bd0451937aa9d::<std::convert::Infallible>(Flavor::host(), || Ok(WireText(text.encode_utf16().collect())));
    match value { Ok(value) => value, Err(never) => match never {} }
}
pub fn specifier_absolute(text: &str) -> bool {
    let value = super::port_compatibility_preflight_4b08c2cf469a::expr_33213bd0451937aa9d::<std::convert::Infallible>(Flavor::host(), || Ok(WireText(text.encode_utf16().collect())));
    match value { Ok(value) => value, Err(never) => match never {} }
}
pub fn specifier_relative(text: &str) -> bool {
    let value = super::port_compatibility_preflight_4b08c2cf469a::expr_fd21e6de9ecc0168c4::<std::convert::Infallible>(Flavor::host(), || Ok(WireText(text.encode_utf16().collect())));
    match value { Ok(value) => value, Err(never) => match never {} }
}
