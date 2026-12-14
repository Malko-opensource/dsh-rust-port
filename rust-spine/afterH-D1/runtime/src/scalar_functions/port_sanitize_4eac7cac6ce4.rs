#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_PROMPT_MARKER_PREFIX: &[u16] = &[49u16, 51u16, 51u16, 59u16, 68u16, 59u16];

pub const C_CONTROLLED_PROMPT: &[u16] = &[100u16, 115u16, 104u16, 62u16, 32u16];

pub fn f_normalizeTerminalText(p_text: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_text, &[13u16, 10u16][..], &[10u16][..], true)).as_slice(), &[13u16][..], &[10u16][..], true)).as_slice(), &[7u16][..], (&[] as &[u16]), true);
}

