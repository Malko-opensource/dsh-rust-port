#![allow(non_snake_case, non_upper_case_globals, unused_parens, dead_code)]

pub fn f_workspaceWriteSid(p_workspaceRoot: &[u16]) -> Vec<u16> {
    let v_digest = super::sha256(&[String::from_utf16_lossy(p_workspaceRoot).into_bytes()]);
    let v_first = (((u32::from_le_bytes((v_digest.as_slice())[0..4].try_into().expect("checked digest width")) as f64) % f64::from_bits(0x41cfffffff800000)) + f64::from_bits(0x3ff0000000000000));
    let v_second = (((u32::from_le_bytes((v_digest.as_slice())[4..8].try_into().expect("checked digest width")) as f64) % f64::from_bits(0x41cfffffff800000)) + f64::from_bits(0x3ff0000000000000));
    [&[83u16, 45u16, 49u16, 45u16, 52u16, 45u16][..], crate::scalar_ops::number_text(v_first).encode_utf16().collect::<Vec<_>>().as_slice(), &[45u16][..], crate::scalar_ops::number_text(v_second).encode_utf16().collect::<Vec<_>>().as_slice(), &[][..]].concat()
}

pub fn f_tempWriteSid(p_tempDir: &[u16]) -> Vec<u16> {
    let v_digest = super::sha256(&[String::from_utf16_lossy(&[116u16, 101u16, 109u16, 112u16, 0u16][..]).into_bytes(), String::from_utf16_lossy(p_tempDir).into_bytes()]);
    let v_first = (((u32::from_le_bytes((v_digest.as_slice())[0..4].try_into().expect("checked digest width")) as f64) % f64::from_bits(0x41cfffffff800000)) + f64::from_bits(0x3ff0000000000000));
    let v_second = (((u32::from_le_bytes((v_digest.as_slice())[4..8].try_into().expect("checked digest width")) as f64) % f64::from_bits(0x41cfffffff800000)) + f64::from_bits(0x3ff0000000000000));
    [&[83u16, 45u16, 49u16, 45u16, 52u16, 45u16][..], crate::scalar_ops::number_text(v_first).encode_utf16().collect::<Vec<_>>().as_slice(), &[45u16][..], crate::scalar_ops::number_text(v_second).encode_utf16().collect::<Vec<_>>().as_slice(), &[45u16, 49u16][..]].concat()
}

