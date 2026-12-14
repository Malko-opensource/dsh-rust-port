#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_DEEPSEEK_PROVIDER_ID: &[u16] = &[100u16, 101u16, 101u16, 112u16, 115u16, 101u16, 101u16, 107u16, 45u16, 111u16, 102u16, 102u16, 105u16, 99u16, 105u16, 97u16, 108u16];

pub const C_DEEPSEEK_DEFAULT_BASE_URL: &[u16] = &[104u16, 116u16, 116u16, 112u16, 115u16, 58u16, 47u16, 47u16, 97u16, 112u16, 105u16, 46u16, 100u16, 101u16, 101u16, 112u16, 115u16, 101u16, 101u16, 107u16, 46u16, 99u16, 111u16, 109u16, 47u16, 97u16, 110u16, 116u16, 104u16, 114u16, 111u16, 112u16, 105u16, 99u16, 47u16, 118u16, 49u16];

pub const C_DEEPSEEK_DEFAULT_MODEL: &[u16] = &[100u16, 101u16, 101u16, 112u16, 115u16, 101u16, 101u16, 107u16, 45u16, 118u16, 52u16, 45u16, 102u16, 108u16, 97u16, 115u16, 104u16];

pub const C_DEEPSEEK_DEFAULT_API_VERSION: &[u16] = &[50u16, 48u16, 50u16, 51u16, 45u16, 48u16, 54u16, 45u16, 48u16, 49u16];

pub const C_DEEPSEEK_DEFAULT_MAX_TOKENS: f64 = f64::from_bits(0x40b0000000000000);

pub const C_DEEPSEEK_DEFAULT_MAX_USES: f64 = f64::from_bits(0x4014000000000000);

pub(crate) fn f_isPositiveInteger(p_value: f64) -> bool {
    return (crate::scalar_ops::integer(p_value) && (p_value > f64::from_bits(0x0000000000000000)));
}

