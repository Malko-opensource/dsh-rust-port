#![allow(non_snake_case,non_camel_case_types,dead_code)]

pub type T_InspectorQuery = crate::public_types::port_commands_a7f34f1bc025::T_CordisTreeGetQuery;

struct D_CordisTreeGetQuery {
    identity: std::rc::Rc<()>,
    f_op: crate::public_types::S_f28b4083ffb62d2dab310774c3749a485f63ae03889b4241a9fd70e673d626f1,
}
#[derive(Clone)] pub struct T_CordisTreeGetQuery(std::rc::Rc<std::cell::RefCell<D_CordisTreeGetQuery>>);
impl T_CordisTreeGetQuery {
    pub fn new(f_op: crate::public_types::S_f28b4083ffb62d2dab310774c3749a485f63ae03889b4241a9fd70e673d626f1)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_CordisTreeGetQuery{identity: std::rc::Rc::new(()), f_op})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_op(&self)->crate::public_types::S_f28b4083ffb62d2dab310774c3749a485f63ae03889b4241a9fd70e673d626f1{self.0.borrow().f_op.clone()}
}
pub struct F_CordisTreeGetQuery {
    f_op: crate::public_types::S_f28b4083ffb62d2dab310774c3749a485f63ae03889b4241a9fd70e673d626f1,
}
impl F_CordisTreeGetQuery {
    pub fn new(f_op: crate::public_types::S_f28b4083ffb62d2dab310774c3749a485f63ae03889b4241a9fd70e673d626f1)->Self{Self{f_op}}
    pub fn f_op(&self)->&crate::public_types::S_f28b4083ffb62d2dab310774c3749a485f63ae03889b4241a9fd70e673d626f1{&self.f_op}
}

