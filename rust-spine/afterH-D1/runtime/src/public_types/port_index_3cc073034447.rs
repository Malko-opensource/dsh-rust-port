#![allow(non_snake_case,non_camel_case_types,dead_code)]

struct D_Config {
    identity: std::rc::Rc<()>,
    f_welcomeNoticeVersion: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>,
}
#[derive(Clone)] pub struct T_Config(std::rc::Rc<std::cell::RefCell<D_Config>>);
impl T_Config {
    pub fn new(f_welcomeNoticeVersion: super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>)->Self{Self(std::rc::Rc::new(std::cell::RefCell::new(D_Config{identity: std::rc::Rc::new(()), f_welcomeNoticeVersion})))}
    pub fn same_object(&self,other:&Self)->bool{std::rc::Rc::ptr_eq(&self.0,&other.0)}

    pub fn object_identity(&self)->std::rc::Rc<()> { self.0.borrow().identity.clone() }
    pub fn f_welcomeNoticeVersion(&self)->super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>{self.0.borrow().f_welcomeNoticeVersion.clone()}
    pub fn set_f_welcomeNoticeVersion(&self,value:super::Reader<super::M_get, super::MaybeUndefined<crate::wire::WireText>>){self.0.borrow_mut().f_welcomeNoticeVersion=value;}
}

