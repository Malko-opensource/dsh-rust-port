#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_CONTEXT_SUMMARY_MAX_CHARS: f64 = f64::from_bits(0x405e000000000000);

pub fn f_boundContextSummary(p_summary: &[u16]) -> Vec<u16> {
    return (if (((p_summary).len() as f64) <= C_CONTEXT_SUMMARY_MAX_CHARS) { (p_summary).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(p_summary, f64::from_bits(0x0000000000000000), Some((C_CONTEXT_SUMMARY_MAX_CHARS - f64::from_bits(0x3ff0000000000000)))).to_vec()).as_slice()); template_units.extend_from_slice(&[8230u16][..]); template_units } });
}

