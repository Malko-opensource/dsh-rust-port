#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ImMediaKind {
    #[serde(rename = "image")] V_image,
    #[serde(rename = "file")] V_file,
    #[serde(rename = "audio")] V_audio,
    #[serde(rename = "video")] V_video,
}
impl T_ImMediaKind {
    pub const ALL: &'static [Self] = &[Self::V_image, Self::V_file, Self::V_audio, Self::V_video];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_image => "image",
            Self::V_file => "file",
            Self::V_audio => "audio",
            Self::V_video => "video",
        }
    }
}
