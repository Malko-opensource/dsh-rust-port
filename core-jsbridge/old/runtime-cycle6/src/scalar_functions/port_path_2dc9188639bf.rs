#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

const C_CHAR_FORWARD_SLASH: f64 = f64::from_bits(0x4047800000000000);

const C_CHAR_BACKWARD_SLASH: f64 = f64::from_bits(0x4057000000000000);

const C_CHAR_COLON: f64 = f64::from_bits(0x404d000000000000);

pub const C___esModule: bool = true;

pub fn f_toNamespacedPath(p_path: &[u16]) -> Vec<u16> {
    return (p_path).to_vec();
}

pub(crate) fn f_isWin32Separator(p_code: f64) -> bool {
    return ((p_code == C_CHAR_FORWARD_SLASH) || (p_code == C_CHAR_BACKWARD_SLASH));
}

pub(crate) fn f_isWindowsDeviceRoot(p_code: f64) -> bool {
    return (((p_code >= f64::from_bits(0x4050400000000000)) && (p_code <= f64::from_bits(0x4056800000000000))) || ((p_code >= f64::from_bits(0x4058400000000000)) && (p_code <= f64::from_bits(0x405e800000000000))));
}

pub(crate) fn f_win32IsAbsolute(p_path: &[u16]) -> bool {
    if (((p_path).len() as f64) == f64::from_bits(0x0000000000000000)) {
        return false;
    }
    let v_code = crate::scalar_ops::char_code_at(p_path, f64::from_bits(0x0000000000000000));
    return (f_isWin32Separator(v_code) || ((((((p_path).len() as f64) > f64::from_bits(0x4000000000000000)) && f_isWindowsDeviceRoot(v_code)) && (crate::scalar_ops::char_code_at(p_path, f64::from_bits(0x3ff0000000000000)) == C_CHAR_COLON)) && f_isWin32Separator(crate::scalar_ops::char_code_at(p_path, f64::from_bits(0x4000000000000000)))));
}

