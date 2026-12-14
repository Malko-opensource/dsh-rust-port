#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_DEEPSEEK_SEARCH_API_PROVIDER_ID: &[u16] = &[100u16, 101u16, 101u16, 112u16, 115u16, 101u16, 101u16, 107u16, 45u16, 115u16, 101u16, 97u16, 114u16, 99u16, 104u16, 45u16, 97u16, 112u16, 105u16];

pub const C_DEEPSEEK_WEB_API_BASE_URL: &[u16] = &[104u16, 116u16, 116u16, 112u16, 115u16, 58u16, 47u16, 47u16, 97u16, 112u16, 105u16, 46u16, 100u16, 101u16, 101u16, 112u16, 115u16, 101u16, 101u16, 107u16, 46u16, 99u16, 111u16, 109u16, 47u16, 118u16, 49u16, 47u16, 116u16, 111u16, 111u16, 108u16, 115u16];

pub const C_DEEPSEEK_DEFAULT_COUNT: f64 = f64::from_bits(0x4024000000000000);

pub const C_DEEPSEEK_SEARCH_REQUESTS_PER_SECOND: f64 = f64::from_bits(0x4014000000000000);

pub(crate) fn f_isPositiveInteger(p_value: f64) -> bool {
    return (crate::scalar_ops::integer(p_value) && (p_value > f64::from_bits(0x0000000000000000)));
}

