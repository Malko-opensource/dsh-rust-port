#![allow(non_snake_case,unused_parens)]
pub fn F_operations<E>(callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    Ok(super::array(vec![super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind::ALL.iter().find(|q|q.as_str().encode_utf16().eq((&[99,104,101,99,107]).iter().copied())).expect("proven literal").as_str().encode_utf16().collect()))]), super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind::ALL.iter().find(|q|q.as_str().encode_utf16().eq((&[115,105,103,110,45,105,110]).iter().copied())).expect("proven literal").as_str().encode_utf16().collect())), (vec![110,111,116,105,99,101], callback(&[110,111,116,105,99,101,46,99,111,110,110,101,99,116,101,100])?)]), super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(crate::contracts::port_types_d9cc9e3bc522::T_TencentMeetingOperationKind::ALL.iter().find(|q|q.as_str().encode_utf16().eq((&[115,105,103,110,45,111,117,116]).iter().copied())).expect("proven literal").as_str().encode_utf16().collect())), (vec![110,111,116,105,99,101], callback(&[110,111,116,105,99,101,46,115,105,103,110,101,100,45,111,117,116])?)])]))
}

pub fn F_copy<E>(callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    Ok(super::object(vec![(vec![116,105,116,108,101], callback(&[115,101,99,116,105,111,110,46,116,105,116,108,101])?), (vec![104,105,110,116], callback(&[104,105,110,116])?), (vec![97,99,116,105,118,97,116,105,111,110], super::object(vec![(vec![116,105,116,108,101], callback(&[97,99,116,105,118,97,116,105,111,110,46,116,105,116,108,101])?), (vec![98,111,100,121], callback(&[97,99,116,105,118,97,116,105,111,110,46,98,111,100,121])?), (vec![99,111,110,110,101,99,116], callback(&[97,99,116,105,111,110,46,99,111,110,110,101,99,116])?)]))]))
}

pub fn F_cancelButton<E>(callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    Ok(super::object(vec![(vec![108,97,98,101,108], callback(&[97,99,116,105,111,110,46,99,97,110,99,101,108])?), (vec![99,111,109,109,97,110,100], super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(vec![99,97,110,99,101,108]))])), (vec![118,97,114,105,97,110,116], crate::data_values::Value::Text(vec![103,104,111,115,116]))]))
}

pub fn F_step(arg:&crate::public_types::port_types_822f756e8f6c::G_a5ad4f6625d33c4851977188bcada9a4b8d3259ac6caa1b8e0375d4e848c8d64)->crate::wire::WireText {
    if (arg.f_kind().as_str().encode_utf16().eq((&[115,105,103,110,45,111,117,116]).iter().copied())) { return crate::wire::WireText([115,116,101,112,46,115,105,103,110,105,110,103,45,111,117,116].to_vec()); }
    if (arg.f_phase().units()==&[97,117,116,104,111,114,105,122,105,110,103]) { crate::wire::WireText([115,116,101,112,46,97,117,116,104,111,114,105,122,105,110,103].to_vec()) } else { crate::wire::WireText([115,116,101,112,46,99,111,110,110,101,99,116,105,110,103].to_vec()) }
}

pub fn F_presentOperation<E>(arg:&crate::public_types::port_types_822f756e8f6c::G_a5ad4f6625d33c4851977188bcada9a4b8d3259ac6caa1b8e0375d4e848c8d64,callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    let local_2=((&F_step(arg).0 == &vec![115,116,101,112,46,97,117,116,104,111,114,105,122,105,110,103]) && !(matches!(arg.f_authorizationUrl(), crate::public_types::MaybeMissing::Missing)));
    let local_3=super::array(vec![]);
    if local_2{super::push(&local_3, super::object(vec![(vec![108,97,98,101,108], callback(&[97,99,116,105,111,110,46,111,112,101,110])?), (vec![99,111,109,109,97,110,100], super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(vec![111,112,101,110]))])), (vec![118,97,114,105,97,110,116], crate::data_values::Value::Text(vec![112,114,105,109,97,114,121]))]));}
    if arg.f_cancellable(){super::push(&local_3, F_cancelButton(callback)?);}
    Ok({let mut properties=Vec::new();properties.push((vec![112,104,97,115,101], crate::data_values::Value::Text(vec![99,111,110,110,101,99,116,105,110,103])));properties.push((vec![115,116,97,116,117,115], callback(&F_step(arg).0)?));properties.push((vec![98,97,100,103,101], callback(&[98,97,100,103,101,46,99,111,110,110,101,99,116,105,110,103])?));properties.push((vec![98,117,116,116,111,110,115], local_3.clone()));properties.push((vec![110,111,116,101,115], super::array(vec![])));if (local_2){properties.push((vec![100,101,116,97,105,108], callback(&[100,101,116,97,105,108,46,97,117,116,104,111,114,105,122,105,110,103])?));}super::object(properties)})
}
