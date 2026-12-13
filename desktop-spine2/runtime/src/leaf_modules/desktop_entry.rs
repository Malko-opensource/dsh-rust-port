//! XDG desktop-entry fields and icon lookup for the Linux application catalogs
//! (`packages/util/native-command/src/desktop-entry.ts`). Paths follow `node:path`'s POSIX
//! rules: the catalogs that read desktop entries exist only on Linux.

use super::js_ops::{
    fs_path, index_of, object_order, posix_is_absolute, posix_join, split_lines, trim, units,
};

/// Installed application artwork.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesktopIcon {
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
}

/// The main `[Desktop Entry]` section's literal fields, in JavaScript object order (a later
/// duplicate key replaces the value and keeps the first position). Action sections and comments
/// are excluded; executable commands are not interpreted.
pub fn desktop_entry_fields(text: &[u16]) -> Vec<(Vec<u16>, Vec<u16>)> {
    let header = units("[Desktop Entry]");
    let mut main = false;
    let mut fields: Vec<(Vec<u16>, Vec<u16>)> = Vec::new();
    for line in split_lines(text) {
        let trimmed = trim(line);
        if trimmed.first() == Some(&(b'[' as u16)) {
            main = trimmed == header.as_slice();
            continue;
        }
        if !main || trimmed.first() == Some(&(b'#' as u16)) {
            continue;
        }
        let Some(separator) = index_of(trimmed, &[b'=' as u16], 0) else {
            continue;
        };
        if separator == 0 {
            continue;
        }
        let key = trim(&trimmed[..separator]).to_vec();
        let value = trim(&trimmed[separator + 1..]).to_vec();
        match fields.iter_mut().find(|(k, _)| *k == key) {
            Some(entry) => entry.1 = value,
            None => fields.push((key, value)),
        }
    }
    object_order(fields)
}

/// XDG application and icon roots in precedence order: `XDG_DATA_HOME` (or `~/.local/share`),
/// then the non-empty entries of `XDG_DATA_DIRS` (or `/usr/local/share:/usr/share`).
pub fn desktop_data_directories(
    home: &[u16],
    xdg_data_home: Option<&[u16]>,
    xdg_data_dirs: Option<&[u16]>,
) -> Vec<Vec<u16>> {
    let first = match xdg_data_home {
        Some(value) => value.to_vec(),
        None => posix_join(&[home, &units(".local"), &units("share")]),
    };
    let default_dirs = units("/usr/local/share:/usr/share");
    let dirs = xdg_data_dirs.unwrap_or(&default_dirs);
    let mut out = vec![first];
    out.extend(
        super::js_ops::split(dirs, &[b':' as u16])
            .into_iter()
            .filter(|d| !d.is_empty())
            .map(<[u16]>::to_vec),
    );
    out
}

/// Reads an installed PNG or SVG icon; absent paths, directories and unreadable files have none.
fn read_icon(path: &[u16]) -> Option<DesktopIcon> {
    let content_type = if path.ends_with(&units(".png")) {
        "image/png"
    } else if path.ends_with(&units(".svg")) {
        "image/svg+xml"
    } else {
        return None;
    };
    let path = fs_path(path);
    if !std::fs::metadata(&path).ok()?.is_file() {
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;
    Some(DesktopIcon {
        bytes,
        content_type,
    })
}

/// Resolves an absolute icon path, or an icon name installed under a data root's hicolor theme
/// (largest fixed size first, then scalable) or `pixmaps`.
pub fn desktop_application_icon(name: &[u16], directories: &[Vec<u16>]) -> Option<DesktopIcon> {
    if posix_is_absolute(name) {
        return read_icon(name);
    }
    let file = |extension: &str| {
        let mut file = name.to_vec();
        file.push(b'.' as u16);
        file.extend(units(extension));
        file
    };
    let icons = units("icons");
    let hicolor = units("hicolor");
    let apps = units("apps");
    for directory in directories {
        for size in ["512x512", "256x256", "128x128", "64x64", "48x48", "32x32"] {
            let size = units(size);
            for extension in ["png", "svg"] {
                let path =
                    posix_join(&[directory, &icons, &hicolor, &size, &apps, &file(extension)]);
                if let Some(icon) = read_icon(&path) {
                    return Some(icon);
                }
            }
        }
        let scalable = units("scalable");
        let path = posix_join(&[directory, &icons, &hicolor, &scalable, &apps, &file("svg")]);
        if let Some(icon) = read_icon(&path) {
            return Some(icon);
        }
        let pixmaps = units("pixmaps");
        for extension in ["png", "svg"] {
            if let Some(icon) = read_icon(&posix_join(&[directory, &pixmaps, &file(extension)])) {
                return Some(icon);
            }
        }
    }
    None
}
