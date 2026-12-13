//! Local identity sampled for a desktop account call.

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClientMetadata<'a> {
    pub(crate) version: &'static str,
    pub(crate) locale: &'a str,
    pub(crate) timezone_offset_seconds: i32,
}

pub(crate) fn desktop_client_version() -> Result<&'static str, &'static str> {
    option_env!("DSH_CLIENT_VERSION")
        .filter(|version| !version.is_empty())
        .ok_or("desktop account: this application build carries no DSH_CLIENT_VERSION")
}

pub(crate) fn desktop_client_metadata(locale: &str) -> Result<ClientMetadata<'_>, &'static str> {
    Ok(ClientMetadata {
        version: desktop_client_version()?,
        locale,
        timezone_offset_seconds: ported_runtime::desktop_locale::local_offset_seconds(),
    })
}
