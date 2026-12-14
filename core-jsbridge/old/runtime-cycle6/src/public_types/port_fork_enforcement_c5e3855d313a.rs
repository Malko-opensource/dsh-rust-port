#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ForkToolRegistrationFailure {
    identity: std::rc::Rc<()>,
    f_tool: crate::wire::WireText,
    f_error: super::Unknown,
}
#[derive(Clone)] pub struct T_ForkToolRegistrationFailure(std::rc::Rc<std::cell::RefCell<D_ForkToolRegistrationFailure>>);
impl T_ForkToolRegistrationFailure {
    pub fn new(f_tool: crate::wire::WireText, f_error: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ForkToolRegistrationFailure{identity: std::rc::Rc::new(()), f_tool, f_error})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_tool(&self)->crate::wire::WireText{self.0.borrow().f_tool.clone()}
    pub fn f_error(&self)->super::Unknown{self.0.borrow().f_error.clone()}
}

struct D_ForkToolPaths {
    identity: std::rc::Rc<()>,
    f_paths: super::MaybeUndefined<super::ReadonlyArray<crate::wire::WireText>>,
    f_noFileEffect: bool,
}
#[derive(Clone)] pub struct T_ForkToolPaths(std::rc::Rc<std::cell::RefCell<D_ForkToolPaths>>);
impl T_ForkToolPaths {
    pub fn new(f_paths: super::MaybeUndefined<super::ReadonlyArray<crate::wire::WireText>>, f_noFileEffect: bool)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ForkToolPaths{identity: std::rc::Rc::new(()), f_paths, f_noFileEffect})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_paths(&self)->super::MaybeUndefined<super::ReadonlyArray<crate::wire::WireText>>{self.0.borrow().f_paths.clone()}
    pub fn f_noFileEffect(&self)->bool{self.0.borrow().f_noFileEffect.clone()}
}
pub struct F_ForkToolPaths {
    f_paths: super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>,
    f_noFileEffect: bool,
}
impl F_ForkToolPaths {
    pub fn new(f_paths: super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>, f_noFileEffect: bool)->Self{Self{f_paths, f_noFileEffect}}
    pub fn f_paths(&self)->&super::MaybeUndefined<super::FrozenArray<crate::wire::WireText>>{&self.f_paths}
    pub fn f_noFileEffect(&self)->&bool{&self.f_noFileEffect}
}

struct D_ForkEnforcementFailure {
    identity: std::rc::Rc<()>,
    f_registration: super::MaybeMissing<crate::public_types::port_fork_enforcement_c5e3855d313a::T_ForkToolRegistrationFailure>,
}
#[derive(Clone)] pub struct T_ForkEnforcementFailure(std::rc::Rc<std::cell::RefCell<D_ForkEnforcementFailure>>);
impl T_ForkEnforcementFailure {
    pub fn new(f_registration: super::MaybeMissing<crate::public_types::port_fork_enforcement_c5e3855d313a::T_ForkToolRegistrationFailure>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ForkEnforcementFailure{identity: std::rc::Rc::new(()), f_registration})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_registration(&self)->super::MaybeMissing<crate::public_types::port_fork_enforcement_c5e3855d313a::T_ForkToolRegistrationFailure>{self.0.borrow().f_registration.clone()}
    pub fn set_f_registration(&self,value:super::MaybeMissing<crate::public_types::port_fork_enforcement_c5e3855d313a::T_ForkToolRegistrationFailure>){self.0.borrow_mut().f_registration=value;}
}

