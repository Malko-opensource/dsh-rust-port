#![allow(non_snake_case, non_upper_case_globals, unused_parens, dead_code)]

pub fn f_instructionContentSha1(p_content: &[u16]) -> Vec<u16> {
    super::encode(&super::sha1(&[String::from_utf16_lossy(p_content).into_bytes()]), "hex")
}

pub fn f_trimmedInstructionDigest(p_content: &[u16]) -> Vec<u16> {
    f_instructionContentSha1((crate::scalar_ops::trim(p_content).to_vec()).as_slice())
}

