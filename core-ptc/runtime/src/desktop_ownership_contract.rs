use std::path::{Path,PathBuf};
pub(super) fn profile(home:&Path)->PathBuf{home.join("profiles").join("desktop")}
pub(super) const LOCK_NAME:&str="lock";
pub(super) const INVALID:&str="desktop project: profile lock is not a regular file";
pub(super) const ACTIVE:&str="desktop project: another profile operation is active";
