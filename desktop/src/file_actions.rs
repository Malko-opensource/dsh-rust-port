//! Trusted-window original-file operations (original file-actions.ts):
//! `fileSave` downloads a captured source into Downloads or a chosen path,
//! `clipboardImageRead` reads a remote original image for the clipboard.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::{ipc::InvokeBody, Manager, Webview};
use tokio::io::AsyncWriteExt;

const SAVE_HEADER: &str = "x-dsh-file-save";

fn owner(webview: &Webview) -> Result<u64, String> {
    // assertMainApplication: the primary window's top document only.
    if !crate::shell_window::primary_document(webview) {
        return Err("Rejected Platform command".into());
    }
    Ok(webview.state::<crate::native_documents::Requests>().epoch())
}

fn same_document(webview: &Webview, epoch: u64) -> bool {
    crate::shell_window::primary_document(webview)
        && webview.state::<crate::native_documents::Requests>().epoch() == epoch
}

fn duration_ms(name: &str, fallback: u64) -> Result<Duration, String> {
    let value = match std::env::var(name) {
        Ok(text) => text.trim().parse::<f64>().unwrap_or(f64::NAN),
        Err(_) => fallback as f64,
    };
    if value.fract() != 0.0 || !(1_000.0..=2_147_483_647.0).contains(&value) {
        return Err(format!(
            "{name} must be an integer from 1000 through 2147483647"
        ));
    }
    Ok(Duration::from_millis(value as u64))
}

fn image_limit() -> Result<usize, String> {
    let value = match std::env::var("DSH_DESKTOP_IMAGE_READ_MAX_BYTES") {
        Ok(text) => text.trim().parse::<f64>().unwrap_or(f64::NAN),
        Err(_) => (64 * 1024 * 1024) as f64,
    };
    if value.fract() != 0.0 || !(1.0..=9_007_199_254_740_991.0).contains(&value) {
        return Err("DSH_DESKTOP_IMAGE_READ_MAX_BYTES must be a positive integer".into());
    }
    Ok(value as usize)
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .referer(false)
        .build()
        .map_err(|error| error.to_string())
}

// ---------------------------------------------------------------------------
// clipboardImageRead

fn checked_image_url(value: &str) -> Result<reqwest::Url, String> {
    let url = reqwest::Url::parse(value).map_err(|_| "Invalid image URL".to_string())?;
    // The in-process Host serves no loopback HTTP origin, so only the scheme and
    // credential rules of the original apply.
    if !matches!(url.scheme(), "https" | "http")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Invalid image URL".into());
    }
    Ok(url)
}

#[tauri::command]
pub(crate) async fn shell_clipboard_image_read(
    webview: Webview,
    url: Value,
) -> Result<tauri::ipc::Response, String> {
    let epoch = owner(&webview)?;
    let Some(value) = url.as_str() else {
        return Err("Invalid image URL".into());
    };
    let mut url = checked_image_url(value)?;
    let timeout = duration_ms("DSH_DESKTOP_IMAGE_READ_TIMEOUT_MS", 30_000)?;
    let limit = image_limit()?;
    let client = client()?;
    let read = async {
        let mut redirects = 0;
        let mut response = loop {
            let response = client
                .get(url.clone())
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if ![301, 302, 303, 307, 308].contains(&response.status().as_u16()) {
                break response;
            }
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok());
            let (Some(location), true) = (location, redirects < 20) else {
                return Err("Invalid image redirect".to_string());
            };
            url = checked_image_url(
                url.join(location)
                    .map_err(|_| "Invalid image URL")?
                    .as_str(),
            )?;
            redirects += 1;
        };
        if !response.status().is_success() {
            return Err("Original image unavailable".to_string());
        }
        let media_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_owned();
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
            if !same_document(&webview, epoch) {
                return Err("This operation was aborted".to_string());
            }
            if bytes.len() + chunk.len() > limit {
                return Err("Original image exceeds the download limit".to_string());
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok((media_type, bytes))
    };
    let (media_type, bytes) = tokio::time::timeout(timeout, read)
        .await
        .map_err(|_| "The operation was aborted due to timeout".to_string())??;
    owner(&webview)?;
    if !same_document(&webview, epoch) {
        return Err("This operation was aborted".into());
    }
    // Length-prefixed media type, then the original bytes (desktop-file-actions.js).
    let mut body = Vec::with_capacity(4 + media_type.len() + bytes.len());
    body.extend_from_slice(&(media_type.len() as u32).to_le_bytes());
    body.extend_from_slice(media_type.as_bytes());
    body.extend_from_slice(&bytes);
    Ok(tauri::ipc::Response::new(body))
}

// ---------------------------------------------------------------------------
// fileSave

#[derive(Debug, PartialEq)]
struct SaveRequest {
    url: reqwest::Url,
    name: Option<String>,
    media_type: Option<String>,
    save_as: bool,
}

