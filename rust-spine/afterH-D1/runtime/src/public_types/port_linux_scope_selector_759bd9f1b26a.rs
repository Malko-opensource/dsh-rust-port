#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_LinuxScopeDecision_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_59bbc60b3a0f5ee4bc8e187d22432888ad5beb217d9b47fe60919c5737e90f0c,
    f_reason: crate::public_types::S_3b040c1d5e0f721b0c261edf7061ec4d1371619a07ba350e8ec50a02b709ee4d,
    f_literalArgv: crate::public_types::port_linux_scope_e37c064a0e15::T_LiteralArgvOptions,
    f_generation: f64,
    f_probe: super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>,
}
#[derive(Clone)] pub struct N_LinuxScopeDecision_1(std::rc::Rc<std::cell::RefCell<B_N_LinuxScopeDecision_1>>);
impl N_LinuxScopeDecision_1 {
    pub fn new(f_kind: crate::public_types::S_59bbc60b3a0f5ee4bc8e187d22432888ad5beb217d9b47fe60919c5737e90f0c, f_reason: crate::public_types::S_3b040c1d5e0f721b0c261edf7061ec4d1371619a07ba350e8ec50a02b709ee4d, f_literalArgv: crate::public_types::port_linux_scope_e37c064a0e15::T_LiteralArgvOptions, f_generation: f64, f_probe: super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_LinuxScopeDecision_1{identity: std::rc::Rc::new(()), f_kind, f_reason, f_literalArgv, f_generation, f_probe})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_59bbc60b3a0f5ee4bc8e187d22432888ad5beb217d9b47fe60919c5737e90f0c{self.0.borrow().f_kind.clone()}
    pub fn f_reason(&self)->crate::public_types::S_3b040c1d5e0f721b0c261edf7061ec4d1371619a07ba350e8ec50a02b709ee4d{self.0.borrow().f_reason.clone()}
    pub fn f_literalArgv(&self)->crate::public_types::port_linux_scope_e37c064a0e15::T_LiteralArgvOptions{self.0.borrow().f_literalArgv.clone()}
    pub fn f_generation(&self)->f64{self.0.borrow().f_generation.clone()}
    pub fn f_probe(&self)->super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>{self.0.borrow().f_probe.clone()}
}
pub struct Z_N_LinuxScopeDecision_1 {
    f_kind: crate::public_types::S_59bbc60b3a0f5ee4bc8e187d22432888ad5beb217d9b47fe60919c5737e90f0c,
    f_reason: crate::public_types::S_3b040c1d5e0f721b0c261edf7061ec4d1371619a07ba350e8ec50a02b709ee4d,
    f_literalArgv: super::FrozenArray<crate::wire::WireText>,
    f_generation: f64,
    f_probe: super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>,
}
impl Z_N_LinuxScopeDecision_1 {
    pub fn new(f_kind: crate::public_types::S_59bbc60b3a0f5ee4bc8e187d22432888ad5beb217d9b47fe60919c5737e90f0c, f_reason: crate::public_types::S_3b040c1d5e0f721b0c261edf7061ec4d1371619a07ba350e8ec50a02b709ee4d, f_literalArgv: super::FrozenArray<crate::wire::WireText>, f_generation: f64, f_probe: super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>)->Self{Self{f_kind, f_reason, f_literalArgv, f_generation, f_probe}}
    pub fn f_kind(&self)->&crate::public_types::S_59bbc60b3a0f5ee4bc8e187d22432888ad5beb217d9b47fe60919c5737e90f0c{&self.f_kind}
    pub fn f_reason(&self)->&crate::public_types::S_3b040c1d5e0f721b0c261edf7061ec4d1371619a07ba350e8ec50a02b709ee4d{&self.f_reason}
    pub fn f_literalArgv(&self)->&super::FrozenArray<crate::wire::WireText>{&self.f_literalArgv}
    pub fn f_generation(&self)->&f64{&self.f_generation}
    pub fn f_probe(&self)->&super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>{&self.f_probe}
}

struct B_N_LinuxScopeDecision_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870,
    f_reason: crate::public_types::S_d26a77d6c7339446821f67bcae2ca730f40740114058cf51ed3e1012f514fab2,
    f_probe: super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>,
}
#[derive(Clone)] pub struct N_LinuxScopeDecision_2(std::rc::Rc<std::cell::RefCell<B_N_LinuxScopeDecision_2>>);
impl N_LinuxScopeDecision_2 {
    pub fn new(f_kind: crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870, f_reason: crate::public_types::S_d26a77d6c7339446821f67bcae2ca730f40740114058cf51ed3e1012f514fab2, f_probe: super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_LinuxScopeDecision_2{identity: std::rc::Rc::new(()), f_kind, f_reason, f_probe})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870{self.0.borrow().f_kind.clone()}
    pub fn f_reason(&self)->crate::public_types::S_d26a77d6c7339446821f67bcae2ca730f40740114058cf51ed3e1012f514fab2{self.0.borrow().f_reason.clone()}
    pub fn f_probe(&self)->super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>{self.0.borrow().f_probe.clone()}
}
pub struct Z_N_LinuxScopeDecision_2 {
    f_kind: crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870,
    f_reason: crate::public_types::S_d26a77d6c7339446821f67bcae2ca730f40740114058cf51ed3e1012f514fab2,
    f_probe: super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>,
}
impl Z_N_LinuxScopeDecision_2 {
    pub fn new(f_kind: crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870, f_reason: crate::public_types::S_d26a77d6c7339446821f67bcae2ca730f40740114058cf51ed3e1012f514fab2, f_probe: super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>)->Self{Self{f_kind, f_reason, f_probe}}
    pub fn f_kind(&self)->&crate::public_types::S_396d53fd8af63409410071f4d321cfa22ced882eec24f337a081314c60afd870{&self.f_kind}
    pub fn f_reason(&self)->&crate::public_types::S_d26a77d6c7339446821f67bcae2ca730f40740114058cf51ed3e1012f514fab2{&self.f_reason}
    pub fn f_probe(&self)->&super::MaybeUndefined<crate::contracts::port_linux_scope_selector_759bd9f1b26a::T_LinuxProbeTrigger>{&self.f_probe}
}

#[derive(Clone)] pub enum U_LinuxScopeDecision_0 { V0(crate::public_types::port_linux_scope_selector_759bd9f1b26a::N_LinuxScopeDecision_1), V1(crate::public_types::port_linux_scope_selector_759bd9f1b26a::N_LinuxScopeDecision_2) }

pub enum R_U_LinuxScopeDecision_0 { V0(super::Snapshot<crate::public_types::port_linux_scope_selector_759bd9f1b26a::Z_N_LinuxScopeDecision_1>), V1(super::Snapshot<crate::public_types::port_linux_scope_selector_759bd9f1b26a::Z_N_LinuxScopeDecision_2>) }

pub type T_LinuxScopeDecision = crate::public_types::port_linux_scope_selector_759bd9f1b26a::U_LinuxScopeDecision_0;

