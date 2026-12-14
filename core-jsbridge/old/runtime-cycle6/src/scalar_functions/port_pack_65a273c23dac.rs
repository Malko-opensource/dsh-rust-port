#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_packageNameOf(p_specifier: &[u16]) -> Vec<u16> {
    let parts_first = &(crate::scalar_ops::split_units(p_specifier, &[47u16][..]));
    let v_first = parts_first.get(0).cloned().unwrap_or_else(|| (p_specifier).to_vec());
    let v_second = parts_first.get(1).cloned().unwrap_or_else(|| ((&[] as &[u16])).to_vec());
    return (if (v_first.as_slice()).starts_with(&[64u16][..]) { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(v_first.as_slice()); template_units.extend_from_slice(&[47u16][..]); template_units.extend_from_slice(v_second.as_slice()); template_units } } else { (v_first.as_slice()).to_vec() });
}

