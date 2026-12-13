#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct B_N_RequestErrorAction_0 {
    identity: std::rc::Rc<()>,
    f_kind: crate::public_types::S_ea2e452fbd548992c5450062bb52426d44f35d2718741ce262e965a6cf0caac9,
}
#[derive(Clone)] pub struct N_RequestErrorAction_0(std::rc::Rc<std::cell::RefCell<B_N_RequestErrorAction_0>>);
impl N_RequestErrorAction_0 {
    pub fn new(f_kind: crate::public_types::S_ea2e452fbd548992c5450062bb52426d44f35d2718741ce262e965a6cf0caac9)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(B_N_RequestErrorAction_0{identity: std::rc::Rc::new(()), f_kind})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_kind(&self)->crate::public_types::S_ea2e452fbd548992c5450062bb52426d44f35d2718741ce262e965a6cf0caac9{self.0.borrow().f_kind.clone()}
    pub fn set_f_kind(&self,value:crate::public_types::S_ea2e452fbd548992c5450062bb52426d44f35d2718741ce262e965a6cf0caac9){self.0.borrow_mut().f_kind=value;}
}
pub struct Z_N_RequestErrorAction_0 {
    f_kind: crate::public_types::S_ea2e452fbd548992c5450062bb52426d44f35d2718741ce262e965a6cf0caac9,
}
impl Z_N_RequestErrorAction_0 {
    pub fn new(f_kind: crate::public_types::S_ea2e452fbd548992c5450062bb52426d44f35d2718741ce262e965a6cf0caac9)->Self{Self{f_kind}}
    pub fn f_kind(&self)->&crate::public_types::S_ea2e452fbd548992c5450062bb52426d44f35d2718741ce262e965a6cf0caac9{&self.f_kind}
}

pub type T_RequestErrorAction = super::MaybeUndefined<crate::public_types::port_runtime_types_10dd3fc7dd12::N_RequestErrorAction_0>;

