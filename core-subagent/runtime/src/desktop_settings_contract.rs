pub const VERSION:&str="1";
pub const CHANNELS:&[&str]=&["nightly","stable"];
pub const PATH:&[&str]=&["desktop","settings.json"];
pub(super) fn missing_channel()->super::ChannelSettings {
    super::ChannelSettings { channel:"stable", unlocked:false, config_version:"0" }
}
pub(super) fn channel_settings(versioned:bool,unlocked_value:Option<bool>,channel_value:Option<&'static str>)->super::ChannelSettings {
    let config_version = if versioned { VERSION } else { "0" };
    let unlocked = config_version == VERSION && unlocked_value.is_some() && unlocked_value.unwrap_or(false);
    let channel = if unlocked && channel_value.is_some() { channel_value.expect("validated channel") } else { "stable" };
    super::ChannelSettings { channel, unlocked, config_version }
}
pub fn configuration_failure(kind:&str,reason:Option<&str>,field:Option<&str>)->&'static str{
    if Some(kind) != Some("invalid") {return "read";}
    if (reason == Some("field") && field == Some("channel")) { "channel" } else { "format" }
}
