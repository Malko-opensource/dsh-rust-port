#![allow(non_snake_case,non_camel_case_types,unused_parens,unused_variables,clippy::needless_return)]
pub fn f_checksRollup(arg0: crate::public_types::MaybeUndefined<crate::wire::WireText>) -> crate::contracts::port_types_38b7658d735e::T_ChecksRollup {
    let switch0 = arg0.clone();
    if ({ let first = switch0.clone(); let second = crate::public_types::Undefined; match first { crate::public_types::MaybeUndefined::Value(value) => false, crate::public_types::MaybeUndefined::Undefined => true } }) { return crate::contracts::port_types_38b7658d735e::T_ChecksRollup::ALL[0]; }
    if ({ let first = switch0.clone(); let second = crate::wire::WireText(vec![83,85,67,67,69,83,83]); match first { crate::public_types::MaybeUndefined::Value(value) => (value).0 == (second).0, crate::public_types::MaybeUndefined::Undefined => false } }) { return crate::contracts::port_types_38b7658d735e::T_ChecksRollup::ALL[2]; }
    if ({ let first = switch0.clone(); let second = crate::wire::WireText(vec![70,65,73,76,85,82,69]); match first { crate::public_types::MaybeUndefined::Value(value) => (value).0 == (second).0, crate::public_types::MaybeUndefined::Undefined => false } }) || ({ let first = switch0.clone(); let second = crate::wire::WireText(vec![69,82,82,79,82]); match first { crate::public_types::MaybeUndefined::Value(value) => (value).0 == (second).0, crate::public_types::MaybeUndefined::Undefined => false } }) { return crate::contracts::port_types_38b7658d735e::T_ChecksRollup::ALL[3]; }
    return crate::contracts::port_types_38b7658d735e::T_ChecksRollup::ALL[1];
}
pub fn f_reviewDecision(arg0: Option<crate::wire::WireText>) -> crate::contracts::port_types_38b7658d735e::T_ReviewDecision {
    let switch0 = arg0.clone();
    if ({ let first = switch0.clone(); let second = crate::wire::WireText(vec![65,80,80,82,79,86,69,68]); match first { Some(value) => (value).0 == (second).0, None => false } }) { return crate::contracts::port_types_38b7658d735e::T_ReviewDecision::ALL[0]; }
    if ({ let first = switch0.clone(); let second = crate::wire::WireText(vec![67,72,65,78,71,69,83,95,82,69,81,85,69,83,84,69,68]); match first { Some(value) => (value).0 == (second).0, None => false } }) { return crate::contracts::port_types_38b7658d735e::T_ReviewDecision::ALL[1]; }
    if ({ let first = switch0.clone(); let second = crate::wire::WireText(vec![82,69,86,73,69,87,95,82,69,81,85,73,82,69,68]); match first { Some(value) => (value).0 == (second).0, None => false } }) { return crate::contracts::port_types_38b7658d735e::T_ReviewDecision::ALL[2]; }
    return crate::contracts::port_types_38b7658d735e::T_ReviewDecision::ALL[3];
}
