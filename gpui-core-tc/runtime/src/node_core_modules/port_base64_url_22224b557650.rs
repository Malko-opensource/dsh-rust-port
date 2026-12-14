#![allow(non_snake_case,unused_parens,dead_code)]

fn re_0() -> &'static crate::scalar_pattern::Pattern {
    static PATTERN: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    PATTERN.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]+\z", &[0, 61, 62], true))
}

pub fn f_base64Url(p_value: &[u8]) -> Vec<u16> {
    re_0().replace((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((super::encode(((p_value).to_vec()).as_slice(), "base64")).as_slice(), (&[43u16] as &[u16]), (&[45u16] as &[u16]), true)).as_slice(), (&[47u16] as &[u16]), (&[95u16] as &[u16]), true)).as_slice(), (&[] as &[u16]), false)
}

pub fn f_fromBase64Url(p_text: &[u16]) -> Vec<u8> {
    super::decode_base64(([(crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_text, (&[45u16] as &[u16]), (&[43u16] as &[u16]), true)).as_slice(), (&[95u16] as &[u16]), (&[47u16] as &[u16]), true)).as_slice(), (((&[61u16] as &[u16])).repeat(((4usize - ((p_text).len() % 4usize)) % 4usize))).as_slice()].concat()).as_slice())
}

