use crate::external_window_contract::EXTERNAL_NAVIGATION_SCHEMES;
use tauri::Url;

#[derive(Debug, PartialEq)]
pub(crate) enum Route {
    App,
    External,
    Deny,
}

pub(crate) fn route(url: &Url, local_http_scheme: Option<&str>) -> Route {
    let app_origin = (url.scheme() == "tauri" && url.host_str() == Some("localhost"))
        || (Some(url.scheme()) == local_http_scheme && url.host_str() == Some("tauri.localhost"));
    if app_origin && url.username().is_empty() && url.password().is_none() && url.port().is_none() {
        return Route::App;
    }
    match (url.scheme(), url.host_str()) {
        (_, Some("tauri.localhost" | "ipc.localhost")) => Route::Deny,
        (scheme, Some(_)) if EXTERNAL_NAVIGATION_SCHEMES.contains(&scheme) => Route::External,
        _ => Route::Deny,
    }
}

pub(crate) fn open_external(url: Url) {
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(error) = open::that(url.as_str()) {
            eprintln!("Unable to open the system browser: {error}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn main_document_routes() {
        for (target, expected) in [
            ("tauri://localhost/index.html", Route::App),
            ("http://tauri.localhost/#tab", Route::App),
            ("https://tauri.localhost/history", Route::Deny),
            ("https://example.test/link", Route::External),
            ("http://127.0.0.1:8123/path?q=1", Route::External),
            ("http://ipc.localhost/invoke", Route::Deny),
            ("https://tauri.localhost:9000/", Route::Deny),
            ("http://user@tauri.localhost/", Route::Deny),
            ("file:///C:/file", Route::Deny),
            ("mailto:a@example.test", Route::Deny),
        ] {
            assert_eq!(
                route(&Url::parse(target).unwrap(), Some("http")),
                expected,
                "{target}"
            );
        }
        let secure = Url::parse("https://tauri.localhost/").unwrap();
        assert_eq!(route(&secure, Some("https")), Route::App);
        assert_eq!(route(&secure, None), Route::Deny);
    }
}
