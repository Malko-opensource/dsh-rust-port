#![allow(non_snake_case,unused_parens)]
pub fn F_operations<E>(callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    Ok(super::array(vec![super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind::ALL.iter().find(|q|q.as_str().encode_utf16().eq((&[99,104,101,99,107]).iter().copied())).expect("proven literal").as_str().encode_utf16().collect()))]), super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(crate::contracts::port_types_9fe1b17f69a1::T_WecomOperationKind::ALL.iter().find(|q|q.as_str().encode_utf16().eq((&[99,111,110,110,101,99,116]).iter().copied())).expect("proven literal").as_str().encode_utf16().collect())), (vec![110,111,116,105,99,101], callback(&[110,111,116,105,99,101,46,99,111,110,110,101,99,116,101,100])?)])]))
}

pub fn F_copy<E>(callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    Ok(super::object(vec![(vec![116,105,116,108,101], callback(&[115,101,99,116,105,111,110,46,116,105,116,108,101])?), (vec![104,105,110,116], callback(&[104,105,110,116])?), (vec![97,99,116,105,118,97,116,105,111,110], super::object(vec![(vec![116,105,116,108,101], callback(&[97,99,116,105,118,97,116,105,111,110,46,116,105,116,108,101])?), (vec![98,111,100,121], callback(&[97,99,116,105,118,97,116,105,111,110,46,98,111,100,121])?), (vec![99,111,110,110,101,99,116], callback(&[97,99,116,105,111,110,46,99,111,110,110,101,99,116])?)]))]))
}

pub fn F_cancelButton<E>(callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    Ok(super::object(vec![(vec![108,97,98,101,108], callback(&[97,99,116,105,111,110,46,99,97,110,99,101,108])?), (vec![99,111,109,109,97,110,100], super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(vec![99,97,110,99,101,108]))])), (vec![118,97,114,105,97,110,116], crate::data_values::Value::Text(vec![103,104,111,115,116]))]))
}

pub fn F_connectingButtons<E>(arg:&crate::public_types::port_types_822f756e8f6c::G_709315bde55e84abcfdd356633399ba5d4968047c95bde13bee0c26b06000bf2,callback:&mut impl FnMut(&[u16])->Result<crate::data_values::Value,E>)->Result<crate::data_values::Value,E>{
    let mut elements=Vec::new();
    if !(matches!(arg.f_authorizationUrl(), crate::public_types::MaybeMissing::Missing)) { elements.push(super::object(vec![(vec![108,97,98,101,108], callback(&[97,99,116,105,111,110,46,111,112,101,110])?), (vec![99,111,109,109,97,110,100], super::object(vec![(vec![107,105,110,100], crate::data_values::Value::Text(vec![111,112,101,110]))])), (vec![118,97,114,105,97,110,116], crate::data_values::Value::Text(vec![112,114,105,109,97,114,121]))])); }
    if arg.f_cancellable() { elements.push(F_cancelButton(callback)?); }
    Ok(super::array(elements))
}
