#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

const C_ERROR_FILE_NOT_FOUND: f64 = f64::from_bits(0x4000000000000000);

const C_ERROR_PATH_NOT_FOUND: f64 = f64::from_bits(0x4008000000000000);

const C_ERROR_ACCESS_DENIED: f64 = f64::from_bits(0x4014000000000000);

pub(crate) fn f_errnoCode(p_win32Code: f64) -> Vec<u16> {
    {
        let switch_value = p_win32Code;
        if switch_value == C_ERROR_FILE_NOT_FOUND || switch_value == C_ERROR_PATH_NOT_FOUND {
            return (&[69u16, 78u16, 79u16, 69u16, 78u16, 84u16][..]).to_vec();
        }
        if switch_value == C_ERROR_ACCESS_DENIED {
            return (&[69u16, 65u16, 67u16, 67u16, 69u16, 83u16][..]).to_vec();
        }
        return (&[69u16, 73u16, 79u16][..]).to_vec();
    }
}

