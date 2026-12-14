use crate::native_path_ops::{extname, Flavor};
use crate::wire::WireText;
use crate::string_lookups::port_package_meta_d8a83869dc03::T_ICON_MEDIA_TYPES;
pub(super) const MAX_BYTES: usize = 262144;
pub(super) fn media_type(path: &str) -> Option<String> {
    let extension = extname(Flavor::host(), &WireText(path.encode_utf16().collect()));
    let lower: Vec<u16> = String::from_utf16_lossy(&extension.0).to_lowercase().encode_utf16().collect();
    String::from_utf16(T_ICON_MEDIA_TYPES.get(Some(&lower))?).ok()
}
