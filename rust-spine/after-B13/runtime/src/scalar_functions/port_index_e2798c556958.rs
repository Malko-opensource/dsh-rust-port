#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_PERSONA_PREFIX_SECTION: &[u16] = &[100u16, 101u16, 112u16, 108u16, 111u16, 121u16, 109u16, 101u16, 110u16, 116u16, 58u16, 112u16, 101u16, 114u16, 115u16, 111u16, 110u16, 97u16, 45u16, 112u16, 114u16, 101u16, 102u16, 105u16, 120u16];

pub const C_PERSONA_SUFFIX_SECTION: &[u16] = &[100u16, 101u16, 112u16, 108u16, 111u16, 121u16, 109u16, 101u16, 110u16, 116u16, 58u16, 112u16, 101u16, 114u16, 115u16, 111u16, 110u16, 97u16, 45u16, 115u16, 117u16, 102u16, 102u16, 105u16, 120u16];

pub const C_TOOL_ORDER_REST: &[u16] = &[60u16, 117u16, 110u16, 108u16, 105u16, 115u16, 116u16, 101u16, 100u16, 45u16, 116u16, 111u16, 111u16, 108u16, 115u16, 62u16];

pub(crate) fn f_compareNames(p_a: &[u16], p_b: &[u16]) -> f64 {
    return (if (p_a < p_b) { f64::from_bits(0xbff0000000000000) } else { (if (p_a > p_b) { f64::from_bits(0x3ff0000000000000) } else { f64::from_bits(0x0000000000000000) }) });
}

