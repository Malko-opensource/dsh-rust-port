use super::{AttachmentRef,Target,ResizePolicy,number};
pub const TRANSFORM_VERSION:&str="request-image-v7";
pub(super) fn descriptor(attachment:&AttachmentRef,target:&Target,policy:ResizePolicy)->String{let mut out=String::new();
out.push_str("{\"transformVersion\":");
out.push_str(&(serde_json::to_string(TRANSFORM_VERSION).unwrap()));
out.push_str(",\"attachmentId\":");
out.push_str(&(crate::js_text::to_json(&attachment.f_attachmentId.value().0).unwrap().get().to_owned()));
out.push_str(",\"targetWidth\":");
out.push_str(&(number(target.f_width.get())));
out.push_str(",\"targetHeight\":");
out.push_str(&(number(target.f_height.get())));
out.push_str(",\"maxImageBytes\":");
out.push_str(&(number(target.f_maxImageBytes.get())));
out.push_str(",\"imageTargetBytes\":");
out.push_str(&(number(target.f_imageTargetBytes.get())));
out.push_str(",\"resize\":{\"minShrinkFactor\":");
out.push_str(&(number(policy.min_shrink_factor)));
out.push_str(",\"byteHeadroom\":");
out.push_str(&(number(policy.byte_headroom)));
out.push_str("},\"encoding\":{\"webpQualities\":");
out.push_str(&(serde_json::to_string(super::super::contract::IMAGE_ENCODING_QUALITIES).unwrap()));
out.push_str(",\"webpEffort\":");
out.push_str(&(super::super::contract::WEBP_ENCODING_EFFORT.to_string()));
out.push_str(",\"jpegQualities\":");
out.push_str(&(serde_json::to_string(super::super::contract::IMAGE_ENCODING_QUALITIES).unwrap()));
out.push_str(",\"order\":[\"alpha:webp\",\"opaque:jpeg\"],\"colourspace\":\"srgb\"}}");
out
}
pub(super) fn cache_path(root:&std::path::Path,hash:&str)->std::path::PathBuf{root.join("request-images").join(&hash[..2]).join(hash)}
pub(super) const DEFAULT_REQUEST_IMAGE_MIN_SHRINK_FACTOR:f64=1.1_f64;
pub(super) const DEFAULT_REQUEST_IMAGE_BYTE_HEADROOM:f64=0.95_f64;
