#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_contains(p_parent: &[u16], p_child: &[u16]) -> bool {
    return (((p_parent == &[47u16][..]) || (p_child == p_parent)) || (p_child).starts_with(({ let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_parent); template_units.extend_from_slice(crate::scalar_declarations::port_path_2dc9188639bf::C_sep); template_units }).as_slice()));
}

