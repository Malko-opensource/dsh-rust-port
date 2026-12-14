#![allow(non_snake_case,unused_parens,dead_code)]

fn re_0() -> &'static crate::scalar_pattern::Pattern {
    static PATTERN: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    PATTERN.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]+\z", &[0, 61, 62], true))
}

fn re_1() -> &'static crate::scalar_pattern::Pattern {
    static PATTERN: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    PATTERN.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x01\x03\x05\x07\x09]+\z", &[0, 45, 46, 48, 58, 65, 91, 95, 96, 97, 123], true))
}

pub fn f_encodeBase64Url(p_bytes: &[u8]) -> Vec<u16> {
    re_0().replace((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((super::encode(((p_bytes).to_vec()).as_slice(), "base64")).as_slice(), (&[43u16] as &[u16]), (&[45u16] as &[u16]), true)).as_slice(), (&[47u16] as &[u16]), (&[95u16] as &[u16]), true)).as_slice(), (&[] as &[u16]), false)
}

pub fn f_decodeBase64Url(p_value: &[u16]) -> Option<Vec<u8>> {
    if (!(re_1().test(p_value)) || (((p_value).len() % 4usize) == 1usize)) { return None; }
    let v_padding = ((&[61u16] as &[u16])).repeat(((4usize - ((p_value).len() % 4usize)) % 4usize));
    let v_bytes = super::decode_base64(([(crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_value, (&[45u16] as &[u16]), (&[43u16] as &[u16]), true)).as_slice(), (&[95u16] as &[u16]), (&[47u16] as &[u16]), true)).as_slice(), v_padding.as_slice()].concat()).as_slice());
    if ((f_encodeBase64Url(v_bytes.as_slice())).as_slice() == p_value) { Some((v_bytes.as_slice()).to_vec()) } else { None }
}

