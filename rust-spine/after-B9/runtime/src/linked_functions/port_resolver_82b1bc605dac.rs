#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_launchArgs(p_args: &[Vec<u16>], p_path: &[u16]) -> Vec<Vec<u16>> {
    fn f_vec_expr_0(p_arg: &[u16], p_path: &[u16]) -> bool {
        return (crate::scalar_ops::index(p_arg, crate::scalar_declarations::port_catalog_99b4c4d1d406::C_PATH_TOKEN, false) >= 0.0);
    }
    fn f_vec_expr_1(p_arg: &[u16], p_path: &[u16]) -> Vec<u16> {
        return crate::scalar_pattern::replace_text(p_arg, crate::scalar_declarations::port_catalog_99b4c4d1d406::C_PATH_TOKEN, p_path, true);
    }
    fn f_vec_expr_2(p_path: &[u16]) -> Vec<u16> {
        return (p_path).to_vec();
    }
    if p_args.iter().any(|item| f_vec_expr_0(item, p_path)) { p_args.iter().map(|item| f_vec_expr_1(item, p_path)).collect::<Vec<_>>() } else { { let mut out = Vec::new(); out.extend_from_slice(p_args); out.push(f_vec_expr_2(p_path)); out } }
}

