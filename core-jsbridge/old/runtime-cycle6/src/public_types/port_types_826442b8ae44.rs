#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_TypertRemoteEventOutcome_1 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_29b337fb7b6d539bfe65f5dfcf4c99f6b1d15cbe7cba9d2c809ba1c6b15298c6,
    f_value: super::Unknown,
}
#[derive(Clone)] pub struct N_TypertRemoteEventOutcome_1(std::rc::Rc<std::cell::RefCell<B_N_TypertRemoteEventOutcome_1>>);
impl N_TypertRemoteEventOutcome_1 {
    pub fn new(f_kind: crate::public_types::S_29b337fb7b6d539bfe65f5dfcf4c99f6b1d15cbe7cba9d2c809ba1c6b15298c6, f_value: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_TypertRemoteEventOutcome_1{identity: std::rc::Rc::new(()), f_kind, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_29b337fb7b6d539bfe65f5dfcf4c99f6b1d15cbe7cba9d2c809ba1c6b15298c6{self.0.borrow().f_kind.clone()}
    pub fn f_value(&self)->super::Unknown{self.0.borrow().f_value.clone()}
}

struct B_N_TypertRemoteEventOutcome_2 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_ca5f0a3d6ed927a4abe0e5bb225fb763bd85b44755c8cc3fd239801e3fdf5559,
}
#[derive(Clone)] pub struct N_TypertRemoteEventOutcome_2(std::rc::Rc<std::cell::RefCell<B_N_TypertRemoteEventOutcome_2>>);
impl N_TypertRemoteEventOutcome_2 {
    pub fn new(f_kind: crate::public_types::S_ca5f0a3d6ed927a4abe0e5bb225fb763bd85b44755c8cc3fd239801e3fdf5559)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_TypertRemoteEventOutcome_2{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_ca5f0a3d6ed927a4abe0e5bb225fb763bd85b44755c8cc3fd239801e3fdf5559{self.0.borrow().f_kind.clone()}
}
pub struct Z_N_TypertRemoteEventOutcome_2 {
    f_kind: crate::public_types::S_ca5f0a3d6ed927a4abe0e5bb225fb763bd85b44755c8cc3fd239801e3fdf5559,
}
impl Z_N_TypertRemoteEventOutcome_2 {
    pub fn new(f_kind: crate::public_types::S_ca5f0a3d6ed927a4abe0e5bb225fb763bd85b44755c8cc3fd239801e3fdf5559)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_ca5f0a3d6ed927a4abe0e5bb225fb763bd85b44755c8cc3fd239801e3fdf5559{&self.f_kind}
}

#[derive(Clone)] pub enum U_TypertRemoteEventOutcome_0 { V0(crate::public_types::port_types_826442b8ae44::N_TypertRemoteEventOutcome_1), V1(crate::public_types::port_types_826442b8ae44::N_TypertRemoteEventOutcome_2) }

pub type T_TypertRemoteEventOutcome = crate::public_types::port_types_826442b8ae44::U_TypertRemoteEventOutcome_0;

