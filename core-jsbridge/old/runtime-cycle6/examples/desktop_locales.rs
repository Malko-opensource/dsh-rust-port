use ported_runtime::{desktop_locale as locale, wire::WireText};
use serde::Deserialize;
use std::{fs, io::stdin, path::PathBuf};

#[derive(Deserialize)]
struct Inputs {
    tags: Vec<String>,
    startups: Vec<(Option<String>, Vec<String>)>,
    formats: Vec<(WireText, Vec<(WireText, WireText)>)>,
    updates: Vec<(String, WireText, String)>,
    caches: Vec<(PathBuf, Option<String>)>,
}

fn main() {
    let cases: Inputs = serde_json::from_reader(stdin().lock()).unwrap();
    let dictionaries: Vec<_> = cases.tags.iter().map(|tag| locale::resolve(tag)).collect();
    let startups: Vec<_> = cases
        .startups
        .iter()
        .map(|(pref, langs)| locale::startup(pref.as_deref(), langs).id)
        .collect();
    let formats: Vec<_> = cases
        .formats
        .iter()
        .map(|(template, entries)| {
            locale::format_message(&template.0, |key| {
                entries
                    .iter()
                    .find(|(name, _)| name.0 == key)
                    .map(|(_, value)| value.0.as_slice())
            })
        })
        .collect();
    let updates: Vec<_> = cases
        .updates
        .iter()
        .map(|(tag, version, platform)| {
            locale::update_ready(locale::resolve(tag).messages, version, platform)
        })
        .collect();
    let caches: Vec<_> = cases
        .caches
        .iter()
        .map(|(data, write)| {
            let before = locale::read_cache(data).map(|lang| lang.id);
            if let Some(tag) = write {
                locale::write_cache(data, locale::resolve(tag));
            }
            let after = locale::read_cache(data).map(|lang| lang.id);
            (
                before,
                after,
                fs::read(data.join("desktop").join("locale-cache")).ok(),
            )
        })
        .collect();
    // Serialize directly to preserve raw UTF-16 escapes in formatter results.
    serde_json::to_writer(
        std::io::stdout().lock(),
        &(dictionaries, startups, formats, updates, caches),
    )
    .unwrap();
}
