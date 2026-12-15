//! The desktop host shares the configured Harness data directory with the original runtime.
use crate::{
    js_text,
    workspaces::{input_path, path_units},
};
use std::path::{Component, Path, PathBuf};

pub fn resolve_home(
    os_home: &Path,
    configured: Option<&Path>,
    env_home: Option<&Path>,
) -> Result<PathBuf, String> {
    let env_path = env_home.map(path_units).transpose()?;
    let selected = match (configured, env_path) {
        (Some(path), _) => path_units(path)?,
        (None, Some(units)) if !js_text::trim(&units).is_empty() => units,
        _ => path_units(&os_home.join(".dsh"))?,
    };
    let expanded = if selected == [126] {
        os_home.to_owned()
    } else if selected.first() == Some(&126) && matches!(selected.get(1), Some(47 | 92)) {
        // Node path.join appends even when the second string begins with a separator.
        let mut text = path_units(os_home)?;
        text.push(std::path::MAIN_SEPARATOR as u16);
        text.extend_from_slice(&selected[2..]);
        input_path(&text)?
    } else {
        input_path(&selected)?
    };
    let absolute = std::path::absolute(if expanded.as_os_str().is_empty() {
        Path::new(".")
    } else {
        &expanded
    })
    .map_err(|e| e.to_string())?;
    let mut path = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::ParentDir => {
                path.pop();
            }
            Component::CurDir => {}
            _ => path.push(component.as_os_str()),
        }
    }
    Ok(path)
}
