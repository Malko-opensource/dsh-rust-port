#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_DEFAULT_DISPOSE_GRACE_MS: f64 = f64::from_bits(0x40a7700000000000);

pub(crate) fn f_sdkFailureCategory(p_subtype: &[u16]) -> Vec<u16> {
    {
        let switch_value = (p_subtype).to_vec();
        if switch_value.as_slice() == &[101u16, 114u16, 114u16, 111u16, 114u16, 95u16, 109u16, 97u16, 120u16, 95u16, 116u16, 117u16, 114u16, 110u16, 115u16][..] || switch_value.as_slice() == &[101u16, 114u16, 114u16, 111u16, 114u16, 95u16, 109u16, 97u16, 120u16, 95u16, 98u16, 117u16, 100u16, 103u16, 101u16, 116u16, 95u16, 117u16, 115u16, 100u16][..] || switch_value.as_slice() == &[101u16, 114u16, 114u16, 111u16, 114u16, 95u16, 109u16, 97u16, 120u16, 95u16, 115u16, 116u16, 114u16, 117u16, 99u16, 116u16, 117u16, 114u16, 101u16, 100u16, 95u16, 111u16, 117u16, 116u16, 112u16, 117u16, 116u16, 95u16, 114u16, 101u16, 116u16, 114u16, 105u16, 101u16, 115u16][..] {
            return (&[108u16, 105u16, 109u16, 105u16, 116u16][..]).to_vec();
        }
        if switch_value.as_slice() == &[101u16, 114u16, 114u16, 111u16, 114u16, 95u16, 100u16, 117u16, 114u16, 105u16, 110u16, 103u16, 95u16, 101u16, 120u16, 101u16, 99u16, 117u16, 116u16, 105u16, 111u16, 110u16][..] {
            return (&[112u16, 114u16, 111u16, 100u16, 117u16, 99u16, 116u16, 45u16, 101u16, 114u16, 114u16, 111u16, 114u16][..]).to_vec();
        }
        return (&[117u16, 110u16, 107u16, 110u16, 111u16, 119u16, 110u16][..]).to_vec();
    }
}

