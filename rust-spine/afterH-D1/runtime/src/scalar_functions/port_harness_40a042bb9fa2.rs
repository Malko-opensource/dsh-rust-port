#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_latestTurnIsClosed(p_content: &[u16]) -> bool {
    let v_complete = crate::scalar_ops::slice(p_content, f64::from_bits(0x0000000000000000), Some((crate::scalar_ops::index(p_content, &[10u16][..], true) + f64::from_bits(0x3ff0000000000000)))).to_vec();
    return (crate::scalar_ops::index(v_complete.as_slice(), &[10u16, 123u16, 34u16, 116u16, 121u16, 112u16, 101u16, 34u16, 58u16, 34u16, 116u16, 117u16, 114u16, 110u16, 47u16, 101u16, 110u16, 100u16, 34u16, 44u16][..], true) > crate::scalar_ops::index(v_complete.as_slice(), &[10u16, 123u16, 34u16, 116u16, 121u16, 112u16, 101u16, 34u16, 58u16, 34u16, 116u16, 117u16, 114u16, 110u16, 47u16, 115u16, 116u16, 97u16, 114u16, 116u16, 34u16, 44u16][..], true));
}

pub(crate) fn f_latestTitleFollowsTurnEnd(p_content: &[u16]) -> bool {
    let v_complete = crate::scalar_ops::slice(p_content, f64::from_bits(0x0000000000000000), Some((crate::scalar_ops::index(p_content, &[10u16][..], true) + f64::from_bits(0x3ff0000000000000)))).to_vec();
    let v_turnEnd = crate::scalar_ops::index(v_complete.as_slice(), &[10u16, 123u16, 34u16, 116u16, 121u16, 112u16, 101u16, 34u16, 58u16, 34u16, 116u16, 117u16, 114u16, 110u16, 47u16, 101u16, 110u16, 100u16, 34u16, 44u16][..], true);
    return ((v_turnEnd >= f64::from_bits(0x0000000000000000)) && (crate::scalar_ops::index(v_complete.as_slice(), &[10u16, 123u16, 34u16, 116u16, 121u16, 112u16, 101u16, 34u16, 58u16, 34u16, 115u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16, 47u16, 116u16, 105u16, 116u16, 108u16, 101u16, 34u16, 44u16][..], true) > v_turnEnd));
}

pub(crate) fn f_latestEventFollowsTurnEnd(p_content: &[u16], p_type: &[u16]) -> bool {
    let v_complete = crate::scalar_ops::slice(p_content, f64::from_bits(0x0000000000000000), Some((crate::scalar_ops::index(p_content, &[10u16][..], true) + f64::from_bits(0x3ff0000000000000)))).to_vec();
    let v_turnEnd = crate::scalar_ops::index(v_complete.as_slice(), &[10u16, 123u16, 34u16, 116u16, 121u16, 112u16, 101u16, 34u16, 58u16, 34u16, 116u16, 117u16, 114u16, 110u16, 47u16, 101u16, 110u16, 100u16, 34u16, 44u16][..], true);
    return ((v_turnEnd >= f64::from_bits(0x0000000000000000)) && (crate::scalar_ops::index(v_complete.as_slice(), ({ let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[10u16, 123u16, 34u16, 116u16, 121u16, 112u16, 101u16, 34u16, 58u16, 34u16][..]); template_units.extend_from_slice(p_type); template_units.extend_from_slice(&[34u16, 44u16][..]); template_units }).as_slice(), true) > v_turnEnd));
}

