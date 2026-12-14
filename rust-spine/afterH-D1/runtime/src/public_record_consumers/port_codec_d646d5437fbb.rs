#![allow(non_snake_case,unused_parens)]
pub fn F_contentKind(value:Option<&[u16]>)->Result<crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind, super::Rejection>{
    if value==Some(&[115,111,117,114,99,101]) {return Ok(crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind::ALL.iter().copied().find(|v|v.as_str().encode_utf16().eq((&[115,111,117,114,99,101]).iter().copied())).expect("proven literal"));}
    if value==Some(&[115,111,117,114,99,101,45,109,97,112]) {return Ok(crate::contracts::port_commands_0a48e62c8f3e::T_ClientSourceContentKind::ALL.iter().copied().find(|v|v.as_str().encode_utf16().eq((&[115,111,117,114,99,101,45,109,97,112]).iter().copied())).expect("proven literal"));}
    Err(super::Rejection{name:"Error",message:crate::wire::WireText([105,110,115,112,101,99,116,111,114,32,112,114,111,116,111,99,111,108,58,32,105,110,118,97,108,105,100,32,67,108,105,101,110,116,32,115,111,117,114,99,101,32,99,111,110,116,101,110,116,32,107,105,110,100].to_vec())})
}
