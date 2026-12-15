use ported_runtime::desktop_profile::DesktopProfile;
use serde_json::{json, Value};
use std::path::PathBuf;

fn main() {
    let homes: Vec<PathBuf> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let states: Vec<Value> = homes
        .iter()
        .map(|home| {
            let profile = DesktopProfile::open(home).unwrap();
            json!({
                "native": profile.native_theme_preference().ok().flatten().unwrap_or_default(),
                "document": profile.theme_bootstrap().ok().flatten()
            })
        })
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &states).unwrap();
}
