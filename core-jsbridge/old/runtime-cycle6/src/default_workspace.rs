// Generated from TypeScript. String values are borrowed UTF-16 code units.

#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_DEFAULT_WORKSPACE_DIRECTORY: &[u16] = &[100, 101, 102, 97, 117, 108, 116, 45, 119, 111, 114, 107, 115, 112, 97, 99, 101];

pub fn f_workspaceDisplayTitle<'a>(p_title: &'a [u16], p_localizedDefault: &'a [u16]) -> &'a [u16] {
    (if (p_title == C_DEFAULT_WORKSPACE_DIRECTORY) { p_localizedDefault } else { p_title })
}
