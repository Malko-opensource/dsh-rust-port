use crate::{js_text, wire::WireText};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct DesktopLocale {
    pub id: &'static str,
    pub messages: &'static DesktopMessages,
}

include!("desktop_locale_contract.rs");

pub fn local_offset_seconds() -> i32 {
    (chrono::Local::now().offset().local_minus_utc() / 60) * 60
}


fn dictionary(name: &str) -> Option<DesktopLocale> {
    let lower = name.to_lowercase();
    DICTIONARIES
        .iter()
        .find(|(key, _)| *key == lower)
        .map(|(_, locale)| *locale)
}

fn primary(tag: &str) -> &str {
    tag.split('-').next().unwrap_or_default()
}

pub fn resolve(tag: &str) -> DesktopLocale {
    dictionary(primary(tag)).unwrap_or(DesktopLocale {
        id: "en",
        messages: &EN,
    })
}

pub fn startup(preference: Option<&str>, languages: &[String]) -> DesktopLocale {
    preference
        .and_then(dictionary)
        .or_else(|| languages.iter().find_map(|tag| dictionary(primary(tag))))
        .unwrap_or_else(|| resolve("en"))
}

// Work on UTF-16 code units so a substitution preserves arbitrary JavaScript strings.
pub fn format_message<'a>(
    message: &[u16],
    mut lookup: impl FnMut(&[u16]) -> Option<&'a [u16]>,
) -> WireText {
    let mut result = Vec::with_capacity(message.len());
    let mut copied = 0;
    let mut opening = None;
    for (i, &unit) in message.iter().enumerate() {
        match unit {
            123 => opening = Some(i),
            125 => {
                if let Some(start) = opening.take() {
                    if i > start + 1 {
                        if let Some(value) = lookup(&message[start + 1..i]) {
                            result.extend_from_slice(&message[copied..start]);
                            result.extend_from_slice(value);
                            copied = i + 1;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    result.extend_from_slice(&message[copied..]);
    WireText(result)
}

#[derive(serde::Serialize)]
pub struct Confirmation {
    pub message: WireText,
    pub detail: &'static str,
}

pub fn update_ready(
    messages: &DesktopMessages,
    version: &WireText,
    platform: &str,
) -> Confirmation {
    let template: Vec<_> = messages.updateDownloadedTitle.encode_utf16().collect();
    Confirmation {
        message: format_message(&template, |key| {
            key.iter()
                .copied()
                .eq("version".encode_utf16())
                .then_some(version.0.as_slice())
        }),
        detail: if platform == "win32" {
            messages.updateDownloadedDetailWindows
        } else {
            messages.updateDownloadedDetail
        },
    }
}

pub fn read_cache(user_data: &Path) -> Option<DesktopLocale> {
    let path = user_data.join(CACHE[0]).join(CACHE[1]);
    let result = fs::read(path).and_then(|bytes| {
        let text: Vec<_> = String::from_utf8_lossy(&bytes).encode_utf16().collect();
        let id = String::from_utf16_lossy(js_text::trim(&text));
        let locale = resolve(&id);
        if locale.id == id {
            Ok(locale)
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "expected a canonical Desktop locale id",
            ))
        }
    });
    match result {
        Ok(locale) => Some(locale),
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                eprintln!("desktop locale cache: using system language because the cache could not be read: {error}");
            }
            None
        }
    }
}

pub fn write_cache(user_data: &Path, locale: DesktopLocale) {
    let result = (|| -> io::Result<()> {
        let directory = user_data.join(CACHE[0]);
        let mut dirs = fs::DirBuilder::new();
        let mut file = fs::OpenOptions::new();
        dirs.recursive(true);
        file.create(true).write(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
            dirs.mode(DIRECTORY_MODE);
            file.mode(FILE_MODE);
        }
        dirs.create(&directory)?;
        let mut output = file.open(directory.join(CACHE[1]))?;
        writeln!(output, "{}", locale.id)
    })();
    if let Err(error) = result {
        eprintln!(
            "desktop locale cache: language could not be saved for the next startup: {error}"
        );
    }
}
