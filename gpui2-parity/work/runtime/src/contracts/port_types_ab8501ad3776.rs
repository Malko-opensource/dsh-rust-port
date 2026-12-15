#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ImageMediaType {
    #[serde(rename = "image/png")] V_image_png,
    #[serde(rename = "image/jpeg")] V_image_jpeg,
    #[serde(rename = "image/webp")] V_image_webp,
    #[serde(rename = "image/gif")] V_image_gif,
}
impl T_ImageMediaType {
    pub const ALL: &'static [Self] = &[Self::V_image_png, Self::V_image_jpeg, Self::V_image_webp, Self::V_image_gif];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_image_png => "image/png",
            Self::V_image_jpeg => "image/jpeg",
            Self::V_image_webp => "image/webp",
            Self::V_image_gif => "image/gif",
        }
    }
}
