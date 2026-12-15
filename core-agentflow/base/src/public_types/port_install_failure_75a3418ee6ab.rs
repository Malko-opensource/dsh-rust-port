#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_InstallFailureFacts {
    identity: std::rc::Rc<()>,
    f_log: crate::wire::WireText,
    f_cause: super::MaybeMissing<super::Unknown>,
    f_timedOut: super::MaybeMissing<bool>,
}
#[derive(Clone)] pub struct T_InstallFailureFacts(std::rc::Rc<std::cell::RefCell<D_InstallFailureFacts>>);
impl T_InstallFailureFacts {
    pub fn new(f_log: crate::wire::WireText, f_cause: super::MaybeMissing<super::Unknown>, f_timedOut: super::MaybeMissing<bool>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_InstallFailureFacts{identity: std::rc::Rc::new(()), f_log, f_cause, f_timedOut})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_log(&self)->crate::wire::WireText{self.0.borrow().f_log.clone()}
    pub fn f_cause(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_cause.clone()}
    pub fn f_timedOut(&self)->super::MaybeMissing<bool>{self.0.borrow().f_timedOut.clone()}
}

