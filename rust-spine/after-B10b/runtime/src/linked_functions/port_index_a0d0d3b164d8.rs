#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

fn f_linked_import_0(a0: &[u16]) -> bool { crate::scalar_functions::port_index_a0d0d3b164d8::f_isWindowsStylePath(a0) }

fn f_linked_import_1(a0: &[u16]) -> bool { crate::scalar_functions::port_index_a0d0d3b164d8::f_isAbsoluteWorkspacePath(a0) }

fn compiled_linked_expression_at_5452_pattern_0() -> &'static crate::scalar_pattern::Pattern { static P: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new(); P.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x03][\x08][\x08][\x05][\x07]{0,1}[\x01]", &[0, 58, 59, 104, 105, 112, 113, 115, 116, 117], true)) }

fn compiled_linked_expression_at_5452_pattern_1() -> &'static crate::scalar_pattern::Pattern { static P: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new(); P.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x01\x03]{2}", &[0, 47, 48, 92, 93], true)) }

fn compiled_linked_expression_at_5452_pattern_2() -> &'static crate::scalar_pattern::Pattern { static P: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new(); P.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x00\x02]", &[0, 32, 127, 128], true)) }

pub(crate) fn f_linked_expression_at_1259(p_cwd: &[u16]) -> Vec<u16> {
    return (if (f_linked_import_0(p_cwd) && (crate::scalar_ops::index(p_cwd, &[92u16][..], false) >= 0.0)) { (&[92u16][..]).to_vec() } else { (&[47u16][..]).to_vec() });
}

pub(crate) fn f_linked_expression_at_1853(p_path: &[u16], p_home: &[u16]) -> bool {
    return (f_linked_import_0(p_path) || f_linked_import_0(p_home));
}

pub(crate) fn f_linked_expression_at_5452(p_base: &[u16], p_path: &[u16]) -> bool {
    return (((((!compiled_linked_expression_at_5452_pattern_0().test(p_base)) && (!(p_base).starts_with(&[100u16, 115u16, 104u16, 45u16, 97u16, 112u16, 112u16, 58u16, 47u16, 47u16, 97u16, 112u16, 112u16, 47u16][..]))) || (!f_linked_import_1(p_path))) || compiled_linked_expression_at_5452_pattern_1().test(p_path)) || compiled_linked_expression_at_5452_pattern_2().test(p_path));
}

