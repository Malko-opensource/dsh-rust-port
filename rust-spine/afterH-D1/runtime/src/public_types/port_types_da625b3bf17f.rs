#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_MessageFeedbackSuccess<P_0: Clone> {
    identity: std::rc::Rc<()>,
    f_ok: crate::wire::LiteralBool<true>,
    f_value: P_0,
}
#[derive(Clone)] pub struct T_MessageFeedbackSuccess<P_0: Clone>(std::rc::Rc<std::cell::RefCell<D_MessageFeedbackSuccess<P_0>>>);
impl<P_0: Clone> T_MessageFeedbackSuccess<P_0> {
    pub fn new(f_ok: crate::wire::LiteralBool<true>, f_value: P_0)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_MessageFeedbackSuccess{identity: std::rc::Rc::new(()), f_ok, f_value})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_ok(&self)->crate::wire::LiteralBool<true>{self.0.borrow().f_ok.clone()}
    pub fn f_value(&self)->P_0{self.0.borrow().f_value.clone()}
}