fn save_request(value: &Value) -> Result<SaveRequest, String> {
    let invalid = || "Invalid file save request".to_string();
    let object = value.as_object().ok_or_else(invalid)?;
    let text = |key: &str| -> Result<Option<String>, String> {
        match object.get(key) {
            None => Ok(None),
            Some(Value::String(s)) => Ok(Some(s.clone())),
            Some(_) => Err(invalid()),
        }
    };
    let url = text("url")?.ok_or_else(invalid)?;
    let name = text("name")?;
    let media_type = text("mediaType")?;
    let save_as = match object.get("mode").and_then(Value::as_str) {
        Some("download") => false,
        Some("saveAs") => true,
        _ => return Err(invalid()),
    };
    let url = reqwest::Url::parse(&url).map_err(|_| "Invalid URL".to_string())?;
    if !matches!(url.scheme(), "https" | "http" | "blob" | "data")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Unsupported file source".into());
    }
    Ok(SaveRequest {
        url,
        name,
        media_type,
        save_as,
    })
}

fn decode_header(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn disposition_name(header: Option<&str>) -> Option<String> {
    let header = header?;
    header.split(';').map(str::trim).find_map(|part| {
        let value = part.strip_prefix("filename=")?;
        Some(value.trim_matches('"').to_owned()).filter(|v| !v.is_empty())
    })
}

fn url_name(url: &reqwest::Url) -> Option<String> {
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    url.path_segments()?
        .next_back()
        .filter(|s| !s.is_empty())
        .and_then(|s| decode_header(s))
}

/// The first free `name`, `name (1)`, ... in `directory`, created exclusively.
fn reserve(directory: &Path, name: &str) -> Result<PathBuf, String> {
    let (stem, extension) = match name.rfind('.') {
        Some(dot) if dot > 0 => (&name[..dot], &name[dot..]),
        _ => (name, ""),
    };
    for index in 0u32.. {
        let candidate = if index == 0 {
            directory.join(format!("{stem}{extension}"))
        } else {
            directory.join(format!("{stem} ({index}){extension}"))
        };
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(_) => return Ok(candidate),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
    unreachable!()
}

enum Body {
    Page(Vec<u8>),
    Remote(reqwest::Response),
}

#[tauri::command]
pub(crate) async fn shell_file_save(
    webview: Webview,
    request: tauri::ipc::Request<'_>,
) -> Result<Value, String> {
    let epoch = owner(&webview)?;
    // blob: and data: bytes are read by the page; http(s) is fetched natively.
    let (save, page) = match request.body() {
        InvokeBody::Json(args) => (
            save_request(args.get("request").unwrap_or(&Value::Null))?,
            None,
        ),
        InvokeBody::Raw(bytes) => {
            let header = request
                .headers()
                .get(SAVE_HEADER)
                .and_then(|v| v.to_str().ok())
                .and_then(decode_header)
                .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                .ok_or("Invalid file save request")?;
            (save_request(&header)?, Some(bytes.clone()))
        }
    };
    let remote = matches!(save.url.scheme(), "http" | "https");
    if remote == page.is_some() {
        return Err("Invalid file save request".into());
    }
    let started = duration_ms("DSH_DESKTOP_FILE_DOWNLOAD_TIMEOUT_MS", 300_000)?;
    let (body, header_type, header_name) = match page {
        Some(bytes) => (Body::Page(bytes), None, None),
        None => {
            let response = tokio::time::timeout(started, client()?.get(save.url.clone()).send())
                .await
                .map_err(|_| "File download timed out".to_string())?
                .map_err(|_| "File download interrupted".to_string())?;
            if !response.status().is_success() {
                return Err("File download interrupted".into());
            }
            let header = |name| {
                response
                    .headers()
                    .get(name)
                    .and_then(|v: &reqwest::header::HeaderValue| v.to_str().ok())
                    .map(str::to_owned)
            };
            let media = header(reqwest::header::CONTENT_TYPE);
            let disposition =
                disposition_name(header(reqwest::header::CONTENT_DISPOSITION).as_deref());
            (Body::Remote(response), media, disposition)
        }
    };
    if !same_document(&webview, epoch) {
        return Ok(json!({"status": "cancelled"}));
    }
    let name = crate::file_drag_files::file_name(
        save.name
            .as_deref()
            .or(header_name.as_deref())
            .or(url_name(&save.url).as_deref()),
        header_type
            .as_deref()
            .filter(|t| !t.is_empty())
            .or(save.media_type.as_deref())
            .unwrap_or(""),
        None,
    );
    let downloads = webview
        .app_handle()
        .path()
        .download_dir()
        .map_err(|e| e.to_string())?;
    let (destination, reserved) = if save.save_as {
        let window = webview.window();
        let chosen = rfd::AsyncFileDialog::new()
            .set_parent(&window)
            .set_can_create_directories(true)
            .set_directory(&downloads)
            .set_file_name(&name)
            .save_file()
            .await;
        match chosen {
            Some(handle) => (handle.path().to_owned(), false),
            None => return Ok(json!({"status": "cancelled"})),
        }
    } else {
        tokio::fs::create_dir_all(&downloads)
            .await
            .map_err(|e| e.to_string())?;
        let directory = downloads.clone();
        let reserved = tauri::async_runtime::spawn_blocking(move || reserve(&directory, &name))
            .await
            .map_err(|e| e.to_string())??;
        (reserved, true)
    };
    // A save-as target is replaced only after every byte arrived.
    let partial = if reserved {
        destination.clone()
    } else {
        let mut name = destination.file_name().unwrap_or_default().to_owned();
        name.push(format!(".{}.part", uuid::Uuid::new_v4()));
        destination.with_file_name(name)
    };
    let written = async {
        let mut file = tokio::fs::File::create(&partial)
            .await
            .map_err(|e| e.to_string())?;
        match body {
            Body::Page(bytes) => file.write_all(&bytes).await.map_err(|e| e.to_string())?,
            Body::Remote(mut response) => {
                while let Some(chunk) = response
                    .chunk()
                    .await
                    .map_err(|_| "File download interrupted".to_string())?
                {
                    if !same_document(&webview, epoch) {
                        return Ok(false);
                    }
                    file.write_all(&chunk).await.map_err(|e| e.to_string())?;
                }
            }
        }
        file.sync_all().await.map_err(|e| e.to_string())?;
        Ok::<_, String>(same_document(&webview, epoch))
    }
    .await;
    let result = match written {
        Ok(true) if !reserved => tokio::fs::rename(&partial, &destination)
            .await
            .map(|_| true)
            .map_err(|e| e.to_string()),
        other => other,
    };
    match result {
        Ok(true) => {
            owner(&webview)?;
            Ok(json!({"status": "saved", "path": destination.to_string_lossy()}))
        }
        other => {
            if let Err(cleanup) = tokio::fs::remove_file(&partial).await {
                if cleanup.kind() != std::io::ErrorKind::NotFound {
                    return Err(format!(
                        "File download failed and its partial file could not be removed: {cleanup}"
                    ));
                }
            }
            match other {
                Ok(_) => Ok(json!({"status": "cancelled"})),
                Err(error) => Err(error),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_requests_follow_the_original_shape_and_schemes() {
        let ok = save_request(
            &json!({"url":"blob:http://tauri.localhost/x","mode":"saveAs","name":"a.png"}),
        )
        .unwrap();
        assert!(ok.save_as && ok.name.as_deref() == Some("a.png") && ok.media_type.is_none());
        for bad in [
            json!(null),
            json!({"url":"https://a/b"}),
            json!({"url":"https://a/b","mode":"open"}),
            json!({"url":"https://a/b","mode":"download","name":1}),
            json!({"url":3,"mode":"download"}),
        ] {
            assert_eq!(save_request(&bad).unwrap_err(), "Invalid file save request");
        }
        for bad in [
            "file:///etc/passwd",
            "https://user:pw@example.com/a",
            "ftp://example.com/a",
        ] {
            assert_eq!(
                save_request(&json!({"url":bad,"mode":"download"})).unwrap_err(),
                "Unsupported file source"
            );
        }
    }

    #[test]
    fn image_urls_reject_credentials_and_other_schemes() {
        assert!(checked_image_url("https://example.com/a.png").is_ok());
        for bad in [
            "data:image/png,x",
            "https://u:p@example.com/a",
            "blob:https://x/y",
            "nope",
        ] {
            assert_eq!(checked_image_url(bad).unwrap_err(), "Invalid image URL");
        }
    }

    #[test]
    fn download_reservations_count_up_from_the_plain_name() {
        let dir = tempfile::tempdir().unwrap();
        let first = reserve(dir.path(), "a.txt").unwrap();
        let second = reserve(dir.path(), "a.txt").unwrap();
        assert_eq!(first.file_name().unwrap(), "a.txt");
        assert_eq!(second.file_name().unwrap(), "a (1).txt");
    }

    #[test]
    fn header_and_disposition_names_decode() {
        assert_eq!(
            decode_header("%7B%22a%22%3A1%7D").as_deref(),
            Some("{\"a\":1}")
        );
        assert_eq!(
            disposition_name(Some("attachment; filename=\"r.pdf\"")).as_deref(),
            Some("r.pdf")
        );
        assert_eq!(
            url_name(&reqwest::Url::parse("https://x/a/b%20c.png").unwrap()).as_deref(),
            Some("b c.png")
        );
    }
}
