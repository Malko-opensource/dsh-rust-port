#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_ThrownFields {
    identity: std::rc::Rc<()>,
    f_name: super::Unknown,
    f_message: super::Unknown,
    f_code: super::MaybeMissing<super::Unknown>,
}
#[derive(Clone)] pub struct T_ThrownFields(std::rc::Rc<std::cell::RefCell<D_ThrownFields>>);
impl T_ThrownFields {
    pub fn new(f_name: super::Unknown, f_message: super::Unknown, f_code: super::MaybeMissing<super::Unknown>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_ThrownFields{identity: std::rc::Rc::new(()), f_name, f_message, f_code})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_name(&self)->super::Unknown{self.0.borrow().f_name.clone()}
    pub fn f_message(&self)->super::Unknown{self.0.borrow().f_message.clone()}
    pub fn f_code(&self)->super::MaybeMissing<super::Unknown>{self.0.borrow().f_code.clone()}
}

