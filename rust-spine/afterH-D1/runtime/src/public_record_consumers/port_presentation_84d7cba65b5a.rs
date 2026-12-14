#![allow(non_snake_case,unused_parens)]
pub fn F_operations<E>(callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    Ok(super::array(vec![super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind::ALL.iter().find(|q|q.as_str().encode_utf16().eq((&[99,104,101,99,107]).iter().copied())).expect("proven literal").as_str().encode_utf16().collect()))]), super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind::ALL.iter().find(|q|q.as_str().encode_utf16().eq((&[108,105,110,107,45,97,112,112]).iter().copied())).expect("proven literal").as_str().encode_utf16().collect())), (vec![110,111,116,105,99,101], callback(&[110,111,116,105,99,101,46,97,112,112,45,108,105,110,107,101,100])?)]), super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind::ALL.iter().find(|q|q.as_str().encode_utf16().eq((&[115,105,103,110,45,105,110]).iter().copied())).expect("proven literal").as_str().encode_utf16().collect())), (vec![110,111,116,105,99,101], callback(&[110,111,116,105,99,101,46,99,111,110,110,101,99,116,101,100])?)]), super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(crate::contracts::port_types_3164ad5b6472::T_FeishuOperationKind::ALL.iter().find(|q|q.as_str().encode_utf16().eq((&[115,105,103,110,45,111,117,116]).iter().copied())).expect("proven literal").as_str().encode_utf16().collect())), (vec![110,111,116,105,99,101], callback(&[110,111,116,105,99,101,46,115,105,103,110,101,100,45,111,117,116])?)])]))
}

pub fn F_copy<E>(callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    Ok(super::object(vec![(vec![116,105,116,108,101], callback(&[115,101,99,116,105,111,110,46,116,105,116,108,101])?), (vec![104,105,110,116], callback(&[104,105,110,116])?), (vec![97,99,116,105,118,97,116,105,111,110], super::object(vec![(vec![116,105,116,108,101], callback(&[97,99,116,105,118,97,116,105,111,110,46,116,105,116,108,101])?), (vec![98,111,100,121], callback(&[97,99,116,105,118,97,116,105,111,110,46,98,111,100,121])?), (vec![99,111,110,110,101,99,116], callback(&[97,99,116,105,111,110,46,99,111,110,110,101,99,116])?)]))]))
}

pub fn F_step(arg:&crate::public_types::port_types_822f756e8f6c::G_00c0cbec8ac647e733c5fa6297f784607fde7e3cb936fe2f57eb8d2fc2922cf9)->crate::wire::WireText {
    if (arg.f_kind().as_str().encode_utf16().eq((&[115,105,103,110,45,111,117,116]).iter().copied())) { return crate::wire::WireText([115,116,101,112,46,115,105,103,110,105,110,103,45,111,117,116].to_vec()); }
    let discriminant = arg.f_phase();
    if (discriminant.units()==&[100,111,119,110,108,111,97,100,105,110,103]) { return crate::wire::WireText([115,116,101,112,46,100,111,119,110,108,111,97,100,105,110,103].to_vec()); }
    if (discriminant.units()==&[99,111,110,102,105,103,117,114,105,110,103]) { return crate::wire::WireText([115,116,101,112,46,99,111,110,102,105,103,117,114,105,110,103].to_vec()); }
    if (discriminant.units()==&[97,117,116,104,111,114,105,122,105,110,103]) { return crate::wire::WireText([115,116,101,112,46,97,117,116,104,111,114,105,122,105,110,103].to_vec()); }
    if (discriminant.units()==&[115,105,103,110,105,110,103,45,111,117,116]) { return crate::wire::WireText([115,116,101,112,46,115,105,103,110,105,110,103,45,111,117,116].to_vec()); }
    if (discriminant.units()==&[99,104,101,99,107,105,110,103]) || (discriminant.units()==&[118,101,114,105,102,121,105,110,103]) || (discriminant.units()==&[99,97,110,99,101,108,108,105,110,103]) { return crate::wire::WireText([115,116,101,112,46,99,111,110,110,101,99,116,105,110,103].to_vec()); }
    unreachable!("exhaustive native domain")
}

pub fn F_cancelButton<E>(callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    Ok(super::object(vec![(vec![108,97,98,101,108], callback(&[97,99,116,105,111,110,46,99,97,110,99,101,108])?), (vec![99,111,109,109,97,110,100], super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(vec![99,97,110,99,101,108]))])), (vec![118,97,114,105,97,110,116], crate::data_values::Value::Text(vec![103,104,111,115,116]))]))
}
