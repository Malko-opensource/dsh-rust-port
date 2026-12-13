#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_decisionForRank(p_maxRank: f64) -> Vec<u16> {
    {
        let switch_value = p_maxRank;
        if switch_value == f64::from_bits(0x4008000000000000) {
            return (&[100u16, 101u16, 110u16, 121u16][..]).to_vec();
        }
        if switch_value == f64::from_bits(0x4000000000000000) {
            return (&[97u16, 115u16, 107u16][..]).to_vec();
        }
        if switch_value == f64::from_bits(0x3ff0000000000000) {
            return (&[97u16, 108u16, 108u16, 111u16, 119u16][..]).to_vec();
        }
        return (&[110u16, 111u16, 110u16, 101u16][..]).to_vec();
    }
}

