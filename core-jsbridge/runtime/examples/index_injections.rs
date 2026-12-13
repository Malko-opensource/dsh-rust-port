//! Reference comparison driver for the installed Windows profile and source fixtures.
use std::{
    io::{self, Read},
    path::PathBuf,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let value: serde_json::Value = serde_json::from_str(&input)?;
    let output = if let Some(home) = value["profileHome"].as_str() {
        let profile =
            ported_runtime::desktop_profile::PreparedDesktopProfile::prepare(&PathBuf::from(home))?
                .start()?;
        let graph = profile.module_bootstrap()?;
        let rows = profile.index_injections(&graph)?;
        serde_json::json!({"graph":graph,"rows":rows,"gateway":profile.gateway_stream_services()?})
    } else {
        let rows = value["entries"].as_array().ok_or("missing entries")?;
        serde_json::to_value(ported_runtime::index_injections::collect_desktop_owner(
            rows,
            &value["graph"],
        )?)?
    };
    println!("{}", serde_json::to_string(&output)?);
    Ok(())
}
