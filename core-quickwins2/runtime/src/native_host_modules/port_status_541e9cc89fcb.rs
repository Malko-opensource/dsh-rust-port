#![allow(non_snake_case,non_camel_case_types,unused_parens,unused_variables,clippy::needless_return)]
pub fn f_rollup(arg0: Option<crate::wire::WireText>) -> crate::contracts::port_types_38b7658d735e::T_ChecksRollup {
    let switch0 = arg0.clone();
    if ({ let first = switch0.clone(); let second = crate::public_types::Null; match first { Some(value) => false, None => true } }) { return crate::contracts::port_types_38b7658d735e::T_ChecksRollup::ALL[0]; }
    if ({ let first = switch0.clone(); let second = crate::wire::WireText(vec![83,85,67,67,69,83,83]); match first { Some(value) => (value).0 == (second).0, None => false } }) || ({ let first = switch0.clone(); let second = crate::wire::WireText(vec![83,75,73,80,80,69,68]); match first { Some(value) => (value).0 == (second).0, None => false } }) { return crate::contracts::port_types_38b7658d735e::T_ChecksRollup::ALL[2]; }
    if ({ let first = switch0.clone(); let second = crate::wire::WireText(vec![70,65,73,76,69,68]); match first { Some(value) => (value).0 == (second).0, None => false } }) || ({ let first = switch0.clone(); let second = crate::wire::WireText(vec![67,65,78,67,69,76,69,68]); match first { Some(value) => (value).0 == (second).0, None => false } }) { return crate::contracts::port_types_38b7658d735e::T_ChecksRollup::ALL[3]; }
    return crate::contracts::port_types_38b7658d735e::T_ChecksRollup::ALL[1];
}
