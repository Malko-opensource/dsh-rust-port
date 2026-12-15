#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ForkOperation {
    identity: std::rc::Rc<()>,
    f_key: crate::wire::WireText,
    f_childSessionId: crate::wire::WireText,
    f_boundary: f64,
    f_ready: bool,
    f_status: f64,
    f_body: super::Unknown,
}
#[derive(Clone)] pub struct T_ForkOperation(std::rc::Rc<std::cell::RefCell<D_ForkOperation>>);
impl T_ForkOperation {
    pub fn new(f_key: crate::wire::WireText, f_childSessionId: crate::wire::WireText, f_boundary: f64, f_ready: bool, f_status: f64, f_body: super::Unknown)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ForkOperation{identity: std::rc::Rc::new(()), f_key, f_childSessionId, f_boundary, f_ready, f_status, f_body})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_key(&self)->crate::wire::WireText{self.0.borrow().f_key.clone()}
    pub fn f_childSessionId(&self)->crate::wire::WireText{self.0.borrow().f_childSessionId.clone()}
    pub fn f_boundary(&self)->f64{self.0.borrow().f_boundary.clone()}
    pub fn f_ready(&self)->bool{self.0.borrow().f_ready.clone()}
    pub fn f_status(&self)->f64{self.0.borrow().f_status.clone()}
    pub fn f_body(&self)->super::Unknown{self.0.borrow().f_body.clone()}
}

