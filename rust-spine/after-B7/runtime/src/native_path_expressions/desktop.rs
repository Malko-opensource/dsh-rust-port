use crate::{native_path_ops::Flavor,wire::WireText,workspaces};
use std::path::{Path,PathBuf};
pub fn packaged_update_path(directory: &Path) -> Result<PathBuf,String> {
    let value = super::port_update_coordinator_0e30c209f7b4::expr_2c14977f351f19855c(Flavor::host(), || workspaces::path_units(directory).map(WireText))?;
    workspaces::input_path(&value.0)
}
