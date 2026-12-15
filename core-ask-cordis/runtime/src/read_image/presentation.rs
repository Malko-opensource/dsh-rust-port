use super::{contract, AttachmentRef, Image, ImageDimensions, Output, RefDimensions};
use crate::wire::{MaybeMissing, WireNumber, WireText};
use crate::wire_records::port_types_ab8501ad3776::T_AdmittedPromptContentPart as Block;
use serde::Serialize;

pub(super) fn digits(value: WireNumber) -> WireText {
    crate::scalar_ops::number_text(value.get()).as_str().into()
}

// Number.prototype.toFixed(2) rounds the exact binary value, choosing the
// larger magnitude at a tie. The bounded, scaled significand fits in u128.
fn fixed_two(value: f64) -> WireText {
    if !value.is_finite() || value.abs() >= 1e21 {
        return crate::scalar_ops::number_text(value).as_str().into();
    }
    let bits = value.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1u64 << 52) - 1);
    let significand = if exponent == 0 {
        fraction
    } else {
        fraction | (1u64 << 52)
    };
    let shift = exponent.max(1) - 1023 - 52;
    let scaled = u128::from(significand) * 100;
    let cents = match shift {
        n if n >= 0 => scaled << n,
        n if n <= -128 => 0,
        n => (scaled + (1u128 << (-n - 1))) >> -n,
    };
    let sign = if value < 0.0 { "-" } else { "" };
    format!("{sign}{}.{:02}", cents / 100, cents % 100)
        .as_str()
        .into()
}

pub fn image_ref_from_value(image: &Image) -> AttachmentRef {
    AttachmentRef {
        f_attachmentId: image.f_attachmentId.clone().into(),
        f_mediaType: image.f_mediaType,
        f_bytes: image.f_bytes,
        f_width: image.f_width,
        f_height: image.f_height,
        f_name: match &image.f_name {
            MaybeMissing::Missing => MaybeMissing::Missing,
            MaybeMissing::Present(name) => MaybeMissing::Present(name.clone()),
        },
        f_originalDimensions: match &image.f_originalDimensions {
            MaybeMissing::Missing => MaybeMissing::Missing,
            MaybeMissing::Present(d) => MaybeMissing::Present(RefDimensions {
                f_width: d.f_width,
                f_height: d.f_height,
            }),
        },
    }
}
pub(super) fn stored_image(r: AttachmentRef) -> Image {
    Image {
        f_attachmentId: r.f_attachmentId.into_inner(),
        f_mediaType: r.f_mediaType,
        f_bytes: r.f_bytes,
        f_width: r.f_width,
        f_height: r.f_height,
        f_name: r.f_name,
        f_originalDimensions: match r.f_originalDimensions {
            MaybeMissing::Missing => MaybeMissing::Missing,
            MaybeMissing::Present(d) => MaybeMissing::Present(ImageDimensions {
                f_width: d.f_width,
                f_height: d.f_height,
            }),
        },
    }
}
pub fn format_image_read_output(path: &WireText, image: &Image) -> WireText {
    let scaled = match &image.f_originalDimensions {
        MaybeMissing::Missing => WireText(Vec::new()),
        MaybeMissing::Present(d) => {
            let x = fixed_two(d.f_width.get() / image.f_width.get());
            let y = fixed_two(d.f_height.get() / image.f_height.get());
            let advice = if x == y {
                contract::same_scale(&x.0)
            } else {
                contract::axis_scale(&x.0, &y.0)
            };
            contract::scaled(&digits(d.f_width).0, &digits(d.f_height).0, &advice.0)
        }
    };
    contract::envelope(
        &path.0,
        &WireText::from(image.f_mediaType.wire_value()).0,
        &digits(image.f_width).0,
        &digits(image.f_height).0,
        &digits(image.f_bytes).0,
        &scaled.0,
    )
}
pub fn render(value: &Output) -> [Block; 2] {
    [
        Block::from_text(format_image_read_output(&value.f_path, &value.f_image)),
        Block::from_image(image_ref_from_value(&value.f_image)),
    ]
}
#[derive(Serialize)]
pub struct PathMeta<'a> {
    pub path: &'a WireText,
}
pub fn presentation_meta(value: &Output) -> PathMeta<'_> {
    PathMeta {
        path: &value.f_path,
    }
}
#[derive(Serialize)]
pub struct Location {
    pub path: WireText,
}
#[derive(Serialize)]
pub struct CallCard {
    pub card: &'static str,
    pub title: WireText,
    pub kind: &'static str,
    pub locations: [Location; 1],
}
pub(super) fn call_card(path: WireText) -> CallCard {
    CallCard {
        card: "generic",
        title: contract::call_title(&path.0),
        kind: "read",
        locations: [Location { path }],
    }
}
