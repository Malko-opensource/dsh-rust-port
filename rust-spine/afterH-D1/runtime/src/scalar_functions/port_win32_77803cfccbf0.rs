#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

const C_ERROR_FILE_NOT_FOUND: f64 = f64::from_bits(0x4000000000000000);

const C_ERROR_PATH_NOT_FOUND: f64 = f64::from_bits(0x4008000000000000);

const C_ERROR_ACCESS_DENIED: f64 = f64::from_bits(0x4014000000000000);

const C_ERROR_NOT_SAME_DEVICE: f64 = f64::from_bits(0x4031000000000000);

const C_ERROR_SHARING_VIOLATION: f64 = f64::from_bits(0x4040000000000000);

const C_ERROR_FILE_EXISTS: f64 = f64::from_bits(0x4054000000000000);

const C_ERROR_ALREADY_EXISTS: f64 = f64::from_bits(0x4066e00000000000);

const C_ERROR_INVALID_NAME: f64 = f64::from_bits(0x405ec00000000000);

pub(crate) fn f_errnoCode(p_win32Code: f64) -> Vec<u16> {
    {
        let switch_value = p_win32Code;
        if switch_value == C_ERROR_FILE_NOT_FOUND || switch_value == C_ERROR_PATH_NOT_FOUND {
            return (&[69u16, 78u16, 79u16, 69u16, 78u16, 84u16][..]).to_vec();
        }
        if switch_value == C_ERROR_ACCESS_DENIED {
            return (&[69u16, 65u16, 67u16, 67u16, 69u16, 83u16][..]).to_vec();
        }
        if switch_value == C_ERROR_NOT_SAME_DEVICE {
            return (&[69u16, 88u16, 68u16, 69u16, 86u16][..]).to_vec();
        }
        if switch_value == C_ERROR_SHARING_VIOLATION {
            return (&[69u16, 66u16, 85u16, 83u16, 89u16][..]).to_vec();
        }
        if switch_value == C_ERROR_FILE_EXISTS || switch_value == C_ERROR_ALREADY_EXISTS {
            return (&[69u16, 69u16, 88u16, 73u16, 83u16, 84u16][..]).to_vec();
        }
        if switch_value == C_ERROR_INVALID_NAME {
            return (&[69u16, 73u16, 78u16, 86u16, 65u16, 76u16][..]).to_vec();
        }
        return (&[69u16, 73u16, 79u16][..]).to_vec();
    }
}

