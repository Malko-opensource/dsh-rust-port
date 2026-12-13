#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ImageInputErrorCode {
    #[serde(rename = "MODEL_DOES_NOT_SUPPORT_IMAGES")] V_MODEL_DOES_NOT_SUPPORT_IMAGES,
    #[serde(rename = "IMAGE_UNSUPPORTED_FORMAT")] V_IMAGE_UNSUPPORTED_FORMAT,
}
impl T_ImageInputErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_MODEL_DOES_NOT_SUPPORT_IMAGES, Self::V_IMAGE_UNSUPPORTED_FORMAT];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_MODEL_DOES_NOT_SUPPORT_IMAGES => "MODEL_DOES_NOT_SUPPORT_IMAGES",
            Self::V_IMAGE_UNSUPPORTED_FORMAT => "IMAGE_UNSUPPORTED_FORMAT",
        }
    }
}
