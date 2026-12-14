use ported_runtime::desktop_profile::DesktopProfile;
use std::path::PathBuf;

fn main() {
    let homes: Vec<PathBuf> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let graphs: Vec<_> = homes
        .iter()
        .map(|home| DesktopProfile::open(home).and_then(|profile| profile.module_bootstrap()))
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &graphs).unwrap();
}
