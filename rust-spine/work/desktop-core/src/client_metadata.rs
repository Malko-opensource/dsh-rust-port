//! Local identity sampled for a desktop account call.

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientMetadata<'a> {
    pub version: &'static str,
    pub locale: &'a str,
    pub timezone_offset_seconds: i32,
}

pub fn desktop_client_version() -> Result<&'static str, &'static str> {
    option_env!("DSH_CLIENT_VERSION")
        .filter(|version| !version.is_empty())
        .ok_or("desktop account: this application build carries no DSH_CLIENT_VERSION")
}

pub fn desktop_client_metadata(locale: &str) -> Result<ClientMetadata<'_>, &'static str> {
    Ok(ClientMetadata {
        version: desktop_client_version()?,
        locale,
        timezone_offset_seconds: ported_runtime::desktop_locale::local_offset_seconds(),
    })
}
