use ported_runtime::{desktop_profile::DesktopProfile, session_history::Window};
use serde::Deserialize;
use serde_json::{json, value::RawValue};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Deserialize)]
struct Case {
    home: PathBuf,
}

fn main() {
    let case: Case = serde_json::from_reader(std::io::stdin()).unwrap();
    let result = (|| -> Result<_, String> {
        let profile = DesktopProfile::open(&case.home)?;
        let store = profile.session_store(&case.home)?;
        let projections = profile.projection_registry()?;
        let mut pages = BTreeMap::new();
        let headers = store.headers()?;
        let mut ids = Vec::new();
        for header in headers {
            let id = String::from_utf16(&header.id.0).map_err(|e| e.to_string())?;
            ids.push(id.clone());
            let page = store.read_history(&header).and_then(|s| {
                let page = s.observed_page(
                    &Window {
                        max_messages: Some(10000),
                        ..Default::default()
                    },
                    &header,
                    projections.as_ref(),
                )?;
                serde_json::value::to_raw_value(&page).map_err(|e| e.to_string())
            });
            let value: Box<RawValue> = match page {
                Ok(raw) => raw,
                Err(e) => serde_json::value::to_raw_value(&json!({"error":e})).unwrap(),
            };
            pages.insert(id, value);
        }
        Ok((ids, pages))
    })();
    match result {
        Ok(pair) => serde_json::to_writer(std::io::stdout(), &pair).unwrap(),
        Err(e) => println!("{}", json!({"error":e})),
    }
}
